//! The latency bench of roadmap item 2.2: the cost of the key path, how late
//! a gesture deadline fires, and how fast the message loop answers a sent
//! message, which is how the low-level keyboard hook reaches it. Every later
//! lane runs it on its parent and on its HEAD and compares the two.
//!
//! It is one ignored test, so the default `cargo test` neither runs it nor
//! prints anything. Run it in a release build, alone:
//!
//! ```text
//! KS_BENCH_OUT=<file> KS_BENCH_LABEL=<label> cargo test --release --locked --lib bench::latency_bench -- --ignored --exact --test-threads=1
//! ```
//!
//! It appends one Markdown table to `KS_BENCH_OUT`, headed by
//! `KS_BENCH_LABEL`. No test installs a hook here or injects input: the
//! adapter rows call the extern callback the way the dispatcher would, with
//! no hook installed, on bindings whose action is `DoNothing` or a slow
//! action that a recording runner takes; the loop rows send `WM_NULL` to a
//! message-only window of this process.
//!
//! Rows (n samples each):
//!
//! - R1: `Engine::on_key` per event of a typing script (letters, Shift,
//!   Space; nothing bound) on the template's bindings with a CapsLock Tap
//!   and Hold, an LShift DoubleTap, a chord and a sequence.
//! - R2: `Engine::on_key` per event of CapsLock Tap(200) + Hold(200) presses
//!   (down, 80 ms, up) and F13 Hold presses.
//! - R3: `Engine::on_timer` for armed Holds.
//! - R4: the adapter's key path, `keyboard_hook_callback` on the
//!   process-wide hook, F13 bound to `DoNothing` and A unbound, down and up,
//!   with the bench thread as the main thread (`hook::main_thread`).
//! - R5: the key-down callback of an F13 Hold(50) press, which sets the main
//!   thread's gesture timer.
//! - R6: how late an F13 Hold(d) fires its macro, for d of 5, 20, 50 and 200
//!   ms: the recording runner's time less the key-down's less d. The bench
//!   thread runs the main loop until a helper ends it at the record.
//! - R7: the round trip of `SendMessageTimeoutW(WM_NULL)` to a window of a
//!   thread that runs the daemon's main loop (`MainThread::run`).
//! - R8, only with `KS_BENCH_LOAD=1`: with a busy thread at normal priority
//!   on every core, the one-way delivery of a sent message to the main
//!   loop's window procedure (the time it enters it less the time before the
//!   send, as a low-level hook call reaches the daemon), with the loop thread
//!   at `THREAD_PRIORITY_NORMAL` and then at `THREAD_PRIORITY_HIGHEST`, and
//!   the round trips of the same sends. It loads every core for a few
//!   seconds, as a build does, which is why it is opt-in.
//! - R9: the key-down callback of F13 bound to `DoNothing` with
//!   `when: AppEquals("no-such.exe")`, which the bench machine's real
//!   foreground window does not satisfy (read only): the cost of a `when:`
//!   on the executable name. Each key-up is called, not timed.
//! - R10: the same with `when: TitleContains("no-such-title")`: the cost
//!   of a `when:` on the title.
//! - R11: the key-up callback of a swallowed F13 press bound to
//!   `DoNothing`; each key-down is called, not timed.
//! - R12: the key-down and key-up callbacks of the unbound A: an ordinary
//!   key.
//! - R12m: the key-down callback of the unbound A while the daemon's own
//!   injected LCtrl is down: before each sample an untimed callback of the
//!   LCtrl key-down with the sentinel, after it the A key-up and the LCtrl
//!   key-up, untimed (roadmap item 2.5). Where the engine follows the
//!   daemon's injected modifiers, the key-down asks Windows about LCtrl
//!   once; the bench machine's keyboard has it up.
//! - R12m2: R12m with LCtrl and LShift injected.
//! - R13: R7 with the daemon's control window, and so the thread's default
//!   IME window, created on the loop thread before it runs (roadmap item
//!   2.3). It may write a session-notification warning to the log, which
//!   the bench does not show.
//! - R14: steady typing with the hook watchdog ticking (roadmap item 2.4,
//!   ruling L1): the callbacks of R12, one every millisecond, each right
//!   after one synthetic raw key event that the watchdog's thread, started
//!   on the process-wide hook's heartbeat, leaves queued and reads at its
//!   ticks, four times a second, on another core. The callback's own extra
//!   work is the heartbeat's one atomic increment, which R12 pays too.
//! - R14c: R14's control (ruling V3-I2): the same pacing and the same
//!   posted message right before each call, to a thread that never reads
//!   its queue, and no watchdog. R14 less R14c is what the ticking watchdog
//!   costs a callback; R14 less R12 adds the pacing and the post.
//! - R15: what the rejected design would have added per key event on the
//!   main thread (cut D1): `PostMessageW`, `PeekMessageW` and
//!   `DispatchMessageW` of one message to a window of the bench thread
//!   whose procedure calls `GetRawInputData` (on a null handle, which fails
//!   at once) and `DefWindowProcW`. An in-thread lower bound: no wake-up and
//!   no copy of real raw input.
//! - R16: the key-down callback of the first key of a burst, which wakes
//!   the idle watchdog: a raw key event right before the call, so that the
//!   thread's one wake and first pass run next to it, on another core. A
//!   watchdog per sample, started and stopped outside the timing; it takes
//!   about a quarter of a second per sample. It times the worst order of
//!   cut Q6, a key's raw input before its hook call, and the wake happens
//!   once per burst of keys. Gated since roadmap item 2.5 (ruling L3, which
//!   supersedes the declared row of ruling L2): its p50 stays within R12's
//!   p50 plus 20 us; its p99 is reported.
//! - R17t: one `GetTickCount`, the mean of 1000 calls per sample (roadmap
//!   item 2.5).
//! - R17a: one `GetAsyncKeyState(VK_F13)`, which only reads, the mean of
//!   1000 calls per sample (roadmap item 2.5).
//! - R18: the main thread's read of the modifiers between key events
//!   (`MainState::resync_if_due`, roadmap item 2.5) on the bench thread as
//!   the main thread, each after an untimed note of hidden input that makes
//!   it due: the eight sided modifiers from the live key state, which only
//!   reads.
//! - R17c: one `GetClassWord(GCW_ATOM)` of the bench machine's foreground
//!   window, read once before the row, the mean of 1000 calls per sample:
//!   what a `SwitchLanguage` firing reads to tell a dialog (owner report
//!   2026-10-30). Provisional bound: p50 at most 1.0 us.
//! - R17g: `platform::focus::focus_window_of` of the same window
//!   (`GetWindowThreadProcessId`, then `GetGUIThreadInfo` of its thread),
//!   the mean of 1000 calls per sample: what the firing reads in a dialog.
//!   Provisional bound: p50 at most 5.0 us.
//!
//!   Both only read. With no foreground window (a locked session), or one
//!   that went away during the row, they would time the failure path, so an
//!   untimed read before and after the samples checks that both succeed;
//!   if one does not, the row's text starts with "NOT MEASURED".
//! - R27: the key-down callback of F13 bound to `Text("Kind regards,
//!   Ivan")`, which the callback queues for an executor whose runner only
//!   records, attached as for R6 (lane feat-text-action). Each key-up is
//!   called and the record awaited, both untimed, so the queue never fills
//!   and every sample times a queued submit. Evidence; a `Text` must not
//!   cost more on the hook path than a `Launch`.
//! - R27l: R27 with `Launch(exe: "no-such.exe")`, its twin, which also
//!   copies its `String` at the firing.
//! - R28: R27 with `Paste("Kind regards, Ivan")`, 2000 samples, queued for
//!   an executor whose clipboard and keys are fakes (lane
//!   feat-clipboard-paste). The fake desk holds a modifier, so a first,
//!   untimed press leaves a paste waiting and every timed one is dropped
//!   behind it and counted; between samples the bench spins, untimed and
//!   for at most 2 s, until the executor took the job, then 20 us more for
//!   the executor's pass to end, so no sample follows an idle wait. Bound:
//!   p50 at most R27's p50 plus 1.0 us, and at most 20 us.
//!
//! - R19: the key-down and key-up callbacks of the unbound A with a
//!   fifty-binding config, alternating and both timed: the key path with
//!   fifty bindings (roadmap item 3.5). It gates on p99 at most 100 us.
//! - R19b: the key-down callback of F5, whose binding wins because its
//!   `when:` holds: a decided key with fifty bindings. Each key-up is
//!   called, not timed.
//! - R19c: the key-down callback of F9, the first key of the chord of
//!   F9+F10, which was started before the samples: a pending chord key,
//!   suppressed, with no timer armed inside the timed region. Each key-up
//!   is called, not timed.
//! - R19w: R19 with the same fifty bindings and four title conditions on
//!   the chords and the sequences: what the before-match `when:` costs
//!   every key. The title is read through the main thread's foreground
//!   cache, the source the engine reads, and a row whose foreground window
//!   has no title is reported as NOT MEASURED, so that it cannot pass
//!   without having measured the title path.
//! - R19 and R19w report a second line, `<id> (key-down samples)`: the
//!   even indices of the row's samples, which are its `WM_KEYDOWN` half,
//!   because the row alternates `WM_KEYDOWN` and `WM_KEYUP` from index 0
//!   and its own median lands on the key-up half. The gate of
//!   p3-3.2-seq-chord-matching compares those key-down means.
//! - R19e: `Engine::on_key` over the bench's typing script with the
//!   fifty-binding config, batch-timed: the mean of 1000 events per
//!   sample, a fresh engine per sample, because R1-R3 sit at the 0.1 us
//!   `Instant` floor. Evidence.
//! - R20: `Engine::on_key` over a sequence start and completion of
//!   `TYPING_CONFIG`'s `["F13", "F16"]`, batch-timed like R19e. It shows
//!   what the key list of a completed sequence was worth. Evidence.
//! - R17f: one `GetForegroundWindow`, the mean of 1000 calls per sample:
//!   what a foreground read costs before it reads anything. Evidence.
//! - R17p: one `PostMessageW` to the bench's own message-only window,
//!   drained outside the timing: what a `SwitchLanguage` or a
//!   `PostMessage` action costs on the hook path. Evidence.
//!
//! - R21: the build half of `send_counted` for the masked `PressKey(Left)`
//!   batch, through `input::build_records`: `Batch::new()`, `push_mask()`,
//!   `push_press(VK_LEFT)`, the 16-slot buffer, the four `input_of` writes
//!   and the slice over them, with no `SendInput`. Its setup fills the scan
//!   table once, so the writes read the real table. Evidence: R22 is the
//!   gate of this path.
//! - R21v: one `MapVirtualKeyW(VK_LEFT, MAPVK_VK_TO_VSC_EX)`, the mean of
//!   1000 calls per sample: the read-only call that the scan-code table of
//!   roadmap item 3.1 replaces on the key path. It reads the calling
//!   thread's keyboard layout and injects nothing. A probe, never a gate.
//! - R22: `carry_out` of `Decision { mask: true, fire: [PressKey(VK_LEFT)],
//!   .. }`, the gate of the input module's action path (roadmap item 3.1).
//!   The decisions are built before the samples and what `carry_out` leaves
//!   recorded on this thread is drained after every sample, outside the
//!   timing; on a tree without the module a sample therefore contains the
//!   thread-local `Vec` push of the recorded fast action, where the module's
//!   recorder writes a fixed array.
//!
//! Every event the callback rows hand the callback carries the tick count
//! as its time stamp, as Windows' events do, and an injected one the
//! `LLKHF_INJECTED` flag as well.

use std::fmt::Write as _;
use std::io::Write as _;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, LazyLock, Mutex, PoisonError, mpsc};
use std::thread;
use std::time::{Duration, Instant};

use windows::Win32::{
    Foundation::*,
    System::{
        LibraryLoader::GetModuleHandleW,
        SystemInformation::GetTickCount,
        Threading::{
            GetCurrentThread, GetCurrentThreadId, SetThreadPriority, THREAD_PRIORITY,
            THREAD_PRIORITY_HIGHEST, THREAD_PRIORITY_NORMAL,
        },
    },
    UI::{
        Input::{
            GetRawInputData, HRAWINPUT, KeyboardAndMouse::*, RAWINPUT, RAWINPUTHEADER, RID_INPUT,
        },
        WindowsAndMessaging::*,
    },
};
use windows::core::w;

