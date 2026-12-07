//! The one place that builds a key record and calls `SendInput` (roadmap
//! item 3.1).
//!
//! Every synthesized event is built here, so that the sentinel, the scan
//! code and the extended flag are set by one writer: [`input_of`] is the only
//! place in `src` that writes a `KEYBDINPUT`, and [`call_send_input`] the
//! only one that calls `SendInput`. A [`Stroke`] is a virtual key with a
//! direction or a UTF-16 code unit with a direction; a [`Batch`] holds a
//! fixed number of them on the stack, so the hook path allocates nothing.

use std::mem::MaybeUninit;
use std::sync::OnceLock;

use windows::Win32::UI::Input::KeyboardAndMouse::*;

use crate::core::constants::{MENU_MASK_VK, injected_sentinel};
use crate::logging::counters::{self, Counter};

/// How many strokes a [`Batch`] holds: the menu mask key and seven presses.
pub(crate) const BATCH_CAPACITY: usize = 16;

/// One synthesized key event: a virtual key with a direction, or a UTF-16
/// code unit with a direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Stroke {
    Key { vk: VIRTUAL_KEY, up: bool },
    Unicode { unit: u16, up: bool },
}

impl Stroke {
    /// The key-down of `vk`.
    pub(crate) fn key_down(vk: VIRTUAL_KEY) -> Self {
        Stroke::Key { vk, up: false }
    }

    /// The key-up of `vk`.
    pub(crate) fn key_up(vk: VIRTUAL_KEY) -> Self {
        Stroke::Key { vk, up: true }
    }
}

/// The strokes of one `SendInput` call, in the order they go out. A fixed
/// array on the caller's frame, so that building one allocates nothing.
pub(crate) struct Batch {
    strokes: [Stroke; BATCH_CAPACITY],
    len: usize,
    /// Whether the batch holds the menu mask key.
    mask: bool,
    /// Whether the batch holds a key press.
    keys: bool,
}

impl Batch {
    pub(crate) const fn new() -> Self {
        Self {
            strokes: [Stroke::Key {
                vk: VIRTUAL_KEY(0),
                up: false,
            }; BATCH_CAPACITY],
            len: 0,
            mask: false,
            keys: false,
        }
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub(crate) fn strokes(&self) -> &[Stroke] {
        &self.strokes[..self.len]
    }

    /// Adds the menu mask key's key-down and key-up. It is called on an
    /// empty batch only, so it cannot overflow.
    pub(crate) fn push_mask(&mut self) {
        self.strokes[self.len] = Stroke::key_down(VIRTUAL_KEY(MENU_MASK_VK));
        self.strokes[self.len + 1] = Stroke::key_up(VIRTUAL_KEY(MENU_MASK_VK));
        self.len += 2;
        self.mask = true;
    }

    /// Adds the key-down and key-up of `vk`, or returns `false` and adds
    /// nothing when the batch is full: a press is never split between two
    /// `SendInput` calls, so a short count can never leave a key-down in
    /// one call and its key-up in the next.
    pub(crate) fn push_press(&mut self, vk: VIRTUAL_KEY) -> bool {
        if self.len + 2 > BATCH_CAPACITY {
            return false;
        }
        self.strokes[self.len] = Stroke::key_down(vk);
        self.strokes[self.len + 1] = Stroke::key_up(vk);
        self.len += 2;
        self.keys = true;
        true
    }

    /// Empties the batch and forgets which kinds it held, so that a second
    /// batch of the same decision carries only its own kinds.
    pub(crate) fn clear(&mut self) {
        self.len = 0;
        self.mask = false;
        self.keys = false;
    }
}

/// What `MapVirtualKeyW` gives for every virtual key, read once on the main
/// thread at start-up: the raw value, untruncated and underived, so that the
/// rule that turns it into a scan code and a flag lives in [`input_of`]
/// alone.
pub(crate) struct ScanTable {
    raw: [u32; 256],
}

impl ScanTable {
    /// No translation for any key: what a lookup reads before the table is
    /// built, which [`input_of`] turns into `wScan = 0` and no flag.
    pub(crate) const ZERO: ScanTable = ScanTable { raw: [0; 256] };

    /// What `MapVirtualKeyW` returned for `vk`, untruncated; 0 for a code
    /// above `0xFF`, which the table does not hold.
    pub(crate) fn lookup(&self, vk: VIRTUAL_KEY) -> u32 {
        self.raw.get(usize::from(vk.0)).copied().unwrap_or(0)
    }

    /// The table of the calling thread's keyboard layout: the only
    /// `MapVirtualKeyW` call site in the crate.
    pub(crate) fn from_map_virtual_key() -> ScanTable {
        let mut raw = [0_u32; 256];
        for (code, slot) in raw.iter_mut().enumerate() {
            // SAFETY: MapVirtualKeyW takes two scalars, reads no memory of
            // ours and only reads the calling thread's keyboard layout.
            *slot = unsafe { MapVirtualKeyW(code as u32, MAPVK_VK_TO_VSC_EX) };
        }
        ScanTable { raw }
    }
}

static ZERO_TABLE: ScanTable = ScanTable::ZERO;
static SCAN_TABLE: OnceLock<ScanTable> = OnceLock::new();

/// Fills the process's scan table once, on the main thread and before the
/// hook exists (cut D6): the first call runs the 256 `MapVirtualKeyW`
/// calls, every later one is an atomic load.
pub(crate) fn init_scan_table() -> &'static ScanTable {
    SCAN_TABLE.get_or_init(ScanTable::from_map_virtual_key)
}

