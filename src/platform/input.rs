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

    /// Adds the menu mask key's key-down and key-up, or returns `false` and
    /// adds nothing when the batch has no room for both: the caller sends
    /// what is there and retries, as it does for a press.
    pub(crate) fn push_mask(&mut self) -> bool {
        if self.len + 2 > BATCH_CAPACITY {
            return false;
        }
        self.strokes[self.len] = Stroke::key_down(VIRTUAL_KEY(MENU_MASK_VK));
        self.strokes[self.len + 1] = Stroke::key_up(VIRTUAL_KEY(MENU_MASK_VK));
        self.len += 2;
        self.mask = true;
        true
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

/// The virtual keys whose documented Scan 1 Make code carries the `0xE0`
/// prefix and which have a virtual key of their own: Microsoft Learn,
/// "Keyboard Input Overview", the section "Extended-Key Flag" and the
/// scan-code table of the same page. Membership only - no scan code, no
/// flag - so the list cannot go stale against the table the OS gives. Print
/// Screen, Pause, NumLock, Enter and right Shift are not on it. Microsoft's
/// table carries a Power row (`0xE05E`) that the list does not hold: the
/// prose list of the same page does not name Power either, and the key is
/// unreachable today - `windows` 0.62.2 has no `VK_POWER`, the config
/// cannot name it, and `MapVirtualKeyW` gives `0x5E` no scan code on the
/// build this was measured on.
const EXTENDED_KEYS: [VIRTUAL_KEY; 36] = [
    VK_CANCEL,
    VK_LWIN,
    VK_RWIN,
    VK_APPS,
    VK_SLEEP,
    VK_DIVIDE,
    VK_RCONTROL,
    VK_RMENU,
    VK_BROWSER_BACK,
    VK_BROWSER_FORWARD,
    VK_BROWSER_REFRESH,
    VK_BROWSER_STOP,
    VK_BROWSER_SEARCH,
    VK_BROWSER_FAVORITES,
    VK_BROWSER_HOME,
    VK_END,
    VK_LEFT,
    VK_RIGHT,
    VK_UP,
    VK_DOWN,
    VK_VOLUME_MUTE,
    VK_VOLUME_DOWN,
    VK_VOLUME_UP,
    VK_MEDIA_NEXT_TRACK,
    VK_MEDIA_PREV_TRACK,
    VK_MEDIA_STOP,
    VK_MEDIA_PLAY_PAUSE,
    VK_LAUNCH_MAIL,
    VK_LAUNCH_MEDIA_SELECT,
    VK_LAUNCH_APP1,
    VK_LAUNCH_APP2,
    VK_INSERT,
    VK_HOME,
    VK_PRIOR,
    VK_DELETE,
    VK_NEXT,
];

/// The index of [`EXTENDED_KEYS`] by virtual key, built at compile time so
/// that the two cannot disagree: a key above `0xFF` cannot reach it, and a
/// list entry above `0xFF` does not compile.
const fn extended_index() -> [bool; 256] {
    let mut index = [false; 256];
    let mut at = 0;
    while at < EXTENDED_KEYS.len() {
        let code = EXTENDED_KEYS[at].0 as usize;
        assert!(code < index.len(), "a key of the list is below 0x100");
        index[code] = true;
        at += 1;
    }
    index
}

/// Whether each virtual key is on Microsoft's extended-key list, by code.
const EXTENDED: [bool; 256] = extended_index();

/// The `INPUT` record of `stroke`: the only place in `src` that writes a
/// `KEYBDINPUT`, and it sets the sentinel on every record without exception.
///
/// A virtual-key stroke takes its scan code from `table` - the low byte of
/// what `MapVirtualKeyW` returned - and the extended flag from the OS's own
/// `0xE0` prefix or, where the OS gives none, from Microsoft's documented
/// list ([`EXTENDED_KEYS`]); a key with no translation gets neither. A
/// Unicode stroke is the UTF-16 unit itself, which `KEYEVENTF_UNICODE`
/// takes from `wScan` and which requires `wVk == 0`, so it reads no table
/// and no list and gets no flag.
pub(crate) fn input_of(stroke: Stroke, table: &ScanTable) -> INPUT {
    let (w_vk, w_scan, dw_flags) = match stroke {
        Stroke::Key { vk, up } => {
            let raw = table.lookup(vk);
            let w_scan = (raw & 0xFF) as u16;
            let mut flags = KEYBD_EVENT_FLAGS(0);
            // The OS's own prefix, or the documented list where the OS
            // gives none: one bounds-checked read of a `const` array and
            // one branch, and nothing at all for a key with no translation,
            // which stops at `w_scan != 0`.
            if w_scan != 0
                && (((raw >> 8) & 0xFF) == 0xE0
                    || EXTENDED.get(usize::from(vk.0)).copied().unwrap_or(false))
            {
                flags |= KEYEVENTF_EXTENDEDKEY;
            }
            if up {
                flags |= KEYEVENTF_KEYUP;
            }
            (vk, w_scan, flags)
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

    /// The layout-independent keys with the low byte Microsoft's "About
    /// Keyboard Input" documents for them (`None` where the page gives the
    /// key two codes) and whether that documented code carries the `0xE0`
    /// prefix (cut D6, D7, D17). The third column is membership in
    /// Microsoft's extended-key list; no scan code of the page is written
    /// into production code.
    const DOCUMENTED: &[(VIRTUAL_KEY, Option<u8>, bool)] = &[
        // The modifiers.
        (VK_LCONTROL, Some(0x1D), false),
        (VK_LSHIFT, Some(0x2A), false),
        (VK_LMENU, Some(0x38), false),
        (VK_LWIN, Some(0x5B), true),
        (VK_RSHIFT, Some(0x36), false),
        (VK_RCONTROL, Some(0x1D), true),
        (VK_RMENU, Some(0x38), true),
        (VK_RWIN, Some(0x5C), true),
        // The navigation block and the arrows: Microsoft's table gives each
        // of them an 0xE0-prefixed code (0xE052, 0xE047, 0xE049, 0xE053,
        // 0xE04F, 0xE051, 0xE04B, 0xE048, 0xE04D, 0xE050), and the flag
        // follows the list where the OS gives no prefix.
        (VK_INSERT, Some(0x52), true),
        (VK_HOME, Some(0x47), true),
        (VK_PRIOR, Some(0x49), true),
        (VK_DELETE, Some(0x53), true),
        (VK_END, Some(0x4F), true),
        (VK_NEXT, Some(0x51), true),
        (VK_LEFT, Some(0x4B), true),
        (VK_UP, Some(0x48), true),
        (VK_RIGHT, Some(0x4D), true),
        (VK_DOWN, Some(0x50), true),
        (VK_APPS, Some(0x5D), true),
        // Print Screen: the page gives 0xE037 and 0x0054 (SysRq), so it has
        // no single documented low byte, and it is not on the list.
        (VK_SNAPSHOT, None, false),
        // Escape, Tab and the main Enter, which is never extended: the keypad
        // Enter shares 0x1C and has no virtual key of its own.
        (VK_ESCAPE, Some(0x01), false),
        (VK_TAB, Some(0x0F), false),
        (VK_RETURN, Some(0x1C), false),
        // The function keys.
        (VK_F1, Some(0x3B), false),
        (VK_F2, Some(0x3C), false),
        (VK_F3, Some(0x3D), false),
        (VK_F4, Some(0x3E), false),
        (VK_F5, Some(0x3F), false),
        (VK_F6, Some(0x40), false),
        (VK_F7, Some(0x41), false),
        (VK_F8, Some(0x42), false),
        (VK_F9, Some(0x43), false),
        (VK_F10, Some(0x44), false),
        (VK_F11, Some(0x57), false),
        (VK_F12, Some(0x58), false),
        (VK_F13, Some(0x64), false),
        (VK_F14, Some(0x65), false),
        (VK_F15, Some(0x66), false),
        (VK_F16, Some(0x67), false),
        (VK_F17, Some(0x68), false),
        (VK_F18, Some(0x69), false),
        (VK_F19, Some(0x6A), false),
        (VK_F20, Some(0x6B), false),
        (VK_F21, Some(0x6C), false),
        (VK_F22, Some(0x6D), false),
        (VK_F23, Some(0x6E), false),
        (VK_F24, Some(0x76), false),
        // The numpad digits, which share their codes with the navigation
        // block, and the numpad Divide.
        (VK_NUMPAD0, Some(0x52), false),
        (VK_NUMPAD1, Some(0x4F), false),
        (VK_NUMPAD2, Some(0x50), false),
        (VK_NUMPAD3, Some(0x51), false),
        (VK_NUMPAD4, Some(0x4B), false),
        (VK_NUMPAD5, Some(0x4C), false),
        (VK_NUMPAD6, Some(0x4D), false),
        (VK_NUMPAD7, Some(0x47), false),
        (VK_NUMPAD8, Some(0x48), false),
        (VK_NUMPAD9, Some(0x49), false),
        (VK_DIVIDE, Some(0x35), true),
        // Pause, whose documented code is the 0xE1 sequence 0xE11D45, and
        // NumLock, whose table entry carries no prefix.
        (VK_PAUSE, None, false),
        (VK_NUMLOCK, Some(0x45), false),
        // The media keys.
        (VK_MEDIA_PLAY_PAUSE, Some(0x22), true),
        (VK_VOLUME_UP, Some(0x30), true),
        (VK_VOLUME_DOWN, Some(0x2E), true),
        (VK_VOLUME_MUTE, Some(0x20), true),
        (VK_MEDIA_STOP, Some(0x24), true),
        (VK_MEDIA_PREV_TRACK, Some(0x10), true),
        (VK_MEDIA_NEXT_TRACK, Some(0x19), true),
    ];

    /// The records of the layout-independent keys (cut D6, D7, D17), read
    /// through `MapVirtualKeyW`, which only queries the calling thread's
    /// layout, so this test injects nothing. Every key is checked against
    /// Microsoft's documented low byte, against the low byte of whatever
    /// the table returned and against the rule of D17 applied to whatever
    /// the table returned; the documented outcome is asserted for the keys
    /// of Microsoft's list, so the flag does not depend on the Windows
    /// build: on the build this was measured on (10.0.26300) the OS gives
    /// the ten navigation keys no prefix, and the layouts `0x04090409` and
    /// `0x04190419` agree on that.
    #[test]
    fn the_table_holds_the_scan_codes_of_the_layout_independent_keys() {
        let table = ScanTable::from_map_virtual_key();
        let mut report = String::new();
        for &(vk, documented, expected_extended) in DOCUMENTED {
            let raw = table.lookup(vk);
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
            if let Some(documented) = documented
                && ki.wScan != u16::from(documented)
            {
                report += &format!(
                    "{vk:?}: wScan is {:#06X}, Microsoft's table gives {documented:#04X}\n",
                    ki.wScan
                );
            }
            let extended = ki.dwFlags.0 & KEYEVENTF_EXTENDEDKEY.0 != 0;
            // The documented outcome is asserted for the keys of the list
            // only (ruling R2-M1): for a key whose documented flag is
            // `false` the rule line below is the assertion, because a build
            // that prefixes such a key - Microsoft's table gives Print
            // Screen, Pause, NumLock and the keypad Enter an `0xE0` form -
            // must keep the flag the OS gives it.
            if expected_extended && extended != expected_extended {
                report += &format!(
                    "{vk:?}: the record's extended flag is {extended}, expected {expected_extended}\n"
                );
            }
            let os_prefix = ((raw >> 8) & 0xFF) == 0xE0;
            let rule = ki.wScan != 0 && (os_prefix || expected_extended);
            if extended != rule {
                report += &format!(
                    "{vk:?}: the record's extended flag is {extended}, the rule of D17 gives {rule}\n"
                );
            }
            if ki.time != 0 {
                report += &format!("{vk:?}: the record's time is {}\n", ki.time);
            }
            if ki.dwExtraInfo != injected_sentinel() {
                report += &format!("{vk:?}: the record carries no sentinel\n");
            }
        }
        assert!(report.is_empty(), "{report}");
    }

    /// The OS prefix sets the flag on its own, for a key that is not on
    /// Microsoft's extended-key list (cut D17, rulings Q9 and R2-F1): a
    /// build that prefixes such a key must not lose the flag. The table is
    /// synthetic, so the test does not depend on what this machine gives.
    #[test]
    fn the_os_prefix_sets_the_flag_for_a_key_that_is_not_on_the_list() {
        assert!(
            !EXTENDED.get(usize::from(VK_A.0)).copied().unwrap_or(false),
            "the key of this test is off Microsoft's list"
        );
        let mut raw = [0_u32; 256];
        raw[usize::from(VK_A.0)] = 0xE01E;
        let table = ScanTable { raw };
        let ki = keyboard(input_of(Stroke::key_down(VK_A), &table));
        assert_eq!(ki.wScan, 0x1E);
        assert!(
            ki.dwFlags.0 & KEYEVENTF_EXTENDEDKEY.0 != 0,
            "the OS prefix gives the flag even for a key off the list"
        );
    }

    /// The extended-key index and the documented list cannot disagree (cut
    /// D17): the index is built from the list at compile time, and every key
    /// the module's table marks as extended is on the list, every key it
    /// marks as plain is not.
    #[test]
    fn the_extended_key_index_agrees_with_the_documented_list() {
        for code in 0..=0xFF_u16 {
            let vk = VIRTUAL_KEY(code);
            assert_eq!(
                EXTENDED.get(usize::from(code)).copied().unwrap_or(false),
                EXTENDED_KEYS.contains(&vk),
                "{vk:?}"
            );
        }
        for &(vk, _, expected_extended) in DOCUMENTED {
            assert_eq!(
                EXTENDED.get(usize::from(vk.0)).copied().unwrap_or(false),
                expected_extended,
                "{vk:?} is on Microsoft's extended-key list or not"
            );
        }
    }

    /// No record carries `KEYEVENTF_EXTENDEDKEY` with `wScan == 0` (cut
    /// D17): the mask key, a batch built with the zero table - where the
    /// list says Left and RCtrl are extended and the table gives them no
    /// code - and a virtual key above `0xFF`.
    #[test]
    fn a_record_without_a_scan_code_never_carries_the_extended_flag() {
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
                "{stroke:?} carries the extended flag without a scan code"
            );
        }
        let mask = keyboard(input_of(
            Stroke::key_down(VIRTUAL_KEY(MENU_MASK_VK)),
            table(),
        ));
        assert_eq!(mask.wScan, 0, "the mask key has no scan code");
        assert_eq!(
            mask.dwFlags.0 & KEYEVENTF_EXTENDEDKEY.0,
            0,
            "the mask key carries the extended flag"
        );
        let above = keyboard(input_of(Stroke::key_down(VIRTUAL_KEY(0xFFFF)), table()));
        assert_eq!(above.wScan, 0, "a key above 0xFF is not in the table");
        assert_eq!(
            above.dwFlags.0 & KEYEVENTF_EXTENDEDKEY.0,
            0,
            "a key above 0xFF carries the extended flag"
        );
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

    /// A full batch takes no mask (cut D17, R1-M2): the mask is two strokes,
    /// and a batch with no room for both refuses it instead of writing past
    /// its array.
    #[test]
    fn a_full_batch_takes_no_mask() {
        let mut batch = Batch::new();
        for _ in 0..BATCH_CAPACITY / 2 {
            assert!(batch.push_press(VK_LEFT), "the batch has room");
        }
        assert_eq!(batch.strokes().len(), BATCH_CAPACITY);
        assert!(!batch.push_mask(), "a full batch takes the mask");
        assert_eq!(batch.strokes().len(), BATCH_CAPACITY);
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
    /// extended flag however high the unit is (K1-I1, D17): `KEYEVENTF_UNICODE`
    /// takes the character from `wScan` and requires `wVk == 0`, so a unit
    /// in `0xE000`-`0xE0FF` would otherwise go out as another character. The
    /// units `0x5B`, `0x1D` and `0x4B` are the codes of LWin, RCtrl and Left,
    /// which are on Microsoft's extended-key list: the list is not consulted
    /// for a Unicode stroke.
    #[test]
    fn a_unicode_stroke_is_the_unit_itself_with_no_extended_flag() {
        for (unit, up) in [
            (0xE000_u16, false),
            (0xE0FF, true),
            (0x5B, false),
            (0x1D, true),
            (0x4B, false),
        ] {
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