use crate::config::from_ron_str;
use crate::core::constants::injected_sentinel;
use crate::core::executor::testing::{FakeDesk, FakeRunner, leaked_counters};
use crate::core::executor::{Executor, QUEUE_CAPACITY};
use crate::core::windows_actions::{BindAction, fast_actions_run};
use crate::data::binding::{Binding, BlockerMode};
use crate::data::condition::Condition;
use crate::data::key_combination::KeyCombination;
use crate::data::paste::PasteSpec;
use crate::data::sequence::SequenceStep;
use crate::data::trigger::Trigger;
use crate::data::vk_name::parse_vk;
use crate::engine::{Decision, Engine, Env, KeyDirection, KeyEvent, sort_by_specificity};
use crate::hook::control_window::{CONTROL_CLASS, ControlWindow};
use crate::hook::health::{ReinstallOutcome, ReinstallRequest};
use crate::hook::keyboard_hook::KeyboardHook;
use crate::hook::keyboard_hook_callback::{carry_out, get_hook, keyboard_hook_callback};
use crate::hook::main_thread::{MainThread, MainThreadError, note_hidden_input, with_main};
use crate::hook::watchdog::{HookWatchdog, RequestReinstall, SYNTHETIC_RAW};
use crate::logging::counters::Counter;
use crate::platform::focus;

/// One row of the table: its label, what it measures and its samples.
struct Row {
    id: &'static str,
    what: &'static str,
    samples: Vec<Duration>,
    /// The key-down half of `samples`, for a row that times both halves
    /// of a key press; `None` for every other row.
    key_down: Option<Vec<Duration>>,
}

/// n, mean, p50, p99 and max of `samples`, in microseconds.
fn summary(samples: &[Duration]) -> String {
    let mut sorted = samples.to_vec();
    sorted.sort();
    let n = sorted.len();
    if n == 0 {
        return "| 0 | - | - | - | - |".to_owned();
    }
    let us = |d: Duration| d.as_secs_f64() * 1e6;
    let mean = sorted.iter().map(|d| us(*d)).sum::<f64>() / n as f64;
    let at = |q: f64| sorted[((n as f64 * q).ceil() as usize).clamp(1, n) - 1];
    format!(
        "| {n} | {mean:.3} | {:.3} | {:.3} | {:.3} |",
        us(at(0.50)),
        us(at(0.99)),
        us(sorted[n - 1])
    )
}

/// An [`Env`] for the engine rows: a clock the bench moves and the key
/// state Windows would have, from the events the engine let through.
struct BenchEnv {
    now: std::cell::Cell<Instant>,
    os_down: std::cell::RefCell<[bool; 256]>,
}

impl BenchEnv {
    fn new() -> Self {
        Self {
            now: std::cell::Cell::new(Instant::now()),
            os_down: std::cell::RefCell::new([false; 256]),
        }
    }

    fn advance(&self, ms: u64) {
        self.now.set(self.now.get() + Duration::from_millis(ms));
    }

    /// Records what Windows saw of `event` once the engine decided it.
    fn seen(&self, event: KeyEvent, suppressed: bool) {
        if !suppressed {
            self.os_down.borrow_mut()[usize::from(event.vk.0 & 0xFF)] =
                event.direction == KeyDirection::Down;
        }
    }
}

impl Env for BenchEnv {
    fn now(&self) -> Instant {
        self.now.get()
    }

    fn os_key_down(&self, vk: VIRTUAL_KEY) -> bool {
        let down = self.os_down.borrow();
        let at = |key: VIRTUAL_KEY| down[usize::from(key.0 & 0xFF)];
        match vk {
            VK_SHIFT => at(VK_LSHIFT) || at(VK_RSHIFT),
            VK_CONTROL => at(VK_LCONTROL) || at(VK_RCONTROL),
            VK_MENU => at(VK_LMENU) || at(VK_RMENU),
            other => at(other),
        }
    }

    fn foreground_app(&self) -> Option<&str> {
        None
    }

    fn foreground_title(&self) -> Option<&str> {
        None
    }
}

fn bindings(ron: &str) -> Vec<Binding> {
    let mut bindings = from_ron_str(ron).expect("invariant: the bench configs load");
    sort_by_specificity(&mut bindings);
    bindings
}

/// The template's two bindings, without `block_original_combo` (which reads
/// the registry), with the README's CapsLock pair in front, the template's
/// LShift DoubleTap, a chord and a sequence.
const TYPING_CONFIG: &str = r#"( bindings: [
    (keys: "CapsLock", action: SwitchLanguage, trigger: Tap(200)),
    (keys: "CapsLock", action: PressKey("LShift"), trigger: Hold(200)),
    (keys: "CapsLock", action: SwitchLanguage),
    (keys: "Shift+CapsLock", action: ToggleCapsLock),
    (keys: "LShift", action: ToggleCapsLock, trigger: DoubleTap(250)),
    (chord: (keys: ["F14", "F15"], window_ms: 50), action: SwitchLanguage),
    (sequence: (steps: ["F13", "F16"]), action: SwitchLanguage),
] )"#;

const GESTURE_CONFIG: &str = r#"( bindings: [
    (keys: "CapsLock", action: SwitchLanguage, trigger: Tap(200)),
    (keys: "CapsLock", action: PressKey("LShift"), trigger: Hold(200)),
    (keys: "F13", action: DoNothing, trigger: Hold(300)),
] )"#;

/// The fifty-binding config of roadmap item 3.5: the template's two, 20
/// plain `keys` combos, 8 `keys` combos with a `when:`, 8 deferred
/// gestures, 4 chords and 4 sequences, plus the four auto-blockers the
/// bench appends in code (46 + 4 = 50).
///
/// No binding sets `block_original_combo`, so the loader adds no blocker
/// of its own and reads no registry: the count is 50 on every machine.
/// Every key is used by at most one binding and no binding matches a bare
/// letter, so each row measures what it says: R19's unbound A, R19b's F5
/// and R19c's F9 have one binding each.
const BUDGET_CONFIG: &str = r#"( bindings: [
    // 1-2: the template's two, without block_original_combo (the registry).
    (keys: "CapsLock", action: SwitchLanguage),
    (keys: "Shift+CapsLock", action: ToggleCapsLock),

    // 3-22: 20 plain keys combos, letters with Ctrl/Alt/Shift/Win.
    (keys: "Ctrl+A", action: DoNothing),
    (keys: "Ctrl+B", action: DoNothing),
    (keys: "Alt+C", action: DoNothing),
    (keys: "Alt+D", action: DoNothing),
    (keys: "Shift+E", action: DoNothing),
    (keys: "Shift+F", action: DoNothing),
    (keys: "Win+G", action: DoNothing),
    (keys: "Win+H", action: DoNothing),
    (keys: "Ctrl+Alt+I", action: DoNothing),
    (keys: "Ctrl+Alt+J", action: DoNothing),
    (keys: "Ctrl+Shift+K", action: DoNothing),
    (keys: "Ctrl+Shift+L", action: DoNothing),
    (keys: "Alt+Shift+M", action: DoNothing),
    (keys: "Alt+Shift+N", action: DoNothing),
    (keys: "Ctrl+Win+O", action: DoNothing),
    (keys: "Ctrl+Win+P", action: DoNothing),
    (keys: "Ctrl+Q", action: DoNothing),
    (keys: "Alt+R", action: DoNothing),
    (keys: "Shift+S", action: DoNothing),
    (keys: "Win+T", action: DoNothing),

    // 23-30: 8 keys combos with a when:.
    (keys: "F1", action: DoNothing, when: AppEquals("no-such.exe")),
    (keys: "F2", action: DoNothing, when: TitleContains("no-such-title")),
    (keys: "F3", action: DoNothing, when: And([
        AppEquals("no-such.exe"),
        TitleContains("no-such-title"),
    ])),
    (keys: "F4", action: DoNothing, when: Or([
        AppEquals("no-such.exe"),
        TitleContains("no-such-title"),
    ])),
    (keys: "F5", action: DoNothing, when: Not(AppEquals("no-such.exe"))),
    (keys: "F6", action: DoNothing, when: Not(TitleContains("no-such-title"))),
    (keys: "F7", action: DoNothing, when: And([
        AppEquals("no-such.exe"),
        Not(TitleContains("no-such-title")),
    ])),
    (keys: "F8", action: DoNothing, when: Or([
        AppEquals("no-such.exe"),
        Not(TitleContains("no-such-title")),
    ])),

    // 31-38: 8 deferred gestures (Tap, Hold, DoubleTap).
    (keys: "F17", action: DoNothing, trigger: Tap(200)),
    (keys: "F18", action: DoNothing, trigger: Hold(200)),
    (keys: "F19", action: DoNothing, trigger: DoubleTap(250)),
    (keys: "F20", action: DoNothing, trigger: Tap(150)),
    (keys: "F21", action: DoNothing, trigger: Hold(300)),
    (keys: "F22", action: DoNothing, trigger: DoubleTap(200)),
    (keys: "F23", action: DoNothing, trigger: Tap(250)),
    (keys: "F24", action: DoNothing, trigger: Hold(250)),

    // 39-42: 4 chords, no when:.
    (chord: (keys: ["F9", "F10"], window_ms: 10000), action: DoNothing),
    (chord: (keys: ["F11", "F12"], window_ms: 50), action: DoNothing),
    (chord: (keys: ["F13", "F14"], window_ms: 50), action: DoNothing),
    (chord: (keys: ["F15", "F16"], window_ms: 50), action: DoNothing),

    // 43-46: 4 sequences, no when:.
    (sequence: (steps: ["Ctrl+U", "Ctrl+V"], max_gap_ms: 500), action: DoNothing),
    (sequence: (steps: ["Ctrl+W", "Ctrl+X"], max_gap_ms: 500), action: DoNothing),
    (sequence: (steps: ["Ctrl+Y", "Ctrl+Z"], max_gap_ms: 500), action: DoNothing),
    (sequence: (steps: ["Alt+U", "Alt+V"], max_gap_ms: 500), action: DoNothing),
] )"#;