/// The scan table of the process. It is all zeros until the main thread
/// fills it, which is what a record built before that carries: today's
/// `wScan = 0` and no extended flag. It reads the cell with `get()` and
/// never fills it, so no path reaches `MapVirtualKeyW` from the hook
/// thread.
pub(crate) fn table() -> &'static ScanTable {
    SCAN_TABLE.get().unwrap_or(&ZERO_TABLE)
}

/// The `INPUT` record of `stroke`: the only place in `src` that writes a
/// `KEYBDINPUT`, and it sets the sentinel on every record without exception.
///
/// A virtual-key stroke takes its scan code from `table` and the extended
/// flag from the byte above that code's low byte; a Unicode stroke is the
/// UTF-16 unit itself, which `KEYEVENTF_UNICODE` takes from `wScan` and
/// which requires `wVk == 0`, so it reads no table and gets no flag.
pub(crate) fn input_of(stroke: Stroke, table: &ScanTable) -> INPUT {
    let (w_vk, w_scan, dw_flags) = match stroke {
        Stroke::Key { vk, up } => {
            let raw = table.lookup(vk);
            let mut flags = KEYBD_EVENT_FLAGS(0);
            if ((raw >> 8) & 0xFF) == 0xE0 {
                flags |= KEYEVENTF_EXTENDEDKEY;
            }
            if up {
                flags |= KEYEVENTF_KEYUP;
            }
            (vk, (raw & 0xFF) as u16, flags)
        }
        Stroke::Unicode { unit, up } => {
            let mut flags = KEYEVENTF_UNICODE;
            if up {
                flags |= KEYEVENTF_KEYUP;
            }
            (VIRTUAL_KEY(0), unit, flags)
        }
    };
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: w_vk,
                wScan: w_scan,
                dwFlags: dw_flags,
                time: 0,
                dwExtraInfo: injected_sentinel(),
            },
        },
    }
}

/// Writes the records of `batch` into `slots` and returns how many it wrote.
fn fill_records(batch: &Batch, slots: &mut [MaybeUninit<INPUT>; BATCH_CAPACITY]) -> usize {
    let table = table();
    for (slot, stroke) in slots.iter_mut().zip(batch.strokes()) {
        slot.write(input_of(*stroke, table));
    }
    batch.len
}

/// The initialised prefix of `slots`.
fn records_prefix(slots: &[MaybeUninit<INPUT>; BATCH_CAPACITY], len: usize) -> &[INPUT] {
    // SAFETY: the first `len` slots were written by `fill_records` in this
    // call, `len <= BATCH_CAPACITY` is the array's own length, `INPUT` is
    // plain data with no drop glue, and the slice is only read: `SendInput`
    // reads it and nothing else takes from it.
    unsafe { std::slice::from_raw_parts(slots.as_ptr().cast::<INPUT>(), len) }
}

/// The only line in `src` that calls `SendInput`. Under test it records
/// instead, unless a test asks for the real call: only the ignored manual
/// test of the menu mask key does.
/// The bench's wrapper of the record build (cut D3): it fills a buffer of
/// its own through `fill_records`, builds the slice over it and returns
/// how many records that slice holds. No `SendInput`, no recorder entry,
/// no counter.
#[cfg(test)]
pub(crate) fn build_records(batch: &Batch) -> usize {
    let mut slots: [MaybeUninit<INPUT>; BATCH_CAPACITY] =
        std::array::from_fn(|_| MaybeUninit::<INPUT>::uninit());
    let len = fill_records(batch, &mut slots);
    records_prefix(&slots, len).len()
}

fn call_send_input(records: &[INPUT]) -> u32 {
    #[cfg(test)]
    {
        if !real_send_requested() {
            return forced_sent().unwrap_or(u32::try_from(records.len()).unwrap_or(u32::MAX));
        }
    }
    // SAFETY: `records` is a live, fully initialised slice of INPUT_KEYBOARD
    // records on the calling frame, `cbSize` is the size of one `INPUT`, so
    // the call reads exactly the slice and writes no memory of ours, and
    // every record carries the sentinel because `input_of` is the only
    // writer.
    unsafe { SendInput(records, std::mem::size_of::<INPUT>() as i32) }
}

/// Sends `batch` on the calling thread and empties it. The records live in a
/// fixed buffer on this frame, and only the ones that are sent are written.
/// A short count bumps the counter of each kind the batch held, once.
pub(crate) fn send_counted(batch: &mut Batch) -> u32 {
    if batch.is_empty() {
        return 0;
    }
    let mut slots: [MaybeUninit<INPUT>; BATCH_CAPACITY] =
        std::array::from_fn(|_| MaybeUninit::<INPUT>::uninit());
    let len = fill_records(batch, &mut slots);
    let sent = call_send_input(records_prefix(&slots, len));
    #[cfg(test)]
    record(Recorded::Batch {
        strokes: batch.strokes,
        len,
        truncated: false,
        sent,
    });
    if usize::try_from(sent) != Ok(len) {
        if batch.mask {
            counters::bump(Counter::MenuMaskShort);
        }
        if batch.keys {
            counters::bump(Counter::KeyPressShort);
        }
    }
    batch.clear();
    sent
}

/// Sends `strokes` in one `SendInput` on the action executor, whose `Text`
/// may use a heap buffer of any length.
pub(crate) fn send_strokes(strokes: &[Stroke]) -> u32 {
    if strokes.is_empty() {
        return 0;
    }
    let table = table();
    let records: Vec<INPUT> = strokes
        .iter()
        .map(|stroke| input_of(*stroke, table))
        .collect();
    let sent = call_send_input(&records);
    #[cfg(test)]
    record(Recorded::Batch {
        strokes: prefix_of(strokes),
        len: strokes.len(),
        truncated: strokes.len() > BATCH_CAPACITY,
        sent,
    });
    sent
}