/// The same fifty bindings with exactly four clauses added: a title
/// condition on the first and the third chord and on the first and the
/// third sequence. Those are the kinds whose `when:` is asked before
/// their keys are compared, so the title is read on every key-down that
/// is not a repeat; a `keys` binding's `when:` is asked only after its
/// keys match, so it costs nothing on an unrelated key.
const BUDGET_TITLE_CONFIG: &str = r#"( bindings: [
    // 1-2: the template's two, without block_original_combo (the registry).
    (keys: "CapsLock", action: SwitchLanguage),
    (keys: "Shift+CapsLock", action: ToggleCapsLock),

    // 3-22: 20 plain keys combos, letters with Ctrl/Alt/Shift/Win.
    (keys: "Ctrl+A", action: DoNothing),
    (keys: "Ctrl+B", action: DoNothing),
    (keys: "Alt+C", action: DoNothing),
    (keys: "Alt+D", action: DoNothing),
    (keys: "Shift+E", action: DoNothing),
    (keys: "Shift+F", action: DoNothing),
    (keys: "Win+G", action: DoNothing),
    (keys: "Win+H", action: DoNothing),
    (keys: "Ctrl+Alt+I", action: DoNothing),
    (keys: "Ctrl+Alt+J", action: DoNothing),
    (keys: "Ctrl+Shift+K", action: DoNothing),
    (keys: "Ctrl+Shift+L", action: DoNothing),
    (keys: "Alt+Shift+M", action: DoNothing),
    (keys: "Alt+Shift+N", action: DoNothing),
    (keys: "Ctrl+Win+O", action: DoNothing),
    (keys: "Ctrl+Win+P", action: DoNothing),
    (keys: "Ctrl+Q", action: DoNothing),
    (keys: "Alt+R", action: DoNothing),
    (keys: "Shift+S", action: DoNothing),
    (keys: "Win+T", action: DoNothing),

    // 23-30: 8 keys combos with a when:.
    (keys: "F1", action: DoNothing, when: AppEquals("no-such.exe")),
    (keys: "F2", action: DoNothing, when: TitleContains("no-such-title")),
    (keys: "F3", action: DoNothing, when: And([
        AppEquals("no-such.exe"),
        TitleContains("no-such-title"),
    ])),
    (keys: "F4", action: DoNothing, when: Or([
        AppEquals("no-such.exe"),
        TitleContains("no-such-title"),
    ])),
    (keys: "F5", action: DoNothing, when: Not(AppEquals("no-such.exe"))),
    (keys: "F6", action: DoNothing, when: Not(TitleContains("no-such-title"))),
    (keys: "F7", action: DoNothing, when: And([
        AppEquals("no-such.exe"),
        Not(TitleContains("no-such-title")),
    ])),
    (keys: "F8", action: DoNothing, when: Or([
        AppEquals("no-such.exe"),
        Not(TitleContains("no-such-title")),
    ])),

    // 31-38: 8 deferred gestures (Tap, Hold, DoubleTap).
    (keys: "F17", action: DoNothing, trigger: Tap(200)),
    (keys: "F18", action: DoNothing, trigger: Hold(200)),
    (keys: "F19", action: DoNothing, trigger: DoubleTap(250)),
    (keys: "F20", action: DoNothing, trigger: Tap(150)),
    (keys: "F21", action: DoNothing, trigger: Hold(300)),
    (keys: "F22", action: DoNothing, trigger: DoubleTap(200)),
    (keys: "F23", action: DoNothing, trigger: Tap(250)),
    (keys: "F24", action: DoNothing, trigger: Hold(250)),

    // 39-42: 4 chords, the first and the third with a when:.
    (chord: (keys: ["F9", "F10"], window_ms: 10000), action: DoNothing, when: TitleContains("no-such-title")),
    (chord: (keys: ["F11", "F12"], window_ms: 50), action: DoNothing),
    (chord: (keys: ["F13", "F14"], window_ms: 50), action: DoNothing, when: TitleContains("no-such-title")),
    (chord: (keys: ["F15", "F16"], window_ms: 50), action: DoNothing),

    // 43-46: 4 sequences, the first and the third with a when:.
    (sequence: (steps: ["Ctrl+U", "Ctrl+V"], max_gap_ms: 500), action: DoNothing, when: TitleContains("no-such-title")),
    (sequence: (steps: ["Ctrl+W", "Ctrl+X"], max_gap_ms: 500), action: DoNothing),
    (sequence: (steps: ["Ctrl+Y", "Ctrl+Z"], max_gap_ms: 500), action: DoNothing, when: TitleContains("no-such-title")),
    (sequence: (steps: ["Alt+U", "Alt+V"], max_gap_ms: 500), action: DoNothing),
] )"#;

/// The four auto-blockers the bench appends to the fifty-binding config.
/// They are built in code, not read from a config: their hotkeys are
/// Windows' own, and the loader's lookup of them would read the registry,
/// so the config's shape would depend on the machine.
fn budget_blockers() -> Vec<Binding> {
    [
        KeyCombination::from_keys([VK_CONTROL, VK_MENU, VK_DELETE]),
        KeyCombination::from_keys([VK_MENU, VK_TAB]),
        KeyCombination::from_keys([VK_CONTROL, VK_SHIFT, VK_ESCAPE]),
        KeyCombination::from_keys([VK_CONTROL, VK_ESCAPE]),
    ]
    .into_iter()
    .map(|hotkey| Binding::new_auto_blocker(hotkey, BlockerMode::Swallow))
    .collect()
}

/// The fifty bindings of the budget config, in the order the engine visits
/// them: the file's own bindings, then the four auto-blockers, sorted by
/// specificity.
fn budget_bindings() -> Vec<Binding> {
    budget_bindings_of(BUDGET_CONFIG)
}

/// The fifty bindings of the budget config with the four title conditions.
fn budget_title_bindings() -> Vec<Binding> {
    budget_bindings_of(BUDGET_TITLE_CONFIG)
}

/// The fifty bindings of `ron`: the file's own, then the four
/// auto-blockers, sorted by specificity.
fn budget_bindings_of(ron: &str) -> Vec<Binding> {
    let mut bindings = from_ron_str(ron).expect("invariant: the bench configs load");
    bindings.extend(budget_blockers());
    sort_by_specificity(&mut bindings);
    bindings
}

/// The events of typing `text` once, with the left Shift for capitals, and
/// the clock step before each.
fn typing(text: &str) -> Vec<(u64, KeyEvent)> {
    let mut events = Vec::new();
    for c in text.chars() {
        let vk = match c {
            ' ' => VK_SPACE,
            c if c.is_ascii_alphabetic() => {
                parse_vk(&c.to_string()).expect("invariant: a letter has a key name")
            }
            _ => continue,
        };
        let shifted = c.is_ascii_uppercase();
        if shifted {
            events.push((40, KeyEvent::down(VK_LSHIFT)));
        }
        events.push((30, KeyEvent::down(vk)));
        events.push((60, KeyEvent::up(vk)));
        if shifted {
            events.push((20, KeyEvent::up(VK_LSHIFT)));
        }
    }
    events
}

/// R1: one engine per round of `per_round` events, each timed alone.
fn r1_typing(rounds: usize, per_round: usize) -> Vec<Duration> {
    let bindings = bindings(TYPING_CONFIG);
    let script = typing("The Quick brown Fox jumps over the Lazy dog and Types On ");
    let mut samples = Vec::with_capacity(rounds * per_round);
    for _ in 0..rounds {
        let env = BenchEnv::new();
        let mut engine = Engine::new();
        for (step, event) in script.iter().cycle().take(per_round) {
            env.advance(*step);
            let begun = Instant::now();
            let decision = engine.on_key(*event, &bindings, &env);
            samples.push(begun.elapsed());
            env.seen(*event, decision.suppress);
            let _ = std::hint::black_box(decision);
        }
    }
    samples
}

/// R2: CapsLock Tap and Hold presses released after 80 ms, and F13 Hold
/// presses released after 100 ms, every key event timed.
fn r2_gestures(events: usize) -> Vec<Duration> {
    let bindings = bindings(GESTURE_CONFIG);
    let env = BenchEnv::new();
    let mut engine = Engine::new();
    let script = [
        (50, KeyEvent::down(VK_CAPITAL)),
        (80, KeyEvent::up(VK_CAPITAL)),
        (50, KeyEvent::down(VK_F13)),
        (100, KeyEvent::up(VK_F13)),
    ];
    let mut samples = Vec::with_capacity(events);
    for (step, event) in script.iter().cycle().take(events) {
        env.advance(*step);
        let begun = Instant::now();
        let decision = engine.on_key(*event, &bindings, &env);
        samples.push(begun.elapsed());
        env.seen(*event, decision.suppress);
        let _ = std::hint::black_box(decision);
    }
    samples
}

/// R3: `on_timer` of each F13 Hold, armed by its key-down and fired at its
/// term, then released.
fn r3_timers(count: usize) -> Vec<Duration> {
    let bindings = bindings(GESTURE_CONFIG);
    let env = BenchEnv::new();
    let mut engine = Engine::new();
    let mut samples = Vec::with_capacity(count);
    for _ in 0..count {
        env.advance(50);
        let down = KeyEvent::down(VK_F13);
        let decision = engine.on_key(down, &bindings, &env);
        env.seen(down, decision.suppress);
        let token = decision.timers[0].token;
        env.advance(300);
        let begun = Instant::now();
        let fired = engine.on_timer(token);
        samples.push(begun.elapsed());
        let _ = std::hint::black_box(fired);
        let up = KeyEvent::up(VK_F13);
        let decision = engine.on_key(up, &bindings, &env);
        env.seen(up, decision.suppress);
    }
    samples
}

/// Calls the extern keyboard callback with one physical event of `vk`, as
/// the hook dispatcher would.
fn call_keyboard_callback(vk: VIRTUAL_KEY, msg: u32) -> LRESULT {
    call_callback_with(vk, msg, KBDLLHOOKSTRUCT_FLAGS(0), 0)
}

/// Calls the extern keyboard callback with one event of `vk` that the
/// daemon injected itself: the sentinel in `dwExtraInfo` and the
/// `LLKHF_INJECTED` flag, as Windows hands the hook a `SendInput` event.
fn call_injected_callback(vk: VIRTUAL_KEY, msg: u32) -> LRESULT {
    call_callback_with(vk, msg, LLKHF_INJECTED, injected_sentinel())
}

/// Calls the extern keyboard callback with one event of `vk`, stamped with
/// the tick count as Windows stamps its events.
fn call_callback_with(
    vk: VIRTUAL_KEY,
    msg: u32,
    flags: KBDLLHOOKSTRUCT_FLAGS,
    extra_info: usize,
) -> LRESULT {
    let info = KBDLLHOOKSTRUCT {
        vkCode: u32::from(vk.0),
        flags,
        // SAFETY: GetTickCount takes no arguments, reads no memory of ours
        // and cannot fail.
        time: unsafe { GetTickCount() },
        dwExtraInfo: extra_info,
        ..Default::default()
    };
    // SAFETY: code 0 is HC_ACTION, and lparam points to `info`, a
    // KBDLLHOOKSTRUCT on this stack frame that outlives the call: all the
    // callback dereferences. No hook is installed, so the pass path's
    // CallNextHookEx has no next hook procedure to call and delivers the
    // event nowhere.
    unsafe {
        keyboard_hook_callback(
            0,
            WPARAM(msg as usize),
            LPARAM(&info as *const KBDLLHOOKSTRUCT as isize),
        )
    }
}

/// R4: every event of F13 (bound to `DoNothing`) and A (unbound) pressed
/// and released in turn, through the extern callback.
fn r4_adapter(events: usize) -> Vec<Duration> {
    get_hook().update_bindings(vec![
        Binding::new(KeyCombination::new(VK_F13), BindAction::DoNothing)
            .with_allow_extra_modifiers(true),
    ]);
    let script = [
        (VK_F13, WM_KEYDOWN),
        (VK_F13, WM_KEYUP),
        (VK_A, WM_KEYDOWN),
        (VK_A, WM_KEYUP),
    ];
    let mut samples = Vec::with_capacity(events);
    for (vk, msg) in script.iter().cycle().take(events) {
        let begun = Instant::now();
        std::hint::black_box(call_keyboard_callback(*vk, *msg));
        samples.push(begun.elapsed());
    }
    samples
}

/// R5: the key-down callback of an F13 Hold(50) press, which starts its
/// timer; each press is released at once, so no Hold fires.
fn r5_hold_press(count: usize) -> Vec<Duration> {
    get_hook().update_bindings(vec![
        Binding::new(KeyCombination::new(VK_F13), BindAction::DoNothing)
            .with_trigger(Trigger::Hold(50))
            .with_allow_extra_modifiers(true),
    ]);
    let mut samples = Vec::with_capacity(count);
    for _ in 0..count {
        let begun = Instant::now();
        call_keyboard_callback(VK_F13, WM_KEYDOWN);
        samples.push(begun.elapsed());
        call_keyboard_callback(VK_F13, WM_KEYUP);
    }
    samples
}

/// R9 and R10: the key-down callback of F13 bound to `DoNothing` under
/// `condition`, which does not hold, so the binding's keys match, its
/// `when:` is asked and the key passes; each key-up is called, not timed.
fn r9_conditional_key_down(condition: Condition, count: usize) -> Vec<Duration> {
    get_hook().update_bindings(vec![
        Binding::new(KeyCombination::new(VK_F13), BindAction::DoNothing)
            .with_condition(condition)
            .with_allow_extra_modifiers(true),
    ]);
    let mut samples = Vec::with_capacity(count);
    for _ in 0..count {
        let begun = Instant::now();
        std::hint::black_box(call_keyboard_callback(VK_F13, WM_KEYDOWN));
        samples.push(begun.elapsed());
        call_keyboard_callback(VK_F13, WM_KEYUP);
    }
    samples
}

/// R11: the key-up callback of a swallowed F13 press bound to `DoNothing`;
/// each key-down is called, not timed.
fn r11_swallowed_key_up(count: usize) -> Vec<Duration> {
    get_hook().update_bindings(vec![
        Binding::new(KeyCombination::new(VK_F13), BindAction::DoNothing)
            .with_allow_extra_modifiers(true),
    ]);
    let mut samples = Vec::with_capacity(count);
    for _ in 0..count {
        call_keyboard_callback(VK_F13, WM_KEYDOWN);
        let begun = Instant::now();
        std::hint::black_box(call_keyboard_callback(VK_F13, WM_KEYUP));
        samples.push(begun.elapsed());
    }
    samples
}

/// R12: every key-down and key-up of the unbound A, with F13 bound to
/// `DoNothing`, through the extern callback: an ordinary key.
fn r12_ordinary_key(events: usize) -> Vec<Duration> {
    get_hook().update_bindings(vec![
        Binding::new(KeyCombination::new(VK_F13), BindAction::DoNothing)
            .with_allow_extra_modifiers(true),
    ]);
    let mut samples = Vec::with_capacity(events);
    for msg in [WM_KEYDOWN, WM_KEYUP].iter().cycle().take(events) {
        let begun = Instant::now();
        std::hint::black_box(call_keyboard_callback(VK_A, *msg));
        samples.push(begun.elapsed());
    }
    samples
}

/// R12m and R12m2: the key-down callback of the unbound A, with F13 bound to
/// `DoNothing`, while the daemon's own injected `held` modifiers are down.
/// Before each sample the injected key-downs, after it the A key-up and the
/// injected key-ups, in reverse, all untimed.
fn r12m_key_down_with_injected_modifiers(held: &[VIRTUAL_KEY], count: usize) -> Vec<Duration> {
    bind_f13_to_do_nothing();
    let mut samples = Vec::with_capacity(count);
    for _ in 0..count {
        for &modifier in held {
            call_injected_callback(modifier, WM_KEYDOWN);
        }
        let begun = Instant::now();
        std::hint::black_box(call_keyboard_callback(VK_A, WM_KEYDOWN));
        samples.push(begun.elapsed());
        call_keyboard_callback(VK_A, WM_KEYUP);
        for &modifier in held.iter().rev() {
            call_injected_callback(modifier, WM_KEYUP);
        }
    }
    samples
}

/// R17t and R17a: `count` samples, each the mean of `calls` calls of
/// `read`, timed together, so that the clock's own cost is spread over
/// them.
fn per_call(count: usize, calls: u32, read: impl Fn()) -> Vec<Duration> {
    (0..count)
        .map(|_| {
            let begun = Instant::now();
            for _ in 0..calls {
                read();
            }
            begun.elapsed() / calls
        })
        .collect()
}

/// R17t: one `GetTickCount`.
fn r17t_tick_count(count: usize) -> Vec<Duration> {
    per_call(count, 1000, || {
        // SAFETY: GetTickCount takes no arguments, reads no memory of ours
        // and cannot fail.
        std::hint::black_box(unsafe { GetTickCount() });
    })
}

/// R17a: one `GetAsyncKeyState` of F13, which only reads the key state.
fn r17a_async_key_state(count: usize) -> Vec<Duration> {
    per_call(count, 1000, || {
        // SAFETY: GetAsyncKeyState takes the key code by value, writes no
        // memory of ours and may be called from any thread.
        std::hint::black_box(unsafe { GetAsyncKeyState(i32::from(VK_F13.0)) });
    })
}

/// R21: the build half of `send_counted` for the masked `PressKey(Left)`
/// batch (roadmap item 3.1), through `input::build_records`: `Batch::new()`,
/// `push_mask()`, `push_press(VK_LEFT)`, the 16-slot buffer, the four
/// `input_of` writes and the slice over them. No `SendInput`: the wrapper
/// fills a buffer of its own and returns how many records the slice holds.
/// The table is filled once before the samples, so the writes read the real
/// one and not `ScanTable::ZERO`.
fn r21_build_records(count: usize) -> Vec<Duration> {
    use crate::platform::input::{Batch, build_records, init_scan_table};

    init_scan_table();
    let mut samples = Vec::with_capacity(count);
    for _ in 0..count {
        let begun = Instant::now();
        let mut batch = Batch::new();
        batch.push_mask();
        let _ = batch.push_press(VK_LEFT);
        std::hint::black_box(build_records(&batch));
        samples.push(begun.elapsed());
    }
    samples
}

/// R21v: one `MapVirtualKeyW(VK_LEFT, MAPVK_VK_TO_VSC_EX)`, which only reads
/// the calling thread's keyboard layout: the call that the scan-code table
/// of roadmap item 3.1 replaces on the key path.
fn r21v_map_virtual_key(count: usize) -> Vec<Duration> {
    per_call(count, 1000, || {
        // SAFETY: MapVirtualKeyW takes two scalars, reads no memory of ours
        // and only reads the calling thread's keyboard layout.
        std::hint::black_box(unsafe { MapVirtualKeyW(u32::from(VK_LEFT.0), MAPVK_VK_TO_VSC_EX) });
    })
}

/// R22: `carry_out` of a masked `PressKey(Left)` decision, the row that
/// gates the input module's action path (roadmap item 3.1). The decisions
/// are built before the samples and moved out of the `Vec` one by one, and
/// what `carry_out` leaves recorded on this thread is drained after every
/// sample, outside the timing, as R19b does.
fn r22_carry_out(count: usize) -> Vec<Duration> {
    let hook = KeyboardHook::new();
    let decisions: Vec<Decision> = (0..count)
        .map(|_| Decision {
            mask: true,
            fire: vec![BindAction::PressKey(VK_LEFT)],
            ..Decision::default()
        })
        .collect();
    let mut samples = Vec::with_capacity(count);
    for decision in decisions {
        let begun = Instant::now();
        std::hint::black_box(carry_out(&hook, decision));
        samples.push(begun.elapsed());
        let _ = fast_actions_run();
    }
    samples
}

/// R17c: one read of the class atom of `foreground`, as a language request
/// makes it to tell a dialog. The flag says whether an untimed read before
/// the samples and one after them both read a class, that is, whether the
/// row timed the read and not its failure.
fn r17c_class_atom(foreground: HWND, count: usize) -> (Vec<Duration>, bool) {
    let reads = || focus::class_atom(foreground) != 0;
    let before = reads();
    let samples = per_call(count, 1000, || {
        std::hint::black_box(focus::class_atom(foreground));
    });
    (samples, before && reads())
}

/// R17g: one read of the focus window of `foreground`'s thread, as a
/// language request makes it in a dialog; the flag as for R17c.
fn r17g_focus_window(foreground: HWND, count: usize) -> (Vec<Duration>, bool) {
    let reads = || focus::focus_window_of(foreground).is_ok();
    let before = reads();
    let samples = per_call(count, 1000, || {
        let _ = std::hint::black_box(focus::focus_window_of(foreground));
    });
    (samples, before && reads())
}

/// R18: the main thread's read of the modifiers between key events
/// (roadmap item 2.5), as its drain makes it on the bench thread as the main
/// thread: an untimed note of hidden input, then the timed read. It asks
/// the live key state of this machine, which only reads.
fn r18_main_thread_read(count: usize) -> Vec<Duration> {
    bind_f13_to_do_nothing();
    let hook = get_hook();
    let mut samples = Vec::with_capacity(count);
    for _ in 0..count {
        note_hidden_input();
        let begun = Instant::now();
        let read = with_main(|main| main.resync_if_due(hook));
        samples.push(begun.elapsed());
        assert_eq!(read, Some(true), "a note makes the read due");
    }
    samples
}

/// R19 and R19w: the key-down and key-up callbacks of the unbound A,
/// alternating and both timed, with fifty bindings: the key path with
/// fifty bindings. The two rows are built the same way, so that the gate
/// of p3-3.2-seq-chord-matching (R19w's key-down mean against R19's)
/// compares like with like.
fn r19_unbound_key(bindings: Vec<Binding>, events: usize) -> Vec<Duration> {
    get_hook().update_bindings(bindings);
    let mut samples = Vec::with_capacity(events);
    for msg in [WM_KEYDOWN, WM_KEYUP].iter().cycle().take(events) {
        let begun = Instant::now();
        std::hint::black_box(call_keyboard_callback(VK_A, *msg));
        samples.push(begun.elapsed());
    }
    samples
}

/// The key-down half of [`r19_unbound_key`]'s samples: the even indices,
/// since the row alternates `WM_KEYDOWN` and `WM_KEYUP` from index 0. The
/// gate of p3-3.2-seq-chord-matching compares these means, because the
/// row's own median lands on the key-up half.
fn key_down_samples(samples: &[Duration]) -> Vec<Duration> {
    samples.iter().step_by(2).copied().collect()
}

/// R19: [`r19_unbound_key`] with its key-down half beside it.
fn r19_row(bindings: Vec<Binding>, events: usize) -> Row {
    let samples = r19_unbound_key(bindings, events);
    let key_down = key_down_samples(&samples);
    Row {
        id: "R19",
        what: "keyboard_hook_callback, unbound A down and up, 50 bindings",
        samples,
        key_down: Some(key_down),
    }
}

/// R19b: the key-down callback of F5, whose binding wins because its
/// `when:` holds on any machine but one running `no-such.exe`: a
/// decided key with fifty bindings. Each key-up is called, not timed, and
/// the recorded fast action is drained after every sample, so that the
/// row does not measure the growth of the list of recorded actions.
fn r19b_conditional_key_down(events: usize) -> Vec<Duration> {
    get_hook().update_bindings(budget_bindings());
    let mut samples = Vec::with_capacity(events);
    for _ in 0..events {
        let begun = Instant::now();
        std::hint::black_box(call_keyboard_callback(VK_F5, WM_KEYDOWN));
        samples.push(begun.elapsed());
        call_keyboard_callback(VK_F5, WM_KEYUP);
        let _ = fast_actions_run();
    }
    samples
}

/// R19c: the key-down callback of F9, the first key of the chord of
/// F9+F10. The chord is started before the samples, outside the timing:
/// a `Started` chord arms a waitable timer on the main thread, and every
/// sample after it is the same work (a pending chord key, suppressed, with
/// no timer armed). Each key-up is called, not timed.
fn r19c_chord_key_down(events: usize) -> Vec<Duration> {
    get_hook().update_bindings(budget_bindings());
    call_keyboard_callback(VK_F9, WM_KEYDOWN);
    call_keyboard_callback(VK_F9, WM_KEYUP);
    let mut samples = Vec::with_capacity(events);
    for _ in 0..events {
        let begun = Instant::now();
        std::hint::black_box(call_keyboard_callback(VK_F9, WM_KEYDOWN));
        samples.push(begun.elapsed());
        call_keyboard_callback(VK_F9, WM_KEYUP);
    }
    samples
}

/// R19w: R19 with the title config, and the probe that says whether the
/// title path was exercised at all. The title is read through the main
/// thread's foreground cache, the same source the engine reads, so that
/// "the title was read" and "the engine read a title" cannot diverge. A
/// row whose foreground window has no title would measure the cheap path,
/// so it is reported as NOT MEASURED and stays out of the gate.
fn r19w_row(main: &MainThread, events: usize) -> Row {
    let title_read = main.foreground_title().is_some();
    let samples = r19_unbound_key(budget_title_bindings(), events);
    let key_down = key_down_samples(&samples);
    Row {
        id: "R19w",
        what: if title_read {
            "keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions"
        } else {
            "NOT MEASURED, the foreground window has no title: keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions"
        },
        samples,
        key_down: Some(key_down),
    }
}

/// R19e: `Engine::on_key` over the bench's typing script with the
/// fifty-binding config, batch-timed: the mean of 1000 events per
/// sample, a fresh engine per sample, because R1-R3 sit at the 0.1 us
/// `Instant` floor and a per-event measure cannot tell a change from
/// noise.
fn r19e_engine(samples: usize, events: usize) -> Vec<Duration> {
    let bindings = budget_bindings();
    let script = typing("The Quick brown Fox jumps over the Lazy dog and Types On ");
    let divisor = u32::try_from(events).unwrap_or(u32::MAX);
    let mut measured = Vec::with_capacity(samples);
    for _ in 0..samples {
        let env = BenchEnv::new();
        let mut engine = Engine::new();
        let begun = Instant::now();
        for (step, event) in script.iter().cycle().take(events) {
            env.advance(*step);
            let decision = engine.on_key(*event, &bindings, &env);
            env.seen(*event, decision.suppress);
            let _ = std::hint::black_box(decision);
        }
        measured.push(begun.elapsed() / divisor);
    }
    measured
}