/// The strokes of `text`, in the order of the text: one Enter press for
/// `\r\n`, `\n` and `\r`, one Tab press for `\t`, and the UTF-16 units of
/// every other scalar value as Unicode key-down/key-up pairs (two units
/// for a surrogate pair). The whole text is one batch and one
/// `SendInput`, so no other input lands inside it (cut D8).
pub(crate) fn text_strokes(text: &str) -> Vec<Stroke> {
    // Two strokes per code unit (down + up); the Enter and Tab rules can
    // only make a text shorter, never longer.
    let mut strokes = Vec::with_capacity(text.encode_utf16().count().saturating_mul(2));
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        let key = match c {
            '\r' => {
                if chars.peek() == Some(&'\n') {
                    chars.next();
                }
                VK_RETURN
            }
            '\n' => VK_RETURN,
            '\t' => VK_TAB,
            other => {
                let mut units = [0_u16; 2];
                for &mut unit in other.encode_utf16(&mut units) {
                    strokes.push(Stroke::Unicode { unit, up: false });
                    strokes.push(Stroke::Unicode { unit, up: true });
                }
                continue;
            }
        };
        strokes.push(Stroke::key_down(key));
        strokes.push(Stroke::key_up(key));
    }
    strokes
}

/// The key-down and key-up of `vk` in one `SendInput` on the calling thread:
/// what `PressKey`, `Media` and `ToggleCapsLock` send.
pub(crate) fn send_press(vk: VIRTUAL_KEY) -> u32 {
    let mut batch = Batch::new();
    batch.push_press(vk);
    send_counted(&mut batch)
}

/// How many events of a `press_combo` batch `SendInput` inserted, of how
/// many.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ComboSent {
    pub sent: u32,
    pub of: u32,
}

/// Whether `vk` is a Shift, Ctrl, Alt or Win code, generic or sided: what a
/// combo holds down around the other keys.
pub(crate) fn is_modifier(vk: VIRTUAL_KEY) -> bool {
    matches!(
        vk,
        VK_SHIFT
            | VK_LSHIFT
            | VK_RSHIFT
            | VK_CONTROL
            | VK_LCONTROL
            | VK_RCONTROL
            | VK_MENU
            | VK_LMENU
            | VK_RMENU
            | VK_LWIN
            | VK_RWIN
    )
}

/// The strokes of a combo of `keys`, in the order it sends them: the
/// modifiers down, the payload keys down, the payload keys up in reverse
/// order, the modifiers up in reverse order. One list, so that the batch and
/// [`unreleased_keys`] cannot disagree on it.
pub(crate) fn combo_events(keys: &[VIRTUAL_KEY]) -> Vec<Stroke> {
    let (mods, payload): (Vec<VIRTUAL_KEY>, Vec<VIRTUAL_KEY>) =
        keys.iter().copied().partition(|vk| is_modifier(*vk));
    mods.iter()
        .chain(&payload)
        .map(|&vk| Stroke::key_down(vk))
        .chain(
            payload
                .iter()
                .rev()
                .chain(mods.iter().rev())
                .map(|&vk| Stroke::key_up(vk)),
        )
        .collect()
}

/// The key-ups a combo of `keys` still owes when `SendInput` inserted only
/// its first `sent` events: those of the keys whose key-down went out and
/// whose key-up did not, in the order the batch releases them, so that no
/// key stays down.
pub(crate) fn unreleased_keys(keys: &[VIRTUAL_KEY], sent: u32) -> Vec<VIRTUAL_KEY> {
    let events = combo_events(keys);
    let sent = usize::try_from(sent).map_or(events.len(), |sent| sent.min(events.len()));
    let (done, left) = events.split_at(sent);
    left.iter()
        .filter_map(|stroke| match stroke {
            Stroke::Key { vk, up: true } => {
                let went_down = done.iter().any(
                    |went| matches!(went, Stroke::Key { vk: went_vk, up: false } if went_vk == vk),
                );
                went_down.then_some(*vk)
            }
            _ => None,
        })
        .collect()
}

/// One entry of the ordered record of everything that reaches the input
/// stream on the calling thread, in order.
#[cfg(test)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Recorded {
    /// One `SendInput` call: its first `BATCH_CAPACITY` strokes, how many it
    /// really had, whether `strokes` is only a prefix of them, and how many
    /// records the seam reports inserted.
    Batch {
        strokes: [Stroke; BATCH_CAPACITY],
        len: usize,
        truncated: bool,
        sent: u32,
    },
    /// A fast action that sends no key ran here.
    NotInput,
    /// An action was queued for the action executor.
    Queued,
}

/// How many entries the record holds before it drops the oldest.
#[cfg(test)]
const RING_ENTRIES: usize = 8;

/// The fixed record of the calling thread: no lock, no allocation in steady
/// state.
#[cfg(test)]
struct Ring {
    entries: [Option<Recorded>; RING_ENTRIES],
    len: usize,
    next: usize,
    dropped: u32,
}

#[cfg(test)]
impl Ring {
    fn new() -> Self {
        Self {
            entries: std::array::from_fn(|_| None),
            len: 0,
            next: 0,
            dropped: 0,
        }
    }

    fn push(&mut self, entry: Recorded) {
        if self.len == RING_ENTRIES {
            self.dropped += 1;
        } else {
            self.len += 1;
        }
        self.entries[self.next] = Some(entry);
        self.next = (self.next + 1) % RING_ENTRIES;
    }