/// R20: `Engine::on_key` over a sequence start and completion of
/// `TYPING_CONFIG`'s `["F13", "F16"]`, batch-timed like [`r19e_engine`]:
/// the mean of `events` events per sample, a fresh engine per sample. It
/// shows what the key list of a completed sequence was worth; it gates
/// nothing.
fn r20_sequence(samples: usize, events: usize) -> Vec<Duration> {
    let bindings = bindings(TYPING_CONFIG);
    let script = [
        (0, KeyEvent::down(VK_F13)),
        (30, KeyEvent::up(VK_F13)),
        (30, KeyEvent::down(VK_F16)),
        (30, KeyEvent::up(VK_F16)),
    ];
    let divisor = u32::try_from(events).unwrap_or(u32::MAX);
    let mut measured = Vec::with_capacity(samples);
    for _ in 0..samples {
        let env = BenchEnv::new();
        let mut engine = Engine::new();
        let begun = Instant::now();
        for (step, event) in script.iter().cycle().take(events) {
            env.advance(*step);
            let decision = engine.on_key(*event, &bindings, &env);
            env.seen(*event, decision.suppress);
            let _ = std::hint::black_box(decision);
        }
        measured.push(begun.elapsed() / divisor);
    }
    measured
}

/// The foreground window, or `None` when there is none.
fn foreground_window() -> Option<HWND> {
    // SAFETY: GetForegroundWindow takes no arguments and reads no memory
    // of ours; with no foreground window it returns a null handle.
    let window = unsafe { GetForegroundWindow() };
    (!window.is_invalid()).then_some(window)
}

/// R17f: one `GetForegroundWindow`, the mean of 1000 calls per sample:
/// what a foreground read costs before it reads anything. The flag says
/// whether an untimed read before the samples and one after them both
/// found a window, that is, whether the row timed the read and not its
/// failure.
fn r17f_foreground_window(count: usize) -> (Vec<Duration>, bool) {
    let reads = || foreground_window().is_some();
    let before = reads();
    let samples = per_call(count, 1000, || {
        std::hint::black_box(foreground_window());
    });
    (samples, before && reads())
}

/// The message R17p posts to its window.
const R17P_MESSAGE: u32 = WM_APP + 0x17;

/// The class of R17p's window, registered for the row only.
const R17P_CLASS: windows::core::PCWSTR = w!("ks-bench-r17p");

/// R17p's window procedure: it passes every message on, so that the
/// post costs what a post to a window of another process costs.
unsafe extern "system" fn r17p_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    // SAFETY: passes the message on with the exact arguments the system
    // gave this window procedure.
    unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
}

/// R17p: one `PostMessageW` to a message-only window of the bench
/// thread, `count` times: what a `SwitchLanguage` or a `PostMessage`
/// action costs on the hook path. The queue is drained after every post,
/// outside the timing, so that the row times the post and not the drain.
fn r17p_post_message(count: usize) -> Vec<Duration> {
    // SAFETY: a null module name asks for the handle of the file that made
    // this process; the call reads no memory of ours.
    let instance = HINSTANCE::from(
        unsafe { GetModuleHandleW(None) }.expect("invariant: the module handle is known"),
    );
    let class = WNDCLASSW {
        lpfnWndProc: Some(r17p_proc),
        hInstance: instance,
        lpszClassName: R17P_CLASS,
        ..Default::default()
    };
    // SAFETY: `class` is a local that outlives the call, which only reads
    // it; its procedure is a 'static extern "system" fn and its name a
    // static wide literal.
    assert_ne!(
        unsafe { RegisterClassW(&class) },
        0,
        "the R17p class is registered"
    );
    // SAFETY: the class was registered above with this module handle; the
    // window name is null and no creation data is passed; HWND_MESSAGE
    // makes a message-only window that no other process enumerates or
    // sends input to.
    let hwnd = unsafe {
        CreateWindowExW(
            WINDOW_EX_STYLE::default(),
            R17P_CLASS,
            None,
            WINDOW_STYLE::default(),
            0,
            0,
            0,
            0,
            Some(HWND_MESSAGE),
            None,
            Some(instance),
            None,
        )
    }
    .expect("invariant: the R17p window is created");
    let mut msg = MSG::default();
    let mut samples = Vec::with_capacity(count);
    for _ in 0..count {
        let begun = Instant::now();
        // SAFETY: `hwnd` is this thread's own window, alive until it is
        // destroyed below; the message carries no pointer.
        unsafe {
            PostMessageW(Some(hwnd), R17P_MESSAGE, WPARAM(0), LPARAM(0))
                .expect("invariant: the R17p window takes a posted message");
        }
        samples.push(begun.elapsed());
        // SAFETY: `msg` is a local that outlives the calls, which write
        // and read it and take the message from this thread's own queue.
        unsafe {
            while PeekMessageW(&mut msg, Some(hwnd), 0, 0, PM_REMOVE).as_bool() {
                DispatchMessageW(&msg);
            }
        }
    }
    // SAFETY: `hwnd` is this thread's window, destroyed once, here; the
    // class has no window left once it is, so it can be unregistered.
    unsafe {
        let _ = DestroyWindow(hwnd);
        let _ = UnregisterClassW(R17P_CLASS, Some(instance));
    }
    samples
}

/// A requester for the watchdog rows that keeps every request unanswered;
/// with the heartbeat moving at every call, none is expected.
struct Unanswered(Mutex<Vec<mpsc::SyncSender<ReinstallOutcome>>>);

impl RequestReinstall for Unanswered {
    fn request(
        &self,
        _request: ReinstallRequest,
    ) -> Result<mpsc::Receiver<ReinstallOutcome>, MainThreadError> {
        let (reply, answer) = mpsc::sync_channel(1);
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(reply);
        Ok(answer)
    }
}

/// Binds F13 to `DoNothing`, as R12 does, so that the unbound A is an
/// ordinary key.
fn bind_f13_to_do_nothing() {
    get_hook().update_bindings(vec![
        Binding::new(KeyCombination::new(VK_F13), BindAction::DoNothing)
            .with_allow_extra_modifiers(true),
    ]);
}

/// Busy-waits for `wait`, so that the bench thread keeps its core.
fn spin_for(wait: Duration) {
    let begun = Instant::now();
    while begun.elapsed() < wait {
        std::hint::spin_loop();
    }
}

/// `events` timed callbacks of the unbound A, down and up in turn, each
/// `pace` after the previous one began, as steady typing comes, with
/// `before` right before each, outside the timing.
fn paced_calls(events: usize, pace: Duration, before: impl Fn()) -> Vec<Duration> {
    let mut samples = Vec::with_capacity(events);
    let mut previous: Option<Instant> = None;
    for msg in [WM_KEYDOWN, WM_KEYUP].iter().cycle().take(events) {
        if let Some(previous) = previous {
            while previous.elapsed() < pace {
                std::hint::spin_loop();
            }
        }
        before();
        let begun = Instant::now();
        std::hint::black_box(call_keyboard_callback(VK_A, *msg));
        samples.push(begun.elapsed());
        previous = Some(begun);
    }
    samples
}

/// R14: steady typing with the hook watchdog ticking. Its thread watches
/// the process-wide hook's heartbeat with synthetic raw input; the first
/// raw key event of the burst (R16's) and 5 ms let it start ticking, then
/// one raw key event comes right before each paced call, outside the
/// timing. The ticking watchdog leaves them queued and reads them at its
/// ticks. The hook counts as installed for the watchdog while the row
/// runs; no hook is installed.
fn r14_steady_typing_with_the_watchdog(events: usize, pace: Duration) -> Vec<Duration> {
    bind_f13_to_do_nothing();
    let health = get_hook().health();
    health.set_hook_installed(true);
    let watchdog = HookWatchdog::start_synthetic(
        health,
        Unanswered(Mutex::new(Vec::new())),
        leaked_counters(),
    )
    .expect("invariant: the bench's watchdog starts");
    watchdog.post_synthetic_raw();
    spin_for(Duration::from_millis(5));
    let samples = paced_calls(events, pace, || watchdog.post_synthetic_raw());
    // A ticking synthetic watchdog sees its WM_QUIT at its next tick.
    assert!(watchdog.stop(), "the bench's watchdog stops within 1 s");
    health.set_hook_installed(false);
    samples
}

/// A thread with a message queue that it never reads: where R14c posts
/// the raw key events that R14 posts to the watchdog. It ends when
/// dropped, and its queue with it.
struct ParkedQueue {
    thread_id: u32,
    release: Option<mpsc::Sender<()>>,
    join: Option<thread::JoinHandle<()>>,
}

impl ParkedQueue {
    fn start() -> Self {
        let (ready_tx, ready) = mpsc::channel();
        let (release, parked) = mpsc::channel::<()>();
        let join = thread::spawn(move || {
            let mut msg = MSG::default();
            // SAFETY: `msg` is a local that outlives the call, which only
            // writes it; the call makes this thread's queue, as
            // PostThreadMessageW asks of the receiving thread, and removes
            // nothing.
            let _ = unsafe { PeekMessageW(&mut msg, None, WM_USER, WM_USER, PM_NOREMOVE) };
            // SAFETY: GetCurrentThreadId reads no memory of ours.
            let _ = ready_tx.send(unsafe { GetCurrentThreadId() });
            // Blocked on the channel, not on its queue, until dropped.
            let _ = parked.recv();
        });
        let thread_id = ready.recv().expect("invariant: the parked thread starts");
        Self {
            thread_id,
            release: Some(release),
            join: Some(join),
        }
    }

    fn post(&self) {
        // SAFETY: PostThreadMessageW takes the thread id and the message by
        // value and reads no memory of ours; the message carries no pointer.
        let _ = unsafe { PostThreadMessageW(self.thread_id, SYNTHETIC_RAW, WPARAM(0), LPARAM(0)) };
    }
}

impl Drop for ParkedQueue {
    fn drop(&mut self) {
        drop(self.release.take());
        if let Some(join) = self.join.take() {
            let _ = join.join();
        }
    }
}

/// R14c: R14's control (ruling V3-I2): the same pacing and the same posted
/// message right before each call, to a thread that never reads its queue,
/// and no watchdog. R14 against R14c is the cost of the ticking watchdog
/// alone.
fn r14c_paced_control(events: usize, pace: Duration) -> Vec<Duration> {
    bind_f13_to_do_nothing();
    let parked = ParkedQueue::start();
    paced_calls(events, pace, || parked.post())
}

/// R16: the key-down callback of the first key of a burst. Each sample
/// starts a watchdog, lets its thread reach its idle wait, posts one raw
/// key event and at once makes the timed call, so that the watchdog's one
/// wake and first pass run next to it, the pessimistic order of cut Q6.
/// The hook counts as installed for the watchdog, as in the daemon, so the
/// first pass counts the event and sets the tick timer. Each key-up is
/// called, not timed; the thread's start and stop are outside the timing.
fn r16_first_key_of_a_burst(count: usize) -> Vec<Duration> {
    bind_f13_to_do_nothing();
    let health = get_hook().health();
    health.set_hook_installed(true);
    let mut samples = Vec::with_capacity(count);
    for _ in 0..count {
        let watchdog = HookWatchdog::start_synthetic(
            health,
            Unanswered(Mutex::new(Vec::new())),
            leaked_counters(),
        )
        .expect("invariant: the bench's watchdog starts");
        spin_for(Duration::from_millis(2));
        watchdog.post_synthetic_raw();
        let begun = Instant::now();
        std::hint::black_box(call_keyboard_callback(VK_A, WM_KEYDOWN));
        samples.push(begun.elapsed());
        call_keyboard_callback(VK_A, WM_KEYUP);
        // It ticks now, so it sees its WM_QUIT at its first tick.
        assert!(watchdog.stop(), "the bench's watchdog stops within 1 s");
    }
    health.set_hook_installed(false);
    samples
}

/// The message R15 posts to its window.
const R15_MESSAGE: u32 = WM_APP + 0x15;

/// The class of R15's window, registered for the row only.
const R15_CLASS: windows::core::PCWSTR = w!("ks-bench-r15");

/// R15's window procedure: at `R15_MESSAGE` the work a raw input window
/// does per key event, a `GetRawInputData` (here on a null handle, which
/// fails at once and writes nothing) and the `DefWindowProcW` that frees
/// the input.
unsafe extern "system" fn r15_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if msg == R15_MESSAGE {
        let mut raw = RAWINPUT::default();
        let mut size = size_of::<RAWINPUT>() as u32;
        // SAFETY: a null HRAWINPUT makes the call fail before it touches
        // the buffer; `raw` and `size` are locals that outlive the call and
        // `size` is the size of `raw`.
        let read = unsafe {
            GetRawInputData(
                HRAWINPUT(std::ptr::null_mut()),
                RID_INPUT,
                Some(&mut raw as *mut RAWINPUT as *mut std::ffi::c_void),
                &mut size,
                size_of::<RAWINPUTHEADER>() as u32,
            )
        };
        std::hint::black_box(read);
    }
    // SAFETY: passes the message on with the exact arguments the system
    // gave this window procedure.
    unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
}

/// R15: `count` rounds of post, peek and dispatch of `R15_MESSAGE` to a
/// message-only window of the bench thread, each timed whole.
fn r15_raw_input_dispatch(count: usize) -> Vec<Duration> {
    // SAFETY: a null module name asks for the handle of the file that made
    // this process; the call reads no memory of ours.
    let instance = HINSTANCE::from(
        unsafe { GetModuleHandleW(None) }.expect("invariant: the module handle is known"),
    );
    let class = WNDCLASSW {
        lpfnWndProc: Some(r15_proc),
        hInstance: instance,
        lpszClassName: R15_CLASS,
        ..Default::default()
    };
    // SAFETY: `class` is a local that outlives the call, which only reads
    // it; its procedure is a 'static extern "system" fn and its name a
    // static wide literal.
    assert_ne!(
        unsafe { RegisterClassW(&class) },
        0,
        "the R15 class is registered"
    );
    // SAFETY: the class was registered above with this module handle; the
    // window name is null and no creation data is passed; HWND_MESSAGE makes
    // a message-only window that no other process enumerates or sends input
    // to.
    let hwnd = unsafe {
        CreateWindowExW(
            WINDOW_EX_STYLE::default(),
            R15_CLASS,
            None,
            WINDOW_STYLE::default(),
            0,
            0,
            0,
            0,
            Some(HWND_MESSAGE),
            None,
            Some(instance),
            None,
        )
    }
    .expect("invariant: the R15 window is created");
    let mut msg = MSG::default();
    let mut samples = Vec::with_capacity(count);
    for _ in 0..count {
        let begun = Instant::now();
        // SAFETY: `hwnd` is this thread's own window, alive until it is
        // destroyed below; the message carries no pointer. `msg` is a local
        // that outlives the calls, which write and read it and take the
        // message from this thread's own queue.
        unsafe {
            PostMessageW(Some(hwnd), R15_MESSAGE, WPARAM(0), LPARAM(0))
                .expect("invariant: the R15 window takes a posted message");
            while PeekMessageW(&mut msg, Some(hwnd), 0, 0, PM_REMOVE).as_bool() {
                DispatchMessageW(&msg);
            }
        }
        samples.push(begun.elapsed());
    }
    // SAFETY: `hwnd` is this thread's window, destroyed once, here; the
    // class has no window left once it is, so it can be unregistered.
    unsafe {
        let _ = DestroyWindow(hwnd);
        let _ = UnregisterClassW(R15_CLASS, Some(instance));
    }
    samples
}

/// R6: how late an F13 Hold(`ms`) fires its macro, `count` times, with
/// `main` the bench thread's main state, whose loop runs until a helper
/// ends it at each record.
fn r6_lateness(main: &MainThread, ms: u64, count: usize) -> Vec<Duration> {
    let (tx, records) = mpsc::channel();
    let executor = Executor::start(FakeRunner::new(tx), QUEUE_CAPACITY, leaked_counters())
        .expect("invariant: the bench's executor starts");
    get_hook().attach_executor(Some(executor.handle()));
    get_hook().update_bindings(vec![
        Binding::new(
            KeyCombination::new(VK_F13),
            BindAction::Sequence(Arc::new(vec![SequenceStep::PressKey(VK_F13)])),
        )
        .with_trigger(Trigger::Hold(ms))
        .with_allow_extra_modifiers(true),
    ]);
    let term = Duration::from_millis(ms);
    let handle = main.handle();
    let (fired_tx, fired) = mpsc::channel();
    let waiter = thread::spawn(move || {
        for _ in 0..count {
            let record = records.recv_timeout(Duration::from_secs(2));
            let _ = handle.request_exit();
            let _ = fired_tx.send(record.map(|record| record.at));
        }
    });
    let mut samples = Vec::with_capacity(count);
    for _ in 0..count {
        let pressed = Instant::now();
        call_keyboard_callback(VK_F13, WM_KEYDOWN);
        main.run(get_hook())
            .expect("invariant: the main loop ends on WM_QUIT");
        let at = fired
            .recv_timeout(Duration::from_secs(5))
            .expect("the waiter answers")
            .expect("the Hold fires within 2 s");
        call_keyboard_callback(VK_F13, WM_KEYUP);
        samples.push(at.duration_since(pressed).saturating_sub(term));
    }
    waiter.join().expect("the waiter does not panic");
    get_hook().attach_executor(None);
    let _ = executor.stop();
    samples
}

/// R27 and R27l: the key-down callback of F13 bound to `action`, a slow
/// action, `count` times, with an executor whose runner only records
/// attached to the process-wide hook. Each key-up is called and the record
/// awaited, both untimed, so every sample times a queued submit.
fn r27_slow_action_key_down(action: BindAction, count: usize) -> Vec<Duration> {
    let (tx, records) = mpsc::channel();
    let executor = Executor::start(FakeRunner::new(tx), QUEUE_CAPACITY, leaked_counters())
        .expect("invariant: the bench's executor starts");
    get_hook().attach_executor(Some(executor.handle()));
    get_hook().update_bindings(vec![
        Binding::new(KeyCombination::new(VK_F13), action).with_allow_extra_modifiers(true),
    ]);
    let mut samples = Vec::with_capacity(count);
    for _ in 0..count {
        let begun = Instant::now();
        std::hint::black_box(call_keyboard_callback(VK_F13, WM_KEYDOWN));
        samples.push(begun.elapsed());
        call_keyboard_callback(VK_F13, WM_KEYUP);
        records
            .recv_timeout(Duration::from_secs(2))
            .expect("invariant: the recording runner takes each queued action within 2 s");
    }
    get_hook().attach_executor(None);
    let _ = executor.stop();
    samples
}

/// How long R28 spins after the executor counted a job: a margin over what
/// its pass still runs then (the `active_runs` store, the kept timer and
/// the entry into its wait). A sample that begins while that pass runs pays for
/// the overlap with it: R27's `Text` awaited by the same spin, with no
/// settle, cost about 0.5 us more at the p50 than R27, which blocks in a
/// receive instead (`<orch>/feat-clipboard-paste/bench-dev-probe.md`,
/// C9-fix-diagnostic).
const R28_SETTLE: Duration = Duration::from_micros(20);

/// R28: the key-down callback of F13 bound to `Paste`, `count` times, with
/// an executor whose runner only records and whose fake desk holds a
/// modifier, attached to the process-wide hook. A first press, untimed,
/// leaves a paste waiting on the executor for the release; every timed one
/// after it is dropped there at once, since at most one `Paste` waits (cut
/// D12), and counted in `paste_dropped`. Each key-up is called untimed, and
/// the bench then spins, untimed, until the executor has taken the job:
/// its drop is counted, or, once the waiting paste gave up at its 3 s cap,
/// a new attempt read the foreground window. Then it spins
/// [`R28_SETTLE`] more. No sample follows an idle wait, and the clipboard
/// is a fake that is never asked.
fn r28_paste_key_down(count: usize) -> Vec<Duration> {
    let (tx, _records) = mpsc::channel();
    let desk = FakeDesk::new();
    desk.hold_modifiers(true);
    let counters = leaked_counters();
    let executor = Executor::start(
        FakeRunner::new(tx).with_desk(desk.clone()),
        QUEUE_CAPACITY,
        counters,
    )
    .expect("invariant: the bench's executor starts");
    get_hook().attach_executor(Some(executor.handle()));
    let spec = PasteSpec::new("Kind regards, Ivan", vec![VK_CONTROL, VK_V], 50)
        .expect("invariant: the bench's spec is valid");
    get_hook().update_bindings(vec![
        Binding::new(
            KeyCombination::new(VK_F13),
            BindAction::Paste(Arc::new(spec)),
        )
        .with_allow_extra_modifiers(true),
    ]);
    let taken = || {
        counters.get(Counter::PasteDropped)
            + u64::try_from(desk.foreground_reads()).unwrap_or(u64::MAX)
    };
    let await_taken = |jobs: u64| {
        let begun = Instant::now();
        while taken() < jobs {
            assert!(
                begun.elapsed() < Duration::from_secs(2),
                "invariant: the executor takes each queued Paste within 2 s"
            );
            thread::yield_now();
        }
        let settled = Instant::now();
        while settled.elapsed() < R28_SETTLE {
            std::hint::spin_loop();
        }
    };
    call_keyboard_callback(VK_F13, WM_KEYDOWN);
    call_keyboard_callback(VK_F13, WM_KEYUP);
    await_taken(1);
    let mut samples = Vec::with_capacity(count);
    for jobs in (2..).take(count) {
        let begun = Instant::now();
        std::hint::black_box(call_keyboard_callback(VK_F13, WM_KEYDOWN));
        samples.push(begun.elapsed());
        call_keyboard_callback(VK_F13, WM_KEYUP);
        await_taken(jobs);
    }
    get_hook().attach_executor(None);
    let _ = executor.stop();
    samples
}

/// A message-only `STATIC` window of the calling thread, as an integer,
/// since an `HWND` is not `Send`.
fn message_only_window() -> isize {
    // SAFETY: the class name is a static wide literal and the window name is
    // null; HWND_MESSAGE makes a message-only window that no other process
    // enumerates or sends input to. No creation data is passed.
    let hwnd = unsafe {
        CreateWindowExW(
            WINDOW_EX_STYLE::default(),
            w!("STATIC"),
            None,
            WINDOW_STYLE::default(),
            0,
            0,
            0,
            0,
            Some(HWND_MESSAGE),
            None,
            None,
            None,
        )
    }
    .expect("invariant: a message-only STATIC window is created");
    hwnd.0 as isize
}

/// Round trips of `count` `SendMessageTimeoutW(WM_NULL)` to `hwnd`.
fn round_trips(hwnd: isize, count: usize) -> Vec<Duration> {
    let hwnd = HWND(hwnd as *mut std::ffi::c_void);
    (0..count)
        .map(|_| {
            let begun = Instant::now();
            // SAFETY: `hwnd` is a window of the helper thread, alive until
            // that thread gets WM_QUIT after this loop; WM_NULL carries no
            // pointer, and no result pointer is passed.
            let answered = unsafe {
                SendMessageTimeoutW(
                    hwnd,
                    WM_NULL,
                    WPARAM(0),
                    LPARAM(0),
                    SMTO_ABORTIFHUNG,
                    1000,
                    None,
                )
            };
            let took = begun.elapsed();
            assert_ne!(answered, LRESULT(0), "the loop answered WM_NULL");
            took
        })
        .collect()
}

/// R7: round trips to a window of a helper thread that runs the daemon's
/// main loop.
fn r7_round_trip(count: usize) -> Vec<Duration> {
    let (ready_tx, ready) = mpsc::channel();
    let helper = thread::spawn(move || {
        let main = MainThread::new().expect("invariant: the helper's main thread is set up");
        let hook = KeyboardHook::new();
        let hwnd = message_only_window();
        let _ = ready_tx.send((hwnd, main.handle()));
        main.run(&hook)
            .expect("invariant: the main loop ends on WM_QUIT");
        // SAFETY: `hwnd` is this thread's own window, destroyed once here.
        let _ = unsafe { DestroyWindow(HWND(hwnd as *mut std::ffi::c_void)) };
    });
    let (hwnd, main) = ready
        .recv_timeout(Duration::from_secs(5))
        .expect("the helper made its window");
    let samples = round_trips(hwnd, count);
    main.request_exit().expect("the helper has a message queue");
    helper.join().expect("the helper does not panic");
    samples
}