    fn take(&mut self) -> (Vec<Recorded>, u32) {
        let mut entries = Vec::with_capacity(self.len);
        let start = (self.next + RING_ENTRIES - self.len) % RING_ENTRIES;
        for offset in 0..self.len {
            if let Some(entry) = self.entries[(start + offset) % RING_ENTRIES].take() {
                entries.push(entry);
            }
        }
        let dropped = self.dropped;
        self.len = 0;
        self.next = 0;
        self.dropped = 0;
        (entries, dropped)
    }
}

#[cfg(test)]
thread_local! {
    static RING: std::cell::RefCell<Ring> = std::cell::RefCell::new(Ring::new());
    static FORCED_SENT: std::cell::Cell<Option<u32>> = const { std::cell::Cell::new(None) };
    static REAL_SEND: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Appends `entry` to the ordered record of this thread.
#[cfg(test)]
pub(crate) fn record(entry: Recorded) {
    RING.with(|ring| ring.borrow_mut().push(entry));
}

/// The entries recorded on this thread, in order, and how many the record
/// dropped.
#[cfg(test)]
pub(crate) fn recorded() -> (Vec<Recorded>, u32) {
    RING.with(|ring| ring.borrow_mut().take())
}

/// Makes the seam report `sent` inserted records instead of the whole slice,
/// which is how a short count is tested; `None` reports the whole slice.
#[cfg(test)]
pub(crate) fn force_sent(sent: Option<u32>) {
    FORCED_SENT.with(|forced| forced.set(sent));
}

#[cfg(test)]
fn forced_sent() -> Option<u32> {
    FORCED_SENT.with(|forced| forced.get())
}

/// Makes the seam call `SendInput` for real. Only the ignored manual test of
/// the menu mask key uses it.
#[cfg(test)]
pub(crate) fn force_real_send(on: bool) {
    REAL_SEND.with(|real| real.set(on));
}

#[cfg(test)]
fn real_send_requested() -> bool {
    REAL_SEND.with(|real| real.get())
}

/// The first `BATCH_CAPACITY` strokes of `strokes`, for one record entry.
#[cfg(test)]
fn prefix_of(strokes: &[Stroke]) -> [Stroke; BATCH_CAPACITY] {
    let mut out = [Stroke::Key {
        vk: VIRTUAL_KEY(0),
        up: false,
    }; BATCH_CAPACITY];
    for (slot, stroke) in out.iter_mut().zip(strokes) {
        *slot = *stroke;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scan::{code_lines, production_lines, rust_files};

    /// The keyboard record of `input`, which every record this module builds
    /// makes with `r#type: INPUT_KEYBOARD`.
    fn keyboard(input: INPUT) -> KEYBDINPUT {
        // SAFETY: every record this module builds has
        // `r#type: INPUT_KEYBOARD`, so `ki` is its initialised field.
        unsafe { input.Anonymous.ki }
    }

    /// Roadmap item 3.1: `SendInput(` occurs on one line of `src` outside
    /// the tests modules, `KEYBDINPUT {` only in this module, and the
    /// sentinel only in `constants.rs` and here; `MapVirtualKeyW(` has one
    /// call site and `force_real_send` one definition, both here. The
    /// tokens are assembled, so this file does not match itself.
    #[test]
    fn the_input_module_is_the_only_injection_site() {
        let tokens: [(&str, &[(&str, usize)]); 5] = [
            (concat!("Send", "Input("), &[("src/platform/input.rs", 1)]),
            (concat!("KEYBD", "INPUT {"), &[("src/platform/input.rs", 1)]),
            (
                concat!("injected_", "sentinel()"),
                &[("src/core/constants.rs", 2), ("src/platform/input.rs", 1)],
            ),
            (
                concat!("MapVirtualKey", "W("),
                &[("src/platform/input.rs", 1)],
            ),
            (
                concat!("force_real", "_send"),
                &[("src/platform/input.rs", 1)],
            ),
        ];
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let mut files = Vec::new();
        rust_files(&root.join("src"), &mut files);
        files.sort();
        assert!(files.len() > 40, "the scan found the sources: {files:?}");

        let mut report = String::new();
        for (token, expected) in tokens {
            let mut found: Vec<(String, usize)> = Vec::new();
            for file in &files {
                let relative = file
                    .strip_prefix(root)
                    .expect("a file under the manifest folder")
                    .to_string_lossy()
                    .replace('\\', "/");
                if relative == "src/bench.rs"
                    || relative == "src/scan.rs"
                    || relative.ends_with("/testing.rs")
                {
                    continue;
                }
                let text = std::fs::read_to_string(file).expect("read a source file");
                let code = code_lines(&text);
                let lines: Vec<&str> = code.iter().map(String::as_str).collect();
                let count = production_lines(&lines)
                    .iter()
                    .filter(|line| line.contains(token))
                    .count();
                if count > 0 {
                    found.push((relative, count));
                }
            }
            let expected: Vec<(String, usize)> = expected
                .iter()
                .map(|(file, count)| ((*file).to_owned(), *count))
                .collect();
            if found != expected {
                report += &format!("{token}: found {found:?}, expected {expected:?}\n");
            }
        }
        assert!(report.is_empty(), "{report}");
    }

    /// The import set of the module (cut D1): every `crate::` path in its
    /// production lines is one of the two leaves, the sentinel and the
    /// counters, so that no cycle closes through the engine or `data`.
    #[test]
    fn the_module_imports_only_the_sentinel_and_the_counters() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let text = std::fs::read_to_string(root.join("src/platform/input.rs"))
            .expect("read the input module");
        let code = code_lines(&text);
        let lines: Vec<&str> = code.iter().map(String::as_str).collect();
        let allowed = ["crate::core::constants", "crate::logging::counters"];
        let mut paths = Vec::new();
        for line in production_lines(&lines) {
            let mut rest: &str = line;
            while let Some(at) = rest.find(concat!("crate", "::")) {
                rest = &rest[at + 7..];
                let end = rest
                    .find(|c: char| !(c.is_alphanumeric() || c == '_' || c == ':'))
                    .unwrap_or(rest.len());
                paths.push(format!("crate::{}", &rest[..end]));
            }
        }
        for path in &paths {
            let module = path.trim_end_matches("::");
            assert!(
                allowed
                    .iter()
                    .any(|leaf| { module == *leaf || module.starts_with(&format!("{leaf}::")) }),
                "the input module names {path}"
            );
        }
    }

    /// The stack figures of the batch (cut D2): a stroke and a whole batch
    /// stay small, so that a decision that sends nothing pays little.
    #[test]
    fn a_stroke_and_a_batch_stay_small() {
        assert!(
            std::mem::size_of::<Stroke>() <= 8,
            "a stroke is {} bytes",
            std::mem::size_of::<Stroke>()
        );
        assert!(
            std::mem::size_of::<Batch>() <= 96,
            "a batch is {} bytes",
            std::mem::size_of::<Batch>()
        );
    }

    /// The size the record build assumes (cut D3): one `INPUT` is 40 bytes
    /// on x64, so the fixed buffer of a batch is 640.
    #[test]
    fn a_record_and_its_buffer_have_the_size_the_build_assumes() {
        assert_eq!(std::mem::size_of::<INPUT>(), 40);
        assert_eq!(
            std::mem::size_of::<[MaybeUninit<INPUT>; BATCH_CAPACITY]>(),
            640
        );
    }

    /// The table holds one raw value per virtual key (cut D6).
    #[test]
    fn the_scan_table_holds_one_raw_value_per_virtual_key() {
        assert_eq!(std::mem::size_of::<ScanTable>(), 1024);
        let table = ScanTable::from_map_virtual_key();
        assert_eq!(table.lookup(VIRTUAL_KEY(0)), table.raw[0]);
        assert_eq!(table.lookup(VIRTUAL_KEY(0xFFFF)), 0, "above 0xFF");
    }

    /// The scan codes of the layout-independent keys (cut D6, D7), read
    /// through `MapVirtualKeyW`, which only queries the calling thread's
    /// layout, so this test injects nothing. The expected values are
    /// Microsoft's "About Keyboard Input" except where a comment says
    /// otherwise: D7's correction rule replaced the documented value with
    /// the measured one for the keys this machine's layout (00000419)
    /// disagrees on, and no key was dropped. Every key is checked against
    /// that value, against the rule of D7 applied to whatever the table
    /// returned, and through the record's `wScan`.
    #[test]
    fn the_table_holds_the_scan_codes_of_the_layout_independent_keys() {
        const EXPECTED: &[(VIRTUAL_KEY, u32, bool)] = &[
            // The modifiers.
            (VK_LCONTROL, 0x001D, false),
            (VK_LSHIFT, 0x002A, false),
            (VK_LMENU, 0x0038, false),
            (VK_LWIN, 0xE05B, true),
            (VK_RSHIFT, 0x0036, false),
            (VK_RCONTROL, 0xE01D, true),
            (VK_RMENU, 0xE038, true),
            (VK_RWIN, 0xE05C, true),
            // The navigation block and the arrows. Microsoft's table gives
            // each of them a 0xE0-prefixed code (0xE052, 0xE047, 0xE049,
            // 0xE053, 0xE04F, 0xE051, 0xE04B, 0xE048, 0xE04D, 0xE050); the
            // layout this lane ran on (00000419, hkl 0x04190419) makes
            // `MapVirtualKeyW` return the same low byte with no prefix, so
            // the flag does not follow. The deviation is recorded in the
            // lane's impl.md and is follow-up FU-I5.
            (VK_INSERT, 0x0052, false),
            (VK_HOME, 0x0047, false),
            (VK_PRIOR, 0x0049, false),
            (VK_DELETE, 0x0053, false),
            (VK_END, 0x004F, false),
            (VK_NEXT, 0x0051, false),
            (VK_LEFT, 0x004B, false),
            (VK_UP, 0x0048, false),
            (VK_RIGHT, 0x004D, false),
            (VK_DOWN, 0x0050, false),
            (VK_APPS, 0xE05D, true),
            // Print Screen: the page gives 0xE037 0x0054; this machine's
            // layout returns the second code (FU-I5, impl.md).
            (VK_SNAPSHOT, 0x0054, false),
            // Escape, Tab and the main Enter.
            (VK_ESCAPE, 0x0001, false),
            (VK_TAB, 0x000F, false),
            (VK_RETURN, 0x001C, false),
            // The function keys.
            (VK_F1, 0x003B, false),
            (VK_F2, 0x003C, false),
            (VK_F3, 0x003D, false),
            (VK_F4, 0x003E, false),
            (VK_F5, 0x003F, false),
            (VK_F6, 0x0040, false),
            (VK_F7, 0x0041, false),
            (VK_F8, 0x0042, false),
            (VK_F9, 0x0043, false),
            (VK_F10, 0x0044, false),
            (VK_F11, 0x0057, false),
            (VK_F12, 0x0058, false),
            (VK_F13, 0x0064, false),
            (VK_F14, 0x0065, false),
            (VK_F15, 0x0066, false),
            (VK_F16, 0x0067, false),
            (VK_F17, 0x0068, false),
            (VK_F18, 0x0069, false),
            (VK_F19, 0x006A, false),
            (VK_F20, 0x006B, false),
            (VK_F21, 0x006C, false),
            (VK_F22, 0x006D, false),
            (VK_F23, 0x006E, false),
            (VK_F24, 0x0076, false),
            // The numpad digits and the numpad Divide.
            (VK_NUMPAD0, 0x0052, false),
            (VK_NUMPAD1, 0x004F, false),
            (VK_NUMPAD2, 0x0050, false),
            (VK_NUMPAD3, 0x0051, false),
            (VK_NUMPAD4, 0x004B, false),
            (VK_NUMPAD5, 0x004C, false),
            (VK_NUMPAD6, 0x004D, false),
            (VK_NUMPAD7, 0x0047, false),
            (VK_NUMPAD8, 0x0048, false),
            (VK_NUMPAD9, 0x0049, false),
            (VK_DIVIDE, 0xE035, true),
            // Pause and NumLock, which carry no flag (D7): the page gives
            // Pause as 0xE11D45 0xE046 0x0045 and NumLock as 0x0045. This
            // machine's layout returns 0xE11D for Pause, whose low byte is
            // 0x1D, so `PressKey("Pause")` goes out as 0x1D and not as
            // NumLock's 0x45 (FU-I5, impl.md).
            (VK_PAUSE, 0xE11D, false),
            (VK_NUMLOCK, 0x0045, false),
            // The media keys.
            (VK_MEDIA_PLAY_PAUSE, 0xE022, true),
            (VK_VOLUME_UP, 0xE030, true),
            (VK_VOLUME_DOWN, 0xE02E, true),
            (VK_VOLUME_MUTE, 0xE020, true),
            (VK_MEDIA_STOP, 0xE024, true),
            (VK_MEDIA_PREV_TRACK, 0xE010, true),
            (VK_MEDIA_NEXT_TRACK, 0xE019, true),
        ];

        let table = ScanTable::from_map_virtual_key();
        let mut report = String::new();
        for &(vk, expected, expected_extended) in EXPECTED {
            let raw = table.lookup(vk);
            if raw != expected {
                report +=
                    &format!("{vk:?}: the table holds {raw:#010X}, expected {expected:#010X}\n");
            }
            let ki = keyboard(input_of(Stroke::key_down(vk), &table));
            if ki.wVk != vk {
                report += &format!("{vk:?}: the record's wVk is {:?}\n", ki.wVk);
            }
            let low = (raw & 0xFF) as u16;
            if ki.wScan != low {
                report += &format!(
                    "{vk:?}: wScan is {:#06X}, the low byte of {raw:#010X}\n",
                    ki.wScan
                );
            }
            let extended = ki.dwFlags.0 & KEYEVENTF_EXTENDEDKEY.0 != 0;
            let rule = ((raw >> 8) & 0xFF) == 0xE0;
            if extended != rule {
                report += &format!(
                    "{vk:?}: the record's extended flag is {extended}, the rule of D7 gives {rule}\n"
                );
            }
            if extended != expected_extended {
                report += &format!(
                    "{vk:?}: the record's extended flag is {extended}, expected {expected_extended}\n"
                );
            }
        }
        assert!(report.is_empty(), "{report}");
    }

    /// A batch built with the zero table carries today's records (cut
    /// D6): `wScan == 0` and no extended flag, whatever the key.
    #[test]
    fn a_batch_built_with_the_zero_table_has_no_scan_code_and_no_flag() {
        let mut batch = Batch::new();
        batch.push_mask();
        for vk in [VK_LEFT, VK_RCONTROL, VK_LWIN, VK_A] {
            assert!(batch.push_press(vk), "the batch has room");
        }
        for stroke in batch.strokes() {
            let ki = keyboard(input_of(*stroke, &ScanTable::ZERO));
            assert_eq!(ki.wScan, 0, "{stroke:?}");
            assert_eq!(
                ki.dwFlags.0 & KEYEVENTF_EXTENDEDKEY.0,
                0,
                "{stroke:?} carries the extended flag"
            );
        }
    }

    /// Once the main thread has filled it, `table()` is what
    /// `MapVirtualKeyW` gives (cut D6): the same 256 values, so the records
    /// of the hook path read the real table and not the zero one.
    #[test]
    fn the_process_table_is_what_map_virtual_key_returns() {
        let filled = init_scan_table();
        let fresh = ScanTable::from_map_virtual_key();
        for code in 0..=0xFF_u16 {
            let vk = VIRTUAL_KEY(code);
            assert_eq!(filled.lookup(vk), fresh.lookup(vk), "{vk:?}");
            assert_eq!(table().lookup(vk), fresh.lookup(vk), "{vk:?}");
        }
        assert!(
            table().lookup(VK_LEFT) != 0,
            "the filled table gives the Left key a scan code"
        );
    }

    /// The strokes of a text (cut D8): one Enter press for `\n`, `\r` and
    /// `\r\n`, one Tab press for `\t`, and the UTF-16 units of every other
    /// scalar value, in the order of the text.
    #[test]
    fn text_strokes_presses_enter_and_tab_and_keeps_the_order_of_the_text() {
        let unicode = |unit: u16| {
            [
                Stroke::Unicode { unit, up: false },
                Stroke::Unicode { unit, up: true },
            ]
        };
        let enter = [Stroke::key_down(VK_RETURN), Stroke::key_up(VK_RETURN)];
        let tab = [Stroke::key_down(VK_TAB), Stroke::key_up(VK_TAB)];

        let mixed = text_strokes("a\nb\tc\r\nd");
        assert_eq!(mixed.len(), 14, "{mixed:?}");
        assert_eq!(
            mixed,
            [
                unicode(0x61),
                enter,
                unicode(0x62),
                tab,
                unicode(0x63),
                enter,
                unicode(0x64),
            ]
            .concat()
        );

        // A lone `\r` is one Enter, and a text that ends in `\r\n` ends in
        // one Enter, not two.
        assert_eq!(
            text_strokes("a\rb"),
            [unicode(0x61), enter, unicode(0x62)].concat()
        );
        assert_eq!(text_strokes("a\r\n"), [unicode(0x61), enter].concat());
        assert_eq!(text_strokes("\r\n\r\n"), [enter, enter].concat());

        // A surrogate pair is two Unicode units, down and up each.
        assert_eq!(
            text_strokes("\u{1F680}"),
            [
                Stroke::Unicode {
                    unit: 0xD83D,
                    up: false
                },
                Stroke::Unicode {
                    unit: 0xD83D,
                    up: true
                },
                Stroke::Unicode {
                    unit: 0xDE80,
                    up: false
                },
                Stroke::Unicode {
                    unit: 0xDE80,
                    up: true
                },
            ]
        );

        // An empty text builds no stroke.
        assert!(text_strokes("").is_empty());
    }

    /// A text with a unit in the private-use range keeps that unit, and its
    /// record carries no extended flag (cut D8, K1-I1): `KEYEVENTF_UNICODE`
    /// takes the character from `wScan`, so a rule that read the high byte
    /// would send another character.
    #[test]
    fn text_strokes_keeps_a_private_use_unit_and_its_record_has_no_extended_flag() {
        let strokes = text_strokes("a\u{E000}b");
        assert_eq!(strokes.len(), 6, "{strokes:?}");
        assert_eq!(
            strokes[2],
            Stroke::Unicode {
                unit: 0xE000,
                up: false
            }
        );
        assert_eq!(
            strokes[3],
            Stroke::Unicode {
                unit: 0xE000,
                up: true
            }
        );
        for stroke in &strokes {
            let ki = keyboard(input_of(*stroke, table()));
            assert_eq!(
                ki.dwFlags.0 & KEYEVENTF_EXTENDEDKEY.0,
                0,
                "{stroke:?} carries the extended flag"
            );
        }
        let ki = keyboard(input_of(strokes[2], table()));
        assert_eq!(ki.wVk, VIRTUAL_KEY(0));
        assert_eq!(ki.wScan, 0xE000);
        assert!(ki.dwFlags.0 & KEYEVENTF_UNICODE.0 != 0);
        assert_eq!(ki.dwExtraInfo, injected_sentinel());
    }

    /// A press is never split between two calls (cut D2): a full batch
    /// takes no press and stays as it was.
    #[test]
    fn a_full_batch_takes_no_press() {
        let mut batch = Batch::new();
        for _ in 0..BATCH_CAPACITY / 2 {
            assert!(batch.push_press(VK_LEFT), "the batch has room");
        }
        assert_eq!(batch.strokes().len(), BATCH_CAPACITY);
        let before = batch.strokes().to_vec();
        assert!(!batch.push_press(VK_HOME), "a full batch takes no press");
        assert_eq!(batch.strokes(), before.as_slice(), "and adds nothing");
    }

    /// Every record of every batch kind carries the sentinel (cut D3), which
    /// is what lets the hook pass the daemon's own events on.
    #[test]
    fn every_record_of_every_batch_kind_carries_the_sentinel() {
        let table = ScanTable::ZERO;
        let mut batch = Batch::new();
        batch.push_mask();
        batch.push_press(VK_LEFT);
        let mut strokes: Vec<Stroke> = batch.strokes().to_vec();
        strokes.extend(combo_events(&[VK_CONTROL, VK_S]));
        strokes.push(Stroke::Unicode {
            unit: 0x61,
            up: false,
        });
        strokes.push(Stroke::Unicode {
            unit: 0x61,
            up: true,
        });
        for stroke in &strokes {
            let ki = keyboard(input_of(*stroke, &table));
            assert_eq!(ki.dwExtraInfo, injected_sentinel(), "{stroke:?}");
        }
    }

    /// A Unicode stroke is the UTF-16 unit itself, and it carries no
    /// extended flag however high the unit is (K1-I1): `KEYEVENTF_UNICODE`
    /// takes the character from `wScan` and requires `wVk == 0`, so a unit
    /// in `0xE000`-`0xE0FF` would otherwise go out as another character.
    #[test]
    fn a_unicode_stroke_is_the_unit_itself_with_no_extended_flag() {
        for (unit, up) in [(0xE000_u16, false), (0xE0FF, true)] {
            let ki = keyboard(input_of(Stroke::Unicode { unit, up }, &ScanTable::ZERO));
            assert_eq!(ki.wVk, VIRTUAL_KEY(0));
            assert_eq!(ki.wScan, unit);
            assert!(
                ki.dwFlags.0 & KEYEVENTF_UNICODE.0 != 0,
                "the U+{unit:04X} record is a Unicode one"
            );
            assert!(
                ki.dwFlags.0 & KEYEVENTF_EXTENDEDKEY.0 == 0,
                "the U+{unit:04X} record carries KEYEVENTF_EXTENDEDKEY"
            );
            assert_eq!(
                ki.dwFlags.0 & KEYEVENTF_KEYUP.0 != 0,
                up,
                "the U+{unit:04X} record's key-up flag"
            );
            assert_eq!(ki.time, 0);
            assert_eq!(ki.dwExtraInfo, injected_sentinel());
        }
    }

    /// `send_counted` hands the sender exactly the records it sends (cut
    /// D3): two for a press, and the batch is empty afterwards.
    #[test]
    fn a_two_stroke_batch_hands_two_records_to_the_sender() {
        let _ = recorded();
        let mut built = Batch::new();
        built.push_press(VK_LEFT);
        assert_eq!(
            build_records(&built),
            2,
            "the bench wrapper builds the same two"
        );
        let mut batch = Batch::new();
        batch.push_press(VK_LEFT);
        assert_eq!(send_counted(&mut batch), 2);
        assert!(batch.is_empty(), "a send empties the batch");
        let (entries, dropped) = recorded();
        assert_eq!(dropped, 0);
        assert_eq!(entries.len(), 1);
    }

    /// An empty batch sends nothing, records nothing and bumps nothing
    /// (cut D10): `carry_out` ends every decision with one.
    #[test]
    fn an_empty_batch_records_nothing() {
        let _ = recorded();
        let mut batch = Batch::new();
        assert_eq!(send_counted(&mut batch), 0);
        let (entries, dropped) = recorded();
        assert!(entries.is_empty(), "{entries:?}");
        assert_eq!(dropped, 0);
    }

    /// `send_press` has a test caller, so it needs no dead-code allowance
    /// (K1-M5): one batch of the key-down and the key-up.
    #[test]
    fn send_press_records_one_key_press() {
        let _ = recorded();
        assert_eq!(send_press(VK_LEFT), 2);
        let (entries, dropped) = recorded();
        assert_eq!(dropped, 0);
        assert_eq!(entries.len(), 1, "one batch");
        match entries[0] {
            Recorded::Batch {
                strokes,
                len,
                truncated,
                sent,
            } => {
                assert_eq!(len, 2);
                assert!(!truncated);
                assert_eq!(sent, 2);
                assert_eq!(
                    &strokes[..2],
                    &[Stroke::key_down(VK_LEFT), Stroke::key_up(VK_LEFT)]
                );
            }
            other => panic!("a batch was expected, not {other:?}"),
        }
    }

    /// The menu mask key: vk 0xE8 down then up, the scan code the table
    /// gives it (none, so 0), no extended flag, and the sentinel.
    #[test]
    fn the_menu_mask_key_is_vk_e8_down_then_up_tagged_with_the_sentinel() {
        let mut batch = Batch::new();
        batch.push_mask();
        for (stroke, flags) in batch
            .strokes()
            .iter()
            .zip([KEYBD_EVENT_FLAGS(0), KEYEVENTF_KEYUP])
        {
            let ki = keyboard(input_of(*stroke, table()));
            assert_eq!(ki.wVk, VIRTUAL_KEY(0xE8));
            assert_eq!(ki.wScan, 0);
            assert_eq!(ki.dwFlags, flags);
            assert_eq!(ki.time, 0);
            assert_eq!(
                ki.dwExtraInfo,
                injected_sentinel(),
                "the hook must pass the mask key it injects"
            );
        }
    }

    #[test]
    fn is_modifier_classifies_correctly() {
        for vk in [VK_SHIFT, VK_CONTROL, VK_MENU, VK_LWIN, VK_RWIN, VK_LSHIFT] {
            assert!(is_modifier(vk), "{:?} should be a modifier", vk);
        }
        for vk in [VK_A, VK_Z, VK_F1, VK_CAPITAL, VK_ESCAPE] {
            assert!(!is_modifier(vk), "{:?} should not be a modifier", vk);
        }
    }

    #[test]
    fn the_key_ups_left_after_a_cut_short_combo() {
        // The batch of [Ctrl, V]: Ctrl down, V down, V up, Ctrl up.
        let ctrl_v = [VK_CONTROL, VK_V];
        let left: Vec<Vec<VIRTUAL_KEY>> =
            (0..=4).map(|sent| unreleased_keys(&ctrl_v, sent)).collect();
        assert_eq!(
            left,
            [
                vec![],
                vec![VK_CONTROL],
                vec![VK_V, VK_CONTROL],
                vec![VK_CONTROL],
                vec![]
            ]
        );
        let shift_insert = [VK_SHIFT, VK_INSERT];
        let left: Vec<Vec<VIRTUAL_KEY>> = (0..=4)
            .map(|sent| unreleased_keys(&shift_insert, sent))
            .collect();
        assert_eq!(
            left,
            [
                vec![],
                vec![VK_SHIFT],
                vec![VK_INSERT, VK_SHIFT],
                vec![VK_SHIFT],
                vec![]
            ]
        );
        // Ctrl down, Shift down, V down, V up, Shift up, Ctrl up.
        let ctrl_shift_v = [VK_CONTROL, VK_SHIFT, VK_V];
        assert_eq!(unreleased_keys(&ctrl_shift_v, 2), [VK_SHIFT, VK_CONTROL]);
        assert_eq!(unreleased_keys(&ctrl_shift_v, 4), [VK_SHIFT, VK_CONTROL]);
        assert_eq!(unreleased_keys(&ctrl_shift_v, 5), [VK_CONTROL]);
        assert_eq!(unreleased_keys(&ctrl_shift_v, 6), []);
        assert_eq!(
            unreleased_keys(&ctrl_shift_v, 99),
            [],
            "more than the batch"
        );
    }

    #[test]
    #[ignore = "manual: injects vk 0xE8 down and up into the live input stream through force_real_send; run it with --ignored while Notepad has focus and check that it passes and nothing is typed and no menu opens"]
    fn the_menu_mask_key_is_inserted_into_the_input_stream() {
        force_real_send(true);
        let mut batch = Batch::new();
        batch.push_mask();
        assert_eq!(send_counted(&mut batch), 2);
    }
}