/// R13: R7 with the daemon's control window, and with it the thread's
/// default IME window, on the loop thread (roadmap item 2.3). The window's
/// class exists once per process, so the row takes the class lock.
fn r13_round_trip_with_the_control_window(count: usize) -> Vec<Duration> {
    let _class = CONTROL_CLASS.lock().unwrap_or_else(PoisonError::into_inner);
    let (ready_tx, ready) = mpsc::channel();
    let helper = thread::spawn(move || {
        let main = MainThread::new().expect("invariant: the helper's main thread is set up");
        let control =
            ControlWindow::create().expect("invariant: the helper's control window is created");
        let hook = KeyboardHook::new();
        let hwnd = message_only_window();
        let _ = ready_tx.send((hwnd, main.handle()));
        main.run(&hook)
            .expect("invariant: the main loop ends on WM_QUIT");
        // SAFETY: `hwnd` is this thread's own window, destroyed once here.
        let _ = unsafe { DestroyWindow(HWND(hwnd as *mut std::ffi::c_void)) };
        drop(control);
    });
    let (hwnd, main) = ready
        .recv_timeout(Duration::from_secs(5))
        .expect("the helper made its windows");
    let samples = round_trips(hwnd, count);
    main.request_exit().expect("the helper has a message queue");
    helper.join().expect("the helper does not panic");
    samples
}

/// The message R8 sends to its probe window.
const PROBE: u32 = WM_APP + 7;

/// The clock R8 measures on: nanoseconds since this instant fit an atomic.
static BASE: LazyLock<Instant> = LazyLock::new(Instant::now);

/// When the probe window's procedure last received `PROBE`, in nanoseconds
/// since [`BASE`]. Stored with Release by the loop thread inside the sent
/// message; loaded with Acquire by the sender after `SendMessageTimeoutW`
/// returned, which happens after the store.
static PROBED_AT: AtomicU64 = AtomicU64::new(0);

fn nanos_since_base() -> u64 {
    u64::try_from(BASE.elapsed().as_nanos()).unwrap_or(u64::MAX)
}

/// The probe window's procedure: stamps `PROBE` on entry. It replaces the
/// `STATIC` class's procedure while the bench sends probes; every other
/// message goes to `DefWindowProcW`, and the original procedure is put back
/// before the window is destroyed.
unsafe extern "system" fn probe_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if msg == PROBE {
        PROBED_AT.store(nanos_since_base(), Ordering::Release);
        return LRESULT(1);
    }
    // SAFETY: passes the message on with the exact arguments the system
    // gave this window procedure.
    unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
}

/// A message-only `STATIC` window of the calling thread whose procedure is
/// [`probe_proc`], as an integer, with the procedure it replaced.
fn probe_window() -> (isize, isize) {
    let hwnd = HWND(message_only_window() as *mut std::ffi::c_void);
    // SAFETY: `hwnd` is the calling thread's own window; the new procedure
    // is a 'static extern "system" fn with the WNDPROC signature, and the
    // one it replaces is put back before the window is destroyed.
    let original =
        unsafe { SetWindowLongPtrW(hwnd, GWLP_WNDPROC, probe_proc as *const () as isize) };
    assert_ne!(original, 0, "the STATIC procedure is replaced");
    (hwnd.0 as isize, original)
}

/// R8 for one priority of the loop thread: `count` sends, 1 ms apart, of
/// `PROBE` to a probe window of a helper thread that runs the main loop at
/// `priority`. Returns the one-way deliveries and the round trips.
fn r8_delivery(priority: THREAD_PRIORITY, count: usize) -> (Vec<Duration>, Vec<Duration>) {
    let (ready_tx, ready) = mpsc::channel();
    let helper = thread::spawn(move || {
        // SAFETY: the pseudo handle of the calling thread needs no closing;
        // the call changes only this thread's priority.
        unsafe { SetThreadPriority(GetCurrentThread(), priority) }
            .expect("invariant: a thread may set its own priority");
        let main = MainThread::new().expect("invariant: the helper's main thread is set up");
        let hook = KeyboardHook::new();
        let (hwnd, original) = probe_window();
        let _ = ready_tx.send((hwnd, main.handle()));
        main.run(&hook)
            .expect("invariant: the main loop ends on WM_QUIT");
        let hwnd = HWND(hwnd as *mut std::ffi::c_void);
        // SAFETY: `hwnd` is this thread's own window; `original` is the
        // procedure SetWindowLongPtrW returned for it, put back before the
        // window is destroyed, once, here.
        unsafe {
            SetWindowLongPtrW(hwnd, GWLP_WNDPROC, original);
            let _ = DestroyWindow(hwnd);
        }
    });
    let (hwnd, main) = ready
        .recv_timeout(Duration::from_secs(5))
        .expect("the helper made its window");
    let hwnd = HWND(hwnd as *mut std::ffi::c_void);
    let mut one_way = Vec::with_capacity(count);
    let mut round_trip = Vec::with_capacity(count);
    for _ in 0..count {
        thread::sleep(Duration::from_millis(1));
        let sent = nanos_since_base();
        let begun = Instant::now();
        // SAFETY: `hwnd` is a window of the helper thread, alive until that
        // thread gets WM_QUIT after this loop; PROBE carries no pointer, and
        // no result pointer is passed.
        let answered = unsafe {
            SendMessageTimeoutW(
                hwnd,
                PROBE,
                WPARAM(0),
                LPARAM(0),
                SMTO_ABORTIFHUNG,
                1000,
                None,
            )
        };
        round_trip.push(begun.elapsed());
        assert_ne!(answered, LRESULT(0), "the loop answered the probe");
        let received = PROBED_AT.load(Ordering::Acquire);
        one_way.push(Duration::from_nanos(received.saturating_sub(sent)));
    }
    main.request_exit().expect("the helper has a message queue");
    helper.join().expect("the helper does not panic");
    (one_way, round_trip)
}

/// R8: the rows of [`r8_delivery`] at normal and at highest priority, with
/// a busy thread at normal priority on every core meanwhile.
fn r8_under_load(count: usize) -> Vec<Row> {
    let stop = Arc::new(AtomicBool::new(false));
    let cores = thread::available_parallelism().map_or(4, std::num::NonZero::get);
    let busy: Vec<_> = (0..cores)
        .map(|_| {
            let stop = Arc::clone(&stop);
            thread::spawn(move || {
                while !stop.load(Ordering::Acquire) {
                    std::hint::spin_loop();
                }
            })
        })
        .collect();
    let (normal_one_way, normal_trip) = r8_delivery(THREAD_PRIORITY_NORMAL, count);
    let (highest_one_way, highest_trip) = r8_delivery(THREAD_PRIORITY_HIGHEST, count);
    stop.store(true, Ordering::Release);
    for thread in busy {
        thread.join().expect("a busy thread does not panic");
    }
    vec![
        Row {
            id: "R8/normal",
            what: "one-way delivery under load, loop at NORMAL",
            samples: normal_one_way,
            key_down: None,
        },
        Row {
            id: "R8/highest",
            what: "one-way delivery under load, loop at HIGHEST",
            samples: highest_one_way,
            key_down: None,
        },
        Row {
            id: "R8/normal-rt",
            what: "round trip under load, loop at NORMAL",
            samples: normal_trip,
            key_down: None,
        },
        Row {
            id: "R8/highest-rt",
            what: "round trip under load, loop at HIGHEST",
            samples: highest_trip,
            key_down: None,
        },
    ]
}

/// Taken by the bench, which drives the process-wide hook, so that it never
/// runs beside a test that does too (it is meant to run alone).
static BENCH: Mutex<()> = Mutex::new(());

#[test]
#[ignore = "bench: KS_BENCH_OUT=<file> cargo test --release --locked --lib bench::latency_bench -- --ignored --exact --test-threads=1"]
fn latency_bench() {
    let _alone = BENCH.lock().unwrap_or_else(PoisonError::into_inner);
    let out = std::env::var_os("KS_BENCH_OUT")
        .expect("set KS_BENCH_OUT to the file the bench appends its table to");
    let label = std::env::var("KS_BENCH_LABEL").unwrap_or_else(|_| "unlabelled".to_owned());

    // The bench thread is the main thread for the adapter rows, as the
    // daemon's main thread is for its callbacks.
    let main = MainThread::new().expect("invariant: the bench's main thread is set up");
    let mut rows = vec![
        Row {
            id: "R1",
            what: "Engine::on_key, typing script",
            samples: r1_typing(5, 10_000),
            key_down: None,
        },
        Row {
            id: "R2",
            what: "Engine::on_key, Tap/Hold and Hold presses",
            samples: r2_gestures(10_000),
            key_down: None,
        },
        Row {
            id: "R3",
            what: "Engine::on_timer, armed Holds",
            samples: r3_timers(10_000),
            key_down: None,
        },
        Row {
            id: "R4",
            what: "keyboard_hook_callback, F13 DoNothing + A unbound",
            samples: r4_adapter(10_000),
            key_down: None,
        },
        Row {
            id: "R5",
            what: "keyboard_hook_callback, F13 Hold(50) key-down",
            samples: r5_hold_press(200),
            key_down: None,
        },
    ];
    for (ms, id, what) in [
        (5, "R6/5", "Hold(5) lateness"),
        (20, "R6/20", "Hold(20) lateness"),
        (50, "R6/50", "Hold(50) lateness"),
        (200, "R6/200", "Hold(200) lateness"),
    ] {
        rows.push(Row {
            id,
            what,
            samples: r6_lateness(&main, ms, 10),
            key_down: None,
        });
    }
    rows.push(Row {
        id: "R7",
        what: "SendMessageTimeoutW(WM_NULL) round trip to the loop",
        samples: r7_round_trip(1_000),
        key_down: None,
    });
    if std::env::var_os("KS_BENCH_LOAD").is_some_and(|load| load == "1") {
        rows.extend(r8_under_load(300));
    }
    // R9 and R10 read the foreground window from the main thread's cache,
    // as the daemon does once its hooks are installed; outside the timing.
    main.refresh_foreground();
    rows.extend([
        Row {
            id: "R9",
            what: "keyboard_hook_callback, F13 key-down, when: AppEquals (no match)",
            samples: r9_conditional_key_down(Condition::AppEquals("no-such.exe".to_owned()), 2_000),
            key_down: None,
        },
        Row {
            id: "R10",
            what: "keyboard_hook_callback, F13 key-down, when: TitleContains (no match)",
            samples: r9_conditional_key_down(
                Condition::TitleContains("no-such-title".to_owned()),
                2_000,
            ),
            key_down: None,
        },
        Row {
            id: "R11",
            what: "keyboard_hook_callback, key-up of a swallowed F13",
            samples: r11_swallowed_key_up(2_000),
            key_down: None,
        },
        Row {
            id: "R12",
            what: "keyboard_hook_callback, unbound A down and up",
            samples: r12_ordinary_key(2_000),
            key_down: None,
        },
        Row {
            id: "R12m",
            what: "keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl down",
            samples: r12m_key_down_with_injected_modifiers(&[VK_LCONTROL], 2_000),
            key_down: None,
        },
        Row {
            id: "R12m2",
            what: "keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl and LShift down",
            samples: r12m_key_down_with_injected_modifiers(&[VK_LCONTROL, VK_LSHIFT], 2_000),
            key_down: None,
        },
        Row {
            id: "R13",
            what: "SendMessageTimeoutW(WM_NULL) round trip to the loop with the control window",
            samples: r13_round_trip_with_the_control_window(1_000),
            key_down: None,
        },
        Row {
            id: "R14",
            what: "keyboard_hook_callback, unbound A down and up every 1 ms, hook watchdog ticking",
            samples: r14_steady_typing_with_the_watchdog(2_000, Duration::from_millis(1)),
            key_down: None,
        },
        Row {
            id: "R14c",
            what: "R14 with no watchdog: same pacing, same post to a queue nobody reads",
            samples: r14c_paced_control(2_000, Duration::from_millis(1)),
            key_down: None,
        },
        Row {
            id: "R15",
            what: "post + peek + dispatch of one message whose procedure reads raw input (rejected design)",
            samples: r15_raw_input_dispatch(2_000),
            key_down: None,
        },
        Row {
            id: "R16",
            what: "keyboard_hook_callback, A key-down that wakes the idle hook watchdog",
            samples: r16_first_key_of_a_burst(1_000),
            key_down: None,
        },
        Row {
            id: "R17t",
            what: "GetTickCount, per call (mean of 1000 per sample)",
            samples: r17t_tick_count(2_000),
            key_down: None,
        },
        Row {
            id: "R17a",
            what: "GetAsyncKeyState(VK_F13), per call (mean of 1000 per sample)",
            samples: r17a_async_key_state(2_000),
            key_down: None,
        },
        Row {
            id: "R18",
            what: "the main thread's read of the modifiers between key events (MainState::resync_if_due)",
            samples: r18_main_thread_read(2_000),
            key_down: None,
        },
        r19_row(budget_bindings(), 2_000),
        Row {
            id: "R19b",
            what: "keyboard_hook_callback, F5 key-down whose binding wins, 50 bindings",
            samples: r19b_conditional_key_down(2_000),
            key_down: None,
        },
        Row {
            id: "R19c",
            what: "keyboard_hook_callback, F9 key-down of a pending chord, 50 bindings",
            samples: r19c_chord_key_down(2_000),
            key_down: None,
        },
        r19w_row(&main, 2_000),
        Row {
            id: "R19e",
            what: "Engine::on_key, typing script, 50 bindings (mean of 1000 events per sample)",
            samples: r19e_engine(2_000, 1_000),
            key_down: None,
        },
        Row {
            id: "R20",
            what: "Engine::on_key, sequence start and completion (mean of 1000 events per sample)",
            samples: r20_sequence(2_000, 1_000),
            key_down: None,
        },
    ]);
    // SAFETY: GetForegroundWindow takes no arguments and reads no memory of
    // ours; with no foreground window it returns a null handle, which the
    // rows' checks report.
    let foreground = unsafe { GetForegroundWindow() };
    let (r17c, r17c_read) = r17c_class_atom(foreground, 2_000);
    let (r17g, r17g_read) = r17g_focus_window(foreground, 2_000);
    let (r17f, r17f_read) = r17f_foreground_window(2_000);
    let r17p = r17p_post_message(2_000);
    rows.extend([
        Row {
            id: "R17c",
            what: if r17c_read {
                "GetClassWord(GCW_ATOM) of the foreground window, per call (mean of 1000 per sample)"
            } else {
                "NOT MEASURED, the class read failed (no foreground window, or it went away): GetClassWord(GCW_ATOM), per call"
            },
            samples: r17c,
            key_down: None,
        },
        Row {
            id: "R17g",
            what: if r17g_read {
                "focus_window_of(the foreground window): GetWindowThreadProcessId + GetGUIThreadInfo, per call (mean of 1000 per sample)"
            } else {
                "NOT MEASURED, the focus read failed (no foreground window, or it went away): focus_window_of, per call"
            },
            samples: r17g,
            key_down: None,
        },
        Row {
            id: "R17f",
            what: if r17f_read {
                "GetForegroundWindow, per call (mean of 1000 per sample)"
            } else {
                "NOT MEASURED, there was no foreground window: GetForegroundWindow, per call"
            },
            samples: r17f,
            key_down: None,
        },
        Row {
            id: "R17p",
            what: "PostMessageW to the bench's own message-only window, drained outside the timing",
            samples: r17p,
            key_down: None,
        },
        Row {
            id: "R27",
            what: "keyboard_hook_callback, F13 key-down bound to Text, queued for a recording executor",
            samples: r27_slow_action_key_down(BindAction::Text(Arc::from("Kind regards, Ivan")), 2_000),
            key_down: None,
        },
        Row {
            id: "R27l",
            what: "R27 with Launch(exe: \"no-such.exe\"), its twin",
            samples: r27_slow_action_key_down(
                BindAction::Launch {
                    exe: "no-such.exe".to_owned(),
                    args: Vec::new(),
                },
                2_000,
            ),
            key_down: None,
        },
        Row {
            id: "R28",
            what: "keyboard_hook_callback, F13 key-down bound to Paste, queued for a recording executor that drops it behind a waiting Paste (fake clipboard and desk)",
            samples: r28_paste_key_down(2_000),
            key_down: None,
        },
        Row {
            id: "R21",
            what: "the build of the masked PressKey(VK_LEFT) batch through input::build_records, no SendInput",
            samples: r21_build_records(2_000),
            key_down: None,
        },
        Row {
            id: "R21v",
            what: "MapVirtualKeyW(VK_LEFT, MAPVK_VK_TO_VSC_EX), per call (mean of 1000 per sample)",
            samples: r21v_map_virtual_key(2_000),
            key_down: None,
        },
        Row {
            id: "R22",
            what: "carry_out of Decision { mask: true, fire: [PressKey(VK_LEFT)] }, drained outside the timing",
            samples: r22_carry_out(2_000),
            key_down: None,
        },
    ]);
    get_hook().update_bindings(Vec::new());

    let mut table = format!(
        "\n### {label}\n\n| Row | What | n | mean us | p50 us | p99 us | max us |\n|---|---|---|---|---|---|---|\n"
    );
    for row in &rows {
        let _ = writeln!(
            table,
            "| {} | {} {}",
            row.id,
            row.what,
            summary(&row.samples)
        );
        // A row that times both halves of a key press reports its
        // key-down samples on a line of their own.
        if let Some(key_down) = &row.key_down {
            let _ = writeln!(
                table,
                "| {} (key-down samples) | {} {}",
                row.id,
                row.what,
                summary(key_down)
            );
        }
    }
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&out)
        .expect("open KS_BENCH_OUT");
    file.write_all(table.as_bytes())
        .expect("write the table to KS_BENCH_OUT");
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::binding::BindingKind;
    use crate::data::key_spec::KeySpec;

    /// The documented shape of the fifty-binding config, stated once: the
    /// parts the composition test counts. The parts overlap (the
    /// auto-blockers, the conditional and the deferred bindings are combos
    /// too), so the total is the kinds alone.
    struct BudgetShape {
        combos: usize,
        chords: usize,
        sequences: usize,
        auto_blockers: usize,
        conditional: usize,
        deferred: usize,
    }

    /// 42 combos, 4 chords and 4 sequences: 50 bindings, of which 4 are
    /// auto-blockers, 8 carry a `when:` and 8 are deferred.
    const BUDGET_SHAPE: BudgetShape = BudgetShape {
        combos: 42,
        chords: 4,
        sequences: 4,
        auto_blockers: 4,
        conditional: 8,
        deferred: 8,
    };

    impl BudgetShape {
        /// The bindings the shape describes: the kinds add up to the total.
        fn total(&self) -> usize {
            self.combos + self.chords + self.sequences
        }
    }

    /// The bindings of `kind`.
    fn of_kind(bindings: &[Binding], kind: fn(&BindingKind) -> bool) -> usize {
        bindings.iter().filter(|b| kind(&b.kind)).count()
    }

    fn is_combo(kind: &BindingKind) -> bool {
        matches!(kind, BindingKind::Combo(_))
    }

    fn is_chord(kind: &BindingKind) -> bool {
        matches!(kind, BindingKind::Chord { .. })
    }

    fn is_sequence(kind: &BindingKind) -> bool {
        matches!(kind, BindingKind::Sequence { .. })
    }

    /// The key groups a binding triggers on: the keys of a combo, the keys
    /// of a chord, the keys of each step of a sequence.
    fn trigger_key_groups(binding: &Binding) -> Vec<&[KeySpec]> {
        match &binding.kind {
            BindingKind::Combo(combo) => vec![&combo.keys],
            BindingKind::Chord { keys, .. } => vec![keys],
            BindingKind::Sequence { steps, .. } => {
                steps.iter().map(|step| step.keys.as_slice()).collect()
            }
        }
    }

    /// Whether a condition asks about the window's title anywhere.
    fn mentions_title(condition: &Condition) -> bool {
        match condition {
            Condition::Always | Condition::AppEquals(_) => false,
            Condition::TitleContains(_) | Condition::TitleEquals(_) => true,
            Condition::Not(inner) => mentions_title(inner),
            Condition::And(parts) | Condition::Or(parts) => parts.iter().any(mentions_title),
        }
    }

    #[test]
    fn the_budget_config_has_fifty_bindings_of_the_documented_kinds() {
        let bindings = budget_bindings();

        assert_eq!(
            bindings.len(),
            BUDGET_SHAPE.total(),
            "the kinds add up to the total"
        );
        assert_eq!(of_kind(&bindings, is_combo), BUDGET_SHAPE.combos, "combos");
        assert_eq!(of_kind(&bindings, is_chord), BUDGET_SHAPE.chords, "chords");
        assert_eq!(
            of_kind(&bindings, is_sequence),
            BUDGET_SHAPE.sequences,
            "sequences"
        );
        assert_eq!(
            bindings.iter().filter(|b| b.is_auto_blocker()).count(),
            BUDGET_SHAPE.auto_blockers,
            "auto-blockers"
        );
        assert_eq!(
            bindings.iter().filter(|b| !b.condition.is_always()).count(),
            BUDGET_SHAPE.conditional,
            "conditional bindings"
        );
        assert_eq!(
            bindings
                .iter()
                .filter(|b| !b.trigger.is_immediate())
                .count(),
            BUDGET_SHAPE.deferred,
            "deferred bindings"
        );

        // R19 presses the bare A, which nothing binds.
        let bare_a = [KeySpec::Key(VK_A)];
        for binding in &bindings {
            for group in trigger_key_groups(binding) {
                assert!(group != bare_a.as_slice(), "the bare A is bound: {binding}");
            }
        }
    }

    #[test]
    fn the_title_budget_config_differs_only_in_four_title_conditions() {
        let base = budget_bindings();
        let title = budget_title_bindings();

        assert_eq!(base.len(), BUDGET_SHAPE.total());
        assert_eq!(title.len(), BUDGET_SHAPE.total());
        assert_eq!(of_kind(&title, is_combo), BUDGET_SHAPE.combos, "combos");
        assert_eq!(of_kind(&title, is_chord), BUDGET_SHAPE.chords, "chords");
        assert_eq!(
            of_kind(&title, is_sequence),
            BUDGET_SHAPE.sequences,
            "sequences"
        );

        let differing: Vec<_> = base
            .iter()
            .zip(&title)
            .filter(|(base, title)| base.condition != title.condition)
            .collect();
        assert_eq!(differing.len(), 4, "four bindings differ");
        for (base, title) in differing {
            assert!(
                base.condition.is_always(),
                "the base binding has no condition: {base}"
            );
            assert!(
                mentions_title(&title.condition),
                "the added condition asks about the title: {title}"
            );
            assert!(
                matches!(
                    title.kind,
                    BindingKind::Chord { .. } | BindingKind::Sequence { .. }
                ),
                "a chord or a sequence gained the condition: {title}"
            );
        }
    }

    #[test]
    fn r19w_is_not_measured_when_the_foreground_window_has_no_title() {
        // Ruling I3: a row that did not exercise the title path is
        // reported as NOT MEASURED and stays out of the gate and out of
        // p3-3.2's comparison. The main thread's foreground cache holds no
        // window here, so the title cannot be read and the row measures
        // the cheap path.
        let _global = crate::hook::keyboard_hook_callback::GLOBAL_HOOK
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let main = MainThread::new().expect("the main thread is set up");
        assert!(
            main.foreground_title().is_none(),
            "the foreground cache holds no window, so the title cannot be read"
        );
        let row = r19w_row(&main, 8);
        assert!(
            row.what.starts_with("NOT MEASURED"),
            "a row without a title is reported as NOT MEASURED: {}",
            row.what
        );
        get_hook().update_bindings(Vec::new());
    }
}
