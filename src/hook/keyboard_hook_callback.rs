//! The hook adapter: where Win32 keyboard events meet the decision core in
//! [`crate::engine`]. It translates and carries out; it decides nothing.
//!
//! For every `WH_KEYBOARD_LL` event, `keyboard_hook_callback`:
//!
//! 1. passes `code < 0` on untouched, as the hook contract requires;
//! 2. bumps the keyboard hook's heartbeat (`hook::health`, one atomic RMW),
//!    which the hook watchdog compares with the raw keyboard input that
//!    Windows reports (roadmap item 2.4, KS-08);
//! 3. passes every event untouched, without reading it, while remapping is
//!    off (`swch off`, `KeyboardHook::is_enabled`); the hooks stay
//!    installed;
//! 4. passes the daemon's own injected events (the sentinel in
//!    `dwExtraInfo`, see `crate::core::constants`) undecided, so a
//!    synthesized key never feeds back into the engine; a modifier among
//!    them only updates the engine's flag for it, since Windows applies it
//!    (`Engine::track_injected`, roadmap item 2.5), and nothing fires;
//! 5. translates `WM_KEYDOWN`/`WM_SYSKEYDOWN` and `WM_KEYUP`/`WM_SYSKEYUP`
//!    into an [`engine::KeyEvent`](crate::engine::KeyEvent); any other
//!    message passes;
//! 6. asks [`Engine::on_key`](crate::engine::Engine::on_key) on the main
//!    thread's state (`hook::main_thread::with_main`), with one snapshot of
//!    the binding list and a `HookEnv` that answers the engine's questions
//!    (the foreground window's executable name from the main thread's
//!    foreground cache, with no call; its title and the OS key state with
//!    live Win32 calls), and hands the timers the decision asks for to the
//!    main thread's gesture timers, under the same borrow. The engine reads
//!    no modifier state here: the main thread reads it between key events
//!    (roadmap item 2.5);
//! 7. carries out the [`Decision`] after the borrow and the snapshot are
//!    released, on this thread: first the menu mask key if
//!    `Decision::mask` asks for it (`constants::MENU_MASK_VK` down and up,
//!    tagged with the sentinel, in the same `SendInput` as the first key
//!    an action sends; roadmap item 1.2, KS-12), then its actions in order. A fast action
//!    ([`FastAction`](crate::core::windows_actions::FastAction): `PressKey`, `Media`, `ToggleCapsLock`,
//!    `SwitchLanguage*`, `PostMessage`) runs here, before the hook returns,
//!    so that its output stays in order with the keys typed after it;
//!    `Launch`, `OpenUrl`, `Text`, `Paste` and `Sequence` are queued for the
//!    action executor (`crate::core::executor`, roadmap item 2.1, KS-08)
//!    without waiting;
//! 8. notes a late event for the main thread (roadmap item 2.5): one that
//!    reaches its exit 17 ms or more after its time stamp, or that ran that
//!    long, may have let Windows time out the calls of the key events
//!    behind it, so the main thread reads the modifiers again; it counts
//!    `hook_late`, and never logs here;
//! 9. counts a callback of 100 us or more, the budget of the hot path
//!    (roadmap item 3.5), in `callback_over_budget` or
//!    `callback_over_budget_with_action`: one comparison per callback and
//!    one atomic RMW only for a callback that passed the budget;
//! 10. returns `LRESULT(1)` if the decision suppresses the event, and
//!     `CallNextHookEx` otherwise.
//!
//! In debug builds only, `KS_DEBUG_HOOK_HOLD` set to a key name at startup
//! makes the callback hold 1.5 s at each key-down of that key, after the
//! timing starts, for the hook watchdog's manual check (`hook::debug_hold`,
//! roadmap item 2.4); a release build has no code for it.
//!
//! `desktop_switched` notes a switch of the input desktop for the main
//! loop, which resets the transient state when keyboard input left this
//! desktop (roadmap item 2.3). It does nothing while remapping is off.
//!
//! `foreground_changed` hands foreground switches to the main thread's
//! foreground cache, which reads the new window's executable name there
//! and not on the key path (`platform::foreground`, roadmap item 2.3), and
//! to [`Engine::on_foreground_changed`](crate::engine::Engine::on_foreground_changed),
//! which makes the main thread's next drain read the modifiers, and posts
//! the wake that brings that drain (roadmap item 2.5). It does nothing
//! while remapping is off.
//!
//! # Threads
//!
//! The three callbacks run on the main thread, which installed the hooks,
//! pumps their messages and owns the engine and every gesture timer
//! (`hook::main_thread`, roadmap item 2.2). A gesture that must fire while
//! no event arrives, a `Hold` or a `Tap` that waits for its DoubleTap
//! window, asks for a timer, and so does a pending chord or sequence for its
//! expiry; the main loop takes the timer once it is due by `Instant::now()`
//! and carries out its decision with `carry_out` on the main thread too,
//! with the same split: a fast action runs there, and `Launch`, `OpenUrl`,
//! `Text` and `Sequence` go to the action executor. No thread is started on
//! the gesture path (KS-33).
//!
//! `swch on` and `swch off` are requests that the main loop serves between
//! callbacks (`MainState::set_enabled`): the switch flips and the engine is
//! reset with no event decided in between. So are a config reload and the
//! input signals that `desktop_switched` and the control window note
//! (roadmap item 2.3), and a reinstall of the keyboard hook that the hook
//! watchdog asks for (`hook::watchdog`, roadmap item 2.4): the watchdog runs
//! on a thread of its own, reads only the heartbeat this callback bumps, and
//! the main thread replaces the hook between two callbacks. Only the main
//! thread installs or removes a hook.
//!
//! The engine reads the clock once per event, here, and the loop takes a
//! timer only once its due time has passed. The engine decides by
//! `Instant`, so a key-up and the Hold timer of its press are decided in
//! clock order, whichever of the two the loop sees first: with equal Tap and
//! Hold terms exactly one of the two fires.
//!
//! # Re-entry
//!
//! The low-level hook is re-entered on the main thread while that thread
//! waits in a message-retrieving call, and while it is inside `SendInput`:
//! the system calls the hook again for the events the call injects
//! (AutoHotkey's hook relies on this). The menu mask key and every key an
//! action sends are injected by `carry_out`, after the main state's borrow
//! and the snapshot are released, and they carry the sentinel, so
//! `decide_event` passes them before it asks for the main state: no event
//! of ours reaches the engine. Microsoft does not document whether another
//! callback, such as `foreground_changed`, can run on this thread while
//! `SendInput` waits; one that does finds the state free and does what any
//! foreground change does.
//!
//! Another program's hook later in the chain can inject input from inside
//! its own call, while this thread waits in `CallNextHookEx`, as a remapper
//! such as PowerToys Keyboard Manager does, and this hook is then called for
//! that input before Windows applies the outer event. The key-down check of
//! such a nested event finds the outer modifier as Windows has it then:
//! up, since Windows applies an event only after its hook calls return. A
//! remapper that swallows the outer key-down never lets Windows apply it,
//! so dropping it is right; if every later hook passes it instead, the
//! nested key misses a binding that names that modifier, as before roadmap
//! item 2.5 (known issue 88; no program is known to do that).
//!
//! Nothing under the borrow waits for messages or injects input, and
//! `with_main` refuses a nested call on the same thread, so an event that
//! did arrive under the borrow would pass instead of panicking or hanging.
//! That keeps the suppression invariant for a refused key-down (its key-up
//! then passes too), but not for a refused key-up whose key-down was
//! suppressed: the key-up would pass and the engine would keep the key held
//! and blocked, so the key's next press would count as an auto-repeat and
//! its release would be swallowed. No such re-entry exists today. A change
//! that injects input or pumps messages under the borrow must deal with it
//! first. The title read of a `when:` (`GetWindowTextW`) is the one Win32
//! lookup under the borrow that could send a message: it never asks a
//! window of this process, whose title read would send `WM_GETTEXT`
//! (`platform::foreground`).

use std::cell::OnceCell;
use std::sync::LazyLock;
use std::time::{Duration, Instant};

use windows::Win32::{
    Foundation::*,
    UI::{Accessibility::HWINEVENTHOOK, Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
};
use windows::core::HRESULT;

use crate::core::constants;
use crate::core::executor::TargetWindow;
use crate::engine::{Decision, Env, InputSignal, KeyEvent, ModifierSet};
use crate::hook::keyboard_hook::KeyboardHook;
use crate::hook::main_thread::{
    HOOK_LATE, HOOK_LATE_MS, MainState, note_input_signal, note_late, note_unknown_desktop_switch,
    tick_count, wake_this_thread, with_main,
};
use crate::logging::counters::{self, Counter};
use crate::platform::desktop;
use crate::platform::foreground::ForegroundCache;
use crate::platform::input;

/// Process-wide hook singleton, lazily initialised on first access. `LazyLock`
/// rather than a plain `static` because `KeyboardHook::new()` allocates the
/// `ArcSwap` heap slot for the bindings list and can no longer be `const`.
static KEYBOARD_HOOK: LazyLock<KeyboardHook> = LazyLock::new(KeyboardHook::new);

/// Shared reference to the process-wide hook singleton. Returning `&'static`
/// (not `&'static mut`) keeps re-entrant callback invocations sound: multiple
/// shared references may coexist without violating Rust's aliasing rules. All
/// mutable state in `KeyboardHook` lives behind atomics or an `ArcSwap`; the
/// engine belongs to the main thread (`hook::main_thread`).
pub fn get_hook() -> &'static KeyboardHook {
    &KEYBOARD_HOOK
}

/// Taken by every test that drives the process-wide hook through
/// `get_hook()`, in this file and in `hook::control_window`. One of them
/// turns remapping off, which would break the swallow asserts of another
/// running at the same time.
#[cfg(test)]
pub(crate) static GLOBAL_HOOK: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// The engine's [`Env`], backed by the OS key state and the main thread's
/// foreground cache. One is created on the stack per event, and one per
/// reset. The executable name comes from the cache, with no Win32 call; the
/// title is read at most once, on the first question about it, so a binding
/// without a title condition never reads it (roadmap item 2.3).
pub(super) struct HookEnv<'a> {
    foreground: &'a ForegroundCache,
    title: OnceCell<Option<String>>,
}

impl<'a> HookEnv<'a> {
    pub(super) fn new(foreground: &'a ForegroundCache) -> Self {
        Self {
            foreground,
            title: OnceCell::new(),
        }
    }
}

impl Env for HookEnv<'_> {
    fn now(&self) -> Instant {
        Instant::now()
    }

    fn os_key_down(&self, vk: VIRTUAL_KEY) -> bool {
        // SAFETY: GetAsyncKeyState takes the key code by value, writes no
        // memory of ours and may be called from any thread; a code outside
        // the virtual-key range only reads as up.
        let state = unsafe { GetAsyncKeyState(i32::from(vk.0)) };
        (state as u16) & 0x8000 != 0
    }

    fn foreground_app(&self) -> Option<&str> {
        self.foreground.app()
    }

    fn foreground_title(&self) -> Option<&str> {
        self.title
            .get_or_init(|| self.foreground.read_title())
            .as_deref()
    }
}

/// Translates a hook message into an engine event, or `None` for anything
/// but the four key messages.
fn key_event(wparam: WPARAM, vk_code: u32) -> Option<KeyEvent> {
    // `vkCode` is documented as 1..=254, so the narrowing keeps the code.
    let vk = VIRTUAL_KEY(vk_code as u16);
    match u32::try_from(wparam.0).ok()? {
        WM_KEYDOWN | WM_SYSKEYDOWN => Some(KeyEvent::down(vk)),
        WM_KEYUP | WM_SYSKEYUP => Some(KeyEvent::up(vk)),
        _ => None,
    }
}

/// Asks the engine about one hook event, on this thread's main state, and
/// starts the timers the decision asks for. `None` means "pass it, the
/// engine has not decided it": an event the daemon injected itself
/// (checked first; a modifier among them only updates the engine's flag,
/// see [`track_injected`]), a message other than the four key messages, an
/// event while remapping is off, or an event refused because the main
/// state is borrowed or this thread has none (see Re-entry in the module
/// docs).
pub(super) fn decide_event(
    hook: &KeyboardHook,
    wparam: WPARAM,
    vk_code: u32,
    extra_info: usize,
) -> Option<Decision> {
    if constants::is_injected_event(extra_info) {
        track_injected(hook, wparam, vk_code);
        return None;
    }
    let event = key_event(wparam, vk_code)?;
    // The callback checked the switch already; this is for the callers that
    // come here directly. It flips only on this thread, between callbacks
    // (`MainState::set_enabled`), so it cannot flip from here to the
    // decision.
    if !hook.is_enabled() {
        return None;
    }
    // One snapshot for the whole decision, even if a reload swaps the list
    // meanwhile. It is dropped on return, before any action runs.
    let bindings = hook.bindings();
    let (decision, refused) = with_main(|main| {
        let MainState {
            engine,
            timers,
            foreground,
        } = main;
        let env = HookEnv::new(foreground);
        let mut decision = engine.on_key(event, &bindings, &env);
        let requests = std::mem::take(&mut decision.timers);
        let refused = engine.start_timers(requests, timers);
        (decision, refused)
    })?;
    // The engine has forgotten a timer the main thread could not set: that
    // Hold never fires (KS-33).
    for _ in 0..refused {
        counters::bump(Counter::HoldTimerNotStarted);
    }
    Some(decision)
}

/// One of the daemon's own injected events (the sentinel): Windows applies
/// it, so the engine follows a modifier's state from it, which it reads
/// from no key state (roadmap item 2.5, cut D2). It is never decided:
/// nothing fires and it always passes, so no feedback loop is possible. Any
/// other key, such as the menu mask key, asks for no state. While remapping
/// is off nothing is followed: the reset of `swch on` reads every key.
fn track_injected(hook: &KeyboardHook, wparam: WPARAM, vk_code: u32) {
    let Some(event) = key_event(wparam, vk_code) else {
        return;
    };
    if !ModifierSet::ALL.contains(event.vk) || !hook.is_enabled() {
        return;
    }
    // `None` on re-entry, which `with_main` counts and notes as hidden input.
    let _ = with_main(|main| main.engine.track_injected(event));
}

/// Carries out a decision on the calling thread, outside the main state's
/// borrow: the menu mask key if it asks for one, then its actions in
/// order. The strokes of one decision go out in as few `SendInput` calls
/// as their order allows: the mask and the keys of the actions before the
/// next non-input action share one batch. Runs in the hook callback and
/// in the main loop's timer drain.
///
/// Whether an action ran on this thread: the menu mask key or a fast
/// action. A slow action is queued for the executor and runs there, so it
/// does not count (roadmap item 3.5).
pub(crate) fn carry_out(hook: &KeyboardHook, decision: Decision) -> bool {
    // Destructured without `..`: a new field of `Decision` does not compile
    // until it is carried out here. `suppress` is the callback's to act on;
    // `timers` were started under the borrow that decided the event or the
    // timer (`decide_event`, the main loop), so none reach this point.
    let Decision {
        suppress: _,
        fire,
        timers: _,
        mask,
    } = decision;
    // An ordinary key asks for nothing: no batch is built at all.
    if !mask && fire.is_empty() {
        return false;
    }

    let mut ran_action = false;
    let mut batch = input::Batch::new();
    if mask {
        // The mask is two strokes: a batch with no room for both is sent
        // first, and the emptied batch takes it.
        while !batch.push_mask() {
            input::send_counted(&mut batch);
        }
        ran_action = true;
    }
    for action in fire {
        match action.as_fast() {
            Some(fast) => match fast.strokes() {
                Some(vk) => {
                    // A press is never split between two calls: a full
                    // batch is sent first, and an emptied batch takes it.
                    // The loop ends only because `send_counted` empties the
                    // batch; a sender that left strokes in it would spin.
                    while !batch.push_press(vk) {
                        input::send_counted(&mut batch);
                    }
                    ran_action = true;
                }
                None => {
                    // A non-input action must not run while a batch is
                    // pending: its `PostMessageW` could be handled by the
                    // target before the keys decided before it.
                    input::send_counted(&mut batch);
                    fast.run();
                    #[cfg(test)]
                    input::record(input::Recorded::NotInput);
                    ran_action = true;
                }
            },
            None => {
                // A slow action must not be queued behind an unsent batch,
                // for the same reason. Neither waits: a queue that is full
                // or an executor that has stopped is counted by `submit`.
                input::send_counted(&mut batch);
                let target = TargetWindow::for_action(&action);
                let _ = hook.submit(action, target);
                #[cfg(test)]
                input::record(input::Recorded::Queued);
            }
        }
    }
    input::send_counted(&mut batch);
    ran_action
}

pub(crate) unsafe extern "system" fn keyboard_hook_callback(
    code: i32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if code < 0 {
        // SAFETY: passes the event on with the exact arguments the system
        // gave this hook procedure, as the hook contract requires for a
        // negative code.
        return unsafe { CallNextHookEx(None, code, wparam, lparam) };
    }

    let hook = get_hook();
    // Before the switch: the hook watchdog compares every call with the raw
    // keyboard input, also while remapping is off (roadmap item 2.4).
    hook.health().callback_seen();
    if !hook.is_enabled() {
        // SAFETY: passes the event on with the exact arguments the system
        // gave this hook procedure. Remapping is off (`swch off`): the event
        // is not even read, so injected and physical events pass alike.
        return unsafe { CallNextHookEx(None, code, wparam, lparam) };
    }

    // Our own work only: from here until the decision is carried out, not
    // the passes above, which do nothing, nor CallNextHookEx (roadmap item
    // 2.1). Two clock reads and one RMW per event, and one tick count read
    // for a physical event (roadmap item 2.5).
    let started = Instant::now();
    // SAFETY: for code >= 0 (HC_ACTION) lparam points to a valid
    // KBDLLHOOKSTRUCT supplied by the hook dispatcher for the duration of
    // this call; four fields are copied out of it here.
    let event = unsafe { &*(lparam.0 as *const KBDLLHOOKSTRUCT) };
    let stamp = event.time;
    let injected = event.flags.contains(LLKHF_INJECTED);
    #[cfg(debug_assertions)]
    crate::hook::debug_hold::hold_if_asked(wparam, event.vkCode);
    let (suppress, ran_action) = match decide_event(hook, wparam, event.vkCode, event.dwExtraInfo) {
        Some(decision) => {
            let suppress = decision.suppress;
            let ran_action = carry_out(hook, decision);
            (suppress, ran_action)
        }
        None => (false, false),
    };
    let ran = started.elapsed();
    counters::record_callback(ran);
    // The budget of the hot path (roadmap item 3.5): one comparison per
    // callback, on the run time already computed, and one atomic RMW only
    // for a callback that passed the budget.
    if counters::over_budget(ran) {
        counters::bump(if ran_action {
            Counter::CallbackOverBudgetWithAction
        } else {
            Counter::CallbackOverBudget
        });
    }
    // An injected event's stamp is its injector's own unless it passed 0
    // (KEYBDINPUT), so only its run time counts.
    let age = if injected {
        0
    } else {
        event_age_ms(tick_count(), stamp)
    };
    if late_callback(age, ran) {
        note_late();
    }
    if suppress {
        return LRESULT(1);
    }

    // SAFETY: passes the event on with the exact arguments the system gave
    // this hook procedure.
    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}

/// How long ago a key event stamped `stamp_ms` happened, at tick `now_ms`
/// (both `GetTickCount` milliseconds, roadmap item 2.5): their difference,
/// which wraps as `GetMessageTime` prescribes, or 0 for a stamp ahead of
/// the clock, a difference of 2^31 ms or more.
pub(crate) fn event_age_ms(now_ms: u32, stamp_ms: u32) -> u32 {
    let age = now_ms.wrapping_sub(stamp_ms);
    if age >= 1 << 31 { 0 } else { age }
}

/// Whether a callback of an event `age_ms` old at its exit, which ran for
/// `ran`, was late enough that Windows may have timed out the hook calls of
/// the key events behind it (roadmap item 2.5).
fn late_callback(age_ms: u32, ran: Duration) -> bool {
    ran >= HOOK_LATE || age_ms >= HOOK_LATE_MS
}

/// Foreground-window-change callback installed via `SetWinEventHook`. The
/// main thread's foreground cache reads the new window's executable name,
/// and the engine's hiding count moves: the keyboard hook may have missed
/// key events while a higher-integrity window had focus, so the main
/// thread's drain reads the modifiers from the OS, and the posted wake
/// brings that drain right after the current message (roadmap item 2.5).
/// A modifier whose key-down the engine swallowed is not read (Windows
/// never saw it go down, KS-14), so a lost key-up of such a modifier is not
/// repaired then. While remapping is off it does nothing: the reset at
/// `swch on` reads the foreground and every held key from the OS anyway.
pub(crate) unsafe extern "system" fn foreground_changed(
    _hook: HWINEVENTHOOK,
    _event: u32,
    hwnd: HWND,
    _id_object: i32,
    _id_child: i32,
    _thread: u32,
    _time: u32,
) {
    let hook = get_hook();
    if !hook.is_enabled() {
        return;
    }
    // `None` only on re-entry, which nothing triggers today (module docs);
    // the refusal is then noted as hidden input, which the drain reads too.
    let _ = with_main(|main| main.foreground_changed(hwnd));
    // Outside the borrow: a post only.
    wake_this_thread();
}

/// What a desktop switch tells the main loop (roadmap item 2.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DesktopSwitchNote {
    /// Keyboard input left this desktop or came back to it.
    Signal(InputSignal),
    /// Windows would not say where input is now.
    Unknown(HRESULT),
}

/// Classifies a desktop switch by whether this thread's desktop has
/// keyboard input after it (`platform::desktop::input_is_on_this_desktop`).
/// Asked when the switch is delivered, so a late switch event reads where
/// input is now, never where it was.
pub(crate) fn desktop_switch_note(input_here: windows::core::Result<bool>) -> DesktopSwitchNote {
    match input_here {
        Ok(true) => DesktopSwitchNote::Signal(InputSignal::DesktopSwitchedBack),
        Ok(false) => DesktopSwitchNote::Signal(InputSignal::DesktopSwitchedAway),
        Err(error) => DesktopSwitchNote::Unknown(error.code()),
    }
}

/// `EVENT_SYSTEM_DESKTOPSWITCH` callback installed via `SetWinEventHook`,
/// on the main thread: notes where keyboard input went for the main loop's
/// drain, which resets when it left this desktop (roadmap item 2.3). Two
/// user32 reads and a flag here, nothing on the keyboard path; while
/// remapping is off it does nothing.
pub(crate) unsafe extern "system" fn desktop_switched(
    _hook: HWINEVENTHOOK,
    _event: u32,
    _hwnd: HWND,
    _id_object: i32,
    _id_child: i32,
    _thread: u32,
    _time: u32,
) {
    if !get_hook().is_enabled() {
        return;
    }
    match desktop_switch_note(desktop::input_is_on_this_desktop()) {
        DesktopSwitchNote::Signal(signal) => note_input_signal(signal),
        DesktopSwitchNote::Unknown(error) => note_unknown_desktop_switch(error),
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::rc::Rc;
    use std::sync::{Arc, PoisonError, mpsc};
    use std::thread;
    use std::time::Duration;

    use super::*;
    use crate::core::constants::injected_sentinel;
    use crate::core::executor::testing::{FakeRunner, Record, leaked_counters, next_record};
    use crate::core::executor::{Executor, QUEUE_CAPACITY, Stopped};
    use crate::core::windows_actions::{BindAction, FastAction, fast_actions_run};
    use crate::data::binding::Binding;
    use crate::data::condition::Condition;
    use crate::data::key_combination::KeyCombination;
    use crate::data::sequence::SequenceStep;
    use crate::data::trigger::Trigger;
    use crate::engine::InputSignal;
    use crate::hook::main_thread::{
        MAIN_WAKE, MainThread, REFUSED, hidden_input_notes, take_pending_signals, with_main,
    };
    use crate::platform::foreground::{ForegroundCache, WindowQuery};
    use crate::scan::{code_lines, production_lines};

    // No test installs a hook. Every test that reaches the engine makes its
    // thread a main thread (`MainThread::new`), which owns the engine and
    // its gesture timers; no loop runs unless a test says so. The
    // `decide_event` tests use a local `KeyboardHook`, so no action runs
    // (`carry_out` is not called); the `carry_out` tests run only
    // `DoNothing` here and send every other action to an executor whose
    // runner only records, and a fast action is only recorded under test
    // anyway; the extern-callback tests drive the process-wide hook, one at a
    // time (`GLOBAL_HOOK`), and say why that is safe. `HookEnv` only
    // reads `GetAsyncKeyState`, the live state of the machine's keyboard,
    // which the main thread's read of the modifiers takes between events
    // (roadmap item 2.5), so every F13 binding sets `allow_extra_modifiers`:
    // under exact matching a modifier the user happens to hold while the
    // tests run would otherwise stop it matching.

    /// Turns the process-wide hook's remapping back on when dropped, also on
    /// unwind, so a failed test leaves the next one remapping on.
    struct RemappingOnAtEnd;

    impl Drop for RemappingOnAtEnd {
        fn drop(&mut self) {
            let _ = with_main(|main| main.set_enabled(get_hook(), true));
        }
    }

    /// Turns remapping on or off on `hook` through this thread's main
    /// state, as the main thread serves `swch on` and `off`, and returns
    /// whether the switch changed.
    fn set_enabled(hook: &KeyboardHook, enabled: bool) -> bool {
        with_main(|main| main.set_enabled(hook, enabled))
            .expect("this thread has a free main state")
    }

    fn hook_with(binding: Binding) -> KeyboardHook {
        let hook = KeyboardHook::new();
        hook.update_bindings(vec![binding]);
        hook
    }

    fn message(msg: u32) -> WPARAM {
        WPARAM(msg as usize)
    }

    /// Calls the extern keyboard callback with one event of `vk`, as the
    /// hook dispatcher would, stamped with the tick count as Windows stamps
    /// it, and returns what it returns.
    fn call_keyboard_callback(vk: u32, msg: u32) -> LRESULT {
        call_callback_with(
            KBDLLHOOKSTRUCT {
                vkCode: vk,
                time: tick_count(),
                ..Default::default()
            },
            msg,
        )
    }

    /// Calls the extern keyboard callback with `info`, as the hook
    /// dispatcher would, and returns what it returns.
    fn call_callback_with(info: KBDLLHOOKSTRUCT, msg: u32) -> LRESULT {
        // SAFETY: code 0 is HC_ACTION, and lparam points to `info`, a
        // KBDLLHOOKSTRUCT on this stack frame that outlives the call: all
        // the callback dereferences. No hook is installed and this thread is
        // not inside a hook dispatch, so the pass path's CallNextHookEx has
        // no next hook procedure to call; its hhk argument is ignored
        // (Microsoft Learn, CallNextHookEx), and it neither injects input
        // nor delivers the event to any window.
        unsafe {
            keyboard_hook_callback(
                0,
                WPARAM(msg as usize),
                LPARAM(&info as *const KBDLLHOOKSTRUCT as isize),
            )
        }
    }

    #[test]
    fn physical_key_events_reach_the_engine() {
        let _main = MainThread::new().expect("the main thread is set up");
        let hook = hook_with(
            Binding::new(KeyCombination::new(VK_F13), BindAction::DoNothing)
                .with_allow_extra_modifiers(true),
        );
        let f13 = u32::from(VK_F13.0);

        // All four key messages, and each key-up follows a suppressed
        // key-down, so it must reach the engine to be suppressed too.
        for (down, up) in [(WM_KEYDOWN, WM_KEYUP), (WM_SYSKEYDOWN, WM_SYSKEYUP)] {
            let pressed =
                decide_event(&hook, message(down), f13, 0).expect("a key-down reaches the engine");
            assert!(pressed.suppress);
            assert_eq!(pressed.fire, [BindAction::DoNothing]);

            let released =
                decide_event(&hook, message(up), f13, 0).expect("a key-up reaches the engine");
            assert!(released.suppress);
            assert!(released.fire.is_empty());
        }

        let unbound = decide_event(&hook, message(WM_KEYDOWN), u32::from(VK_A.0), 0)
            .expect("an unbound key-down reaches the engine");
        assert!(!unbound.suppress);
        assert!(unbound.fire.is_empty());
    }

    /// What a [`CountingQuery`] was asked.
    #[derive(Default)]
    struct Asked {
        image_names: Cell<u32>,
        titles: Cell<u32>,
    }

    /// A [`WindowQuery`] for one window, `FAKE_WINDOW`, of process `pid`,
    /// named `x.exe`, whose title the test sets. No Win32 call sees it.
    struct CountingQuery {
        pid: u32,
        title: Rc<std::cell::RefCell<String>>,
        asked: Rc<Asked>,
    }

    const FAKE_WINDOW: usize = 0x4242;

    fn fake_window() -> HWND {
        HWND(FAKE_WINDOW as *mut std::ffi::c_void)
    }

    impl WindowQuery for CountingQuery {
        fn foreground(&self) -> HWND {
            fake_window()
        }
        fn owner(&self, _window: HWND) -> u32 {
            self.pid
        }
        fn image_name(&self, _pid: u32) -> Option<String> {
            self.asked.image_names.set(self.asked.image_names.get() + 1);
            Some("x.exe".to_owned())
        }
        fn title(&self, _window: HWND) -> Option<String> {
            self.asked.titles.set(self.asked.titles.get() + 1);
            Some(self.title.borrow().clone())
        }
    }

    /// Makes `FAKE_WINDOW` of process `pid` this thread's foreground, as the
    /// foreground hook reports it, through a counting query. Returns what
    /// the query is asked and the title it answers with.
    fn fake_foreground(pid: u32, title: &str) -> (Rc<Asked>, Rc<std::cell::RefCell<String>>) {
        let asked = Rc::new(Asked::default());
        let title = Rc::new(std::cell::RefCell::new(title.to_owned()));
        let query = CountingQuery {
            pid,
            title: Rc::clone(&title),
            asked: Rc::clone(&asked),
        };
        with_main(|main| {
            main.foreground = ForegroundCache::with_query(Box::new(query));
            main.foreground_changed(fake_window());
        })
        .expect("the main state is free");
        (asked, title)
    }

    #[test]
    fn a_hundred_conditional_presses_in_one_window_query_its_process_once() {
        // Roadmap item 2.3's latency acceptance: the executable name is
        // cached per window from the foreground event, so a `when:` on the
        // hook path never queries the process.
        let _main = MainThread::new().expect("the main thread is set up");
        let (asked, _) = fake_foreground(4242, "Untitled");
        let hook = hook_with(
            Binding::new(KeyCombination::new(VK_F13), BindAction::DoNothing)
                .with_condition(Condition::AppEquals("x.exe".to_owned()))
                .with_allow_extra_modifiers(true),
        );
        let f13 = u32::from(VK_F13.0);

        for _ in 0..100 {
            let down = decide_event(&hook, message(WM_KEYDOWN), f13, 0)
                .expect("a key-down reaches the engine");
            assert_eq!(down.fire, [BindAction::DoNothing], "the when: holds");
            let up = decide_event(&hook, message(WM_KEYUP), f13, 0)
                .expect("a key-up reaches the engine");
            assert!(up.suppress, "the key-up follows its swallowed key-down");
        }
        assert_eq!(
            asked.image_names.get(),
            1,
            "one process-name query for a hundred presses in one window"
        );
    }

    #[test]
    fn a_title_condition_reads_the_cached_windows_title_on_each_key_down() {
        // A title changes inside one window (a browser tab): it is read at
        // the key-down that evaluates a title condition, once.
        let _main = MainThread::new().expect("the main thread is set up");
        let (asked, title) = fake_foreground(4242, "GitHub - Mozilla Firefox");
        let hook = hook_with(
            Binding::new(KeyCombination::new(VK_F13), BindAction::DoNothing)
                .with_condition(Condition::TitleContains("GitHub".to_owned()))
                .with_allow_extra_modifiers(true),
        );
        let f13 = u32::from(VK_F13.0);

        let down = decide_event(&hook, message(WM_KEYDOWN), f13, 0).expect("reaches the engine");
        assert_eq!(down.fire, [BindAction::DoNothing], "the GitHub tab");
        let up = decide_event(&hook, message(WM_KEYUP), f13, 0).expect("reaches the engine");
        assert!(up.suppress, "the key-up follows its swallowed key-down");
        *title.borrow_mut() = "Inbox - Mozilla Firefox".to_owned();
        let down = decide_event(&hook, message(WM_KEYDOWN), f13, 0).expect("reaches the engine");
        assert!(down.fire.is_empty(), "another tab of the same window");
        let up = decide_event(&hook, message(WM_KEYUP), f13, 0).expect("reaches the engine");
        assert!(!up.suppress, "the key-up follows its passed key-down");

        assert_eq!(asked.titles.get(), 2, "one title read per key-down");
        assert_eq!(asked.image_names.get(), 1);
    }

    #[test]
    fn a_window_of_this_process_is_never_asked_for_its_title() {
        // GetWindowTextW on a window of this process sends it WM_GETTEXT,
        // which would run this thread's window procedures under the main
        // state's borrow (module docs, Re-entry).
        let _main = MainThread::new().expect("the main thread is set up");
        let (asked, _) = fake_foreground(std::process::id(), "key-switch-rs");
        let hook = hook_with(
            Binding::new(KeyCombination::new(VK_F13), BindAction::DoNothing)
                .with_condition(Condition::TitleContains(String::new()))
                .with_allow_extra_modifiers(true),
        );
        let f13 = u32::from(VK_F13.0);

        let down = decide_event(&hook, message(WM_KEYDOWN), f13, 0).expect("reaches the engine");
        assert!(
            down.fire.is_empty(),
            "a window of this process has no title"
        );
        let up = decide_event(&hook, message(WM_KEYUP), f13, 0).expect("reaches the engine");
        assert!(!up.suppress, "the key-up follows its passed key-down");
        assert_eq!(asked.titles.get(), 0);
        assert_eq!(asked.image_names.get(), 0);
    }

    #[test]
    fn injected_and_unknown_events_bypass_the_engine() {
        let _main = MainThread::new().expect("the main thread is set up");
        let hook = hook_with(
            Binding::new(KeyCombination::new(VK_F13), BindAction::DoNothing)
                .with_trigger(Trigger::Tap(10_000))
                .with_allow_extra_modifiers(true),
        );
        let f13 = u32::from(VK_F13.0);

        assert_eq!(
            decide_event(&hook, message(WM_KEYDOWN), f13, injected_sentinel()),
            None
        );
        // Had the injected key-down reached the engine, F13 would count as
        // held and this physical key-down as an auto-repeat, which a Tap
        // binding skips and passes.
        let pressed = decide_event(&hook, message(WM_KEYDOWN), f13, 0)
            .expect("a physical key-down reaches the engine");
        assert!(pressed.suppress);

        assert_eq!(decide_event(&hook, message(WM_CHAR), f13, 0), None);
    }

    #[test]
    fn disabled_hook_passes_every_event_without_asking_the_engine() {
        let _main = MainThread::new().expect("the main thread is set up");
        let hook = hook_with(
            Binding::new(KeyCombination::new(VK_F13), BindAction::DoNothing)
                .with_allow_extra_modifiers(true),
        );
        let f13 = u32::from(VK_F13.0);

        assert!(set_enabled(&hook, false));
        assert_eq!(
            decide_event(&hook, message(WM_KEYDOWN), f13, 0),
            None,
            "remapping off: a bound key-down passes without reaching the engine"
        );
        assert_eq!(decide_event(&hook, message(WM_KEYUP), f13, 0), None);

        assert!(set_enabled(&hook, true));
        let pressed = decide_event(&hook, message(WM_KEYDOWN), f13, 0)
            .expect("remapping on: the key-down reaches the engine again");
        assert!(pressed.suppress);
    }

    #[test]
    fn extern_callback_swallows_a_bound_key_only_while_remapping_is_on() {
        // The only test of `LRESULT(1)` iff `Decision::suppress` at the
        // extern level. Its remapping-off asserts hold with or without the
        // callback's gate before it asks for the main state, because
        // `decide_event` checks the switch too;
        // `remapping_off_callbacks_pass_without_asking_for_the_engine` pins
        // that gate (A5-m1). The callback reads the process-wide hook, so
        // this test holds `GLOBAL_HOOK`. `carry_out` runs here, and the
        // binding is `DoNothing` so that it starts and sends nothing. If the
        // user holds Win or Alt meanwhile, the swallowed F13 asks for the
        // menu mask key, which under test is only recorded (`platform::input`).
        let _global = GLOBAL_HOOK.lock().unwrap_or_else(PoisonError::into_inner);
        let _main = MainThread::new().expect("the main thread is set up");
        let _on_at_end = RemappingOnAtEnd;
        let f13 = u32::from(VK_F13.0);
        get_hook().update_bindings(vec![
            Binding::new(KeyCombination::new(VK_F13), BindAction::DoNothing)
                .with_allow_extra_modifiers(true),
        ]);
        assert_eq!(
            call_keyboard_callback(f13, WM_KEYDOWN),
            LRESULT(1),
            "bound F13 down is swallowed"
        );
        assert_eq!(
            call_keyboard_callback(f13, WM_KEYUP),
            LRESULT(1),
            "its key-up is swallowed"
        );
        assert_ne!(
            call_keyboard_callback(u32::from(VK_A.0), WM_KEYDOWN),
            LRESULT(1),
            "an unbound key is passed on"
        );
        assert_ne!(
            call_keyboard_callback(u32::from(VK_A.0), WM_KEYUP),
            LRESULT(1)
        );

        assert!(set_enabled(get_hook(), false));
        assert_ne!(
            call_keyboard_callback(f13, WM_KEYDOWN),
            LRESULT(1),
            "remapping off: the bound key is passed on"
        );
        assert_ne!(call_keyboard_callback(f13, WM_KEYUP), LRESULT(1));

        assert!(set_enabled(get_hook(), true));
        assert_eq!(
            call_keyboard_callback(f13, WM_KEYDOWN),
            LRESULT(1),
            "remapping on again: the bound key is swallowed"
        );
        assert_eq!(call_keyboard_callback(f13, WM_KEYUP), LRESULT(1));
    }

    #[test]
    fn the_keyboard_callback_records_how_long_it_ran() {
        // Roadmap item 2.1: the gauge lives in the process-wide counters,
        // which no test takes (no test starts the daemon's writer), so an
        // event of another test can only raise it. The callback reads the
        // process-wide hook, hence `GLOBAL_HOOK`; the binding is
        // `DoNothing`, so nothing is sent.
        let _global = GLOBAL_HOOK.lock().unwrap_or_else(PoisonError::into_inner);
        let _main = MainThread::new().expect("the main thread is set up");
        get_hook().update_bindings(vec![
            Binding::new(KeyCombination::new(VK_F13), BindAction::DoNothing)
                .with_allow_extra_modifiers(true),
        ]);
        let f13 = u32::from(VK_F13.0);

        call_keyboard_callback(f13, WM_KEYDOWN);
        call_keyboard_callback(f13, WM_KEYUP);

        assert!(counters::COUNTERS.longest_callback() > Duration::ZERO);
    }

    #[test]
    fn the_keyboard_callback_counts_every_call_also_while_remapping_is_off() {
        // Roadmap item 2.4: the hook watchdog compares raw keyboard input
        // with this heartbeat, so every call with code >= 0 counts: an
        // injected event and one while remapping is off too, or a hook that
        // dies under `swch off` would go unnoticed. The callback reads the
        // process-wide hook, hence `GLOBAL_HOOK`, which also makes the
        // difference exact; the binding is `DoNothing`.
        let _global = GLOBAL_HOOK.lock().unwrap_or_else(PoisonError::into_inner);
        let _main = MainThread::new().expect("the main thread is set up");
        let _on_at_end = RemappingOnAtEnd;
        get_hook().update_bindings(vec![
            Binding::new(KeyCombination::new(VK_F13), BindAction::DoNothing)
                .with_allow_extra_modifiers(true),
        ]);
        let f13 = u32::from(VK_F13.0);
        let before = get_hook().health().callbacks();

        call_keyboard_callback(f13, WM_KEYDOWN);
        call_keyboard_callback(f13, WM_KEYUP);
        let injected = KBDLLHOOKSTRUCT {
            vkCode: f13,
            flags: LLKHF_INJECTED,
            time: tick_count(),
            dwExtraInfo: injected_sentinel(),
            ..Default::default()
        };
        // SAFETY: code 0 is HC_ACTION, and lparam points to `injected`, a
        // KBDLLHOOKSTRUCT on this stack frame that outlives the call; no
        // hook is installed, so the pass path's CallNextHookEx calls no
        // next hook procedure.
        unsafe {
            keyboard_hook_callback(
                0,
                WPARAM(WM_KEYDOWN as usize),
                LPARAM(&injected as *const KBDLLHOOKSTRUCT as isize),
            )
        };
        assert!(set_enabled(get_hook(), false));
        call_keyboard_callback(f13, WM_KEYDOWN);
        call_keyboard_callback(f13, WM_KEYUP);

        assert_eq!(get_hook().health().callbacks() - before, 5);
    }

    #[test]
    fn lateness_counts_age_and_run_with_a_17_ms_boundary() {
        // Roadmap item 2.5, E4: two ticks of the system clock.
        let fast = Duration::from_millis(1);
        assert!(!late_callback(16, fast), "16 ms old");
        assert!(late_callback(17, fast), "17 ms old");
        assert!(!late_callback(0, Duration::from_micros(16_999)));
        assert!(late_callback(0, Duration::from_millis(17)), "ran 17 ms");
        assert_eq!(event_age_ms(1000, 990), 10);
        assert_eq!(event_age_ms(4, u32::MAX - 5), 10, "across the wrap");
        assert_eq!(event_age_ms(1000, 1005), 0, "a stamp 5 ms ahead");
        assert_eq!(event_age_ms(1000, 1000), 0);
    }

    /// Calls the extern keyboard callback with the unbound A's key-down,
    /// stamped `age_ms` before now, and `flags`, and returns how many notes
    /// of hidden input it left on this thread.
    fn notes_of_a_callback(age_ms: u32, flags: KBDLLHOOKSTRUCT_FLAGS) -> u64 {
        let before = hidden_input_notes();
        let info = KBDLLHOOKSTRUCT {
            vkCode: u32::from(VK_A.0),
            flags,
            time: tick_count().wrapping_sub(age_ms),
            ..Default::default()
        };
        call_callback_with(info, WM_KEYDOWN);
        call_keyboard_callback(u32::from(VK_A.0), WM_KEYUP);
        hidden_input_notes() - before
    }

    /// The bindings of the lateness tests, on the process-wide hook: F13
    /// bound to `DoNothing`, so that A is an ordinary key.
    fn bind_f13_on_the_process_wide_hook() {
        get_hook().update_bindings(vec![
            Binding::new(KeyCombination::new(VK_F13), BindAction::DoNothing)
                .with_allow_extra_modifiers(true),
        ]);
    }

    #[test]
    fn a_callback_for_an_event_a_second_old_notes_hidden_input_and_counts_hook_late() {
        // E4: the event waited a second for its call, so Windows may have
        // timed out the calls behind it. The callback reads the process-wide
        // hook, hence `GLOBAL_HOOK`; the A key passes, nothing is sent.
        let _global = GLOBAL_HOOK.lock().unwrap_or_else(PoisonError::into_inner);
        let _main = MainThread::new().expect("the main thread is set up");
        bind_f13_on_the_process_wide_hook();
        let late_before = counters::COUNTERS.get(Counter::HookLate);
        assert!(notes_of_a_callback(1000, KBDLLHOOKSTRUCT_FLAGS(0)) >= 1);
        assert!(counters::COUNTERS.get(Counter::HookLate) > late_before);
    }

    #[test]
    fn a_callback_for_a_fresh_event_notes_nothing() {
        // E4: a prompt event of a callback that ran in microseconds. On a
        // loaded machine one run may take 17 ms, so the check is retried
        // once.
        let _global = GLOBAL_HOOK.lock().unwrap_or_else(PoisonError::into_inner);
        let _main = MainThread::new().expect("the main thread is set up");
        bind_f13_on_the_process_wide_hook();
        let fresh = || notes_of_a_callback(0, KBDLLHOOKSTRUCT_FLAGS(0));
        let first = fresh();
        if first != 0 {
            assert_eq!(fresh(), 0, "a fresh event noted hidden input twice");
        }
    }

    #[test]
    fn an_injected_events_own_stamp_is_not_its_age() {
        // E4: an injector's nonzero `KEYBDINPUT.time` is its own, so an
        // `LLKHF_INJECTED` event a second "old" by its stamp is not late.
        let _global = GLOBAL_HOOK.lock().unwrap_or_else(PoisonError::into_inner);
        let _main = MainThread::new().expect("the main thread is set up");
        bind_f13_on_the_process_wide_hook();
        let injected = || notes_of_a_callback(1000, LLKHF_INJECTED);
        let first = injected();
        if first != 0 {
            assert_eq!(injected(), 0, "an injected stamp noted hidden input twice");
        }
    }

    /// A local hook with an executor whose runner only records, attached.
    fn hook_with_executor(runner: FakeRunner, capacity: usize) -> (KeyboardHook, Executor) {
        let hook = KeyboardHook::new();
        let executor =
            Executor::start(runner, capacity, leaked_counters()).expect("the executor starts");
        hook.attach_executor(Some(executor.handle()));
        (hook, executor)
    }

    /// The mask joins the first key batch of its decision (cut D10, scope
    /// A6): one `SendInput` holds the mask key and the key the action
    /// presses, in that order.
    #[test]
    fn carry_out_sends_the_mask_and_the_first_key_in_one_batch() {
        fn strokes_of(entry: input::Recorded) -> Vec<input::Stroke> {
            match entry {
                input::Recorded::Batch { strokes, len, .. } => {
                    strokes[..len.min(input::BATCH_CAPACITY)].to_vec()
                }
                other => panic!("a batch was expected, not {other:?}"),
            }
        }

        let hook = KeyboardHook::new();
        let _ = input::recorded();
        carry_out(
            &hook,
            Decision {
                mask: true,
                fire: vec![BindAction::PressKey(VK_LEFT)],
                ..Decision::default()
            },
        );
        let (entries, dropped) = input::recorded();
        assert_eq!(dropped, 0, "the record dropped an entry");
        let batches: Vec<Vec<input::Stroke>> = entries.into_iter().map(strokes_of).collect();
        assert_eq!(
            batches,
            [vec![
                input::Stroke::key_down(VIRTUAL_KEY(0xE8)),
                input::Stroke::key_up(VIRTUAL_KEY(0xE8)),
                input::Stroke::key_down(VK_LEFT),
                input::Stroke::key_up(VK_LEFT),
            ]],
            "one batch holds the mask key and the key the action presses"
        );
    }

    /// The order of a decision with a non-input action in the middle (cut
    /// D10, scope A6): the mask and the keys before it share one batch, the
    /// non-input action ends that batch, and the keys after it start the
    /// next one.
    #[test]
    fn carry_out_keeps_the_order_of_a_decision_with_a_posted_message() {
        let hook = KeyboardHook::new();
        let _ = input::recorded();
        carry_out(
            &hook,
            Decision {
                mask: true,
                fire: vec![
                    BindAction::PressKey(VK_LEFT),
                    BindAction::PostMessage {
                        msg: WM_NULL,
                        wparam: 0,
                        lparam: 0,
                    },
                    BindAction::PressKey(VK_HOME),
                ],
                ..Decision::default()
            },
        );
        let (entries, dropped) = input::recorded();
        assert_eq!(dropped, 0, "the record dropped an entry");
        assert_eq!(entries.len(), 3, "{entries:?}");
        match (&entries[0], &entries[1], &entries[2]) {
            (
                input::Recorded::Batch {
                    strokes: first,
                    len: 4,
                    ..
                },
                input::Recorded::NotInput,
                input::Recorded::Batch {
                    strokes: second,
                    len: 2,
                    ..
                },
            ) => {
                assert_eq!(
                    &first[..4],
                    &[
                        input::Stroke::key_down(VIRTUAL_KEY(0xE8)),
                        input::Stroke::key_up(VIRTUAL_KEY(0xE8)),
                        input::Stroke::key_down(VK_LEFT),
                        input::Stroke::key_up(VK_LEFT)
                    ]
                );
                assert_eq!(
                    &second[..2],
                    &[
                        input::Stroke::key_down(VK_HOME),
                        input::Stroke::key_up(VK_HOME)
                    ]
                );
            }
            other => panic!("unexpected record: {other:?}"),
        }
    }

    /// `mask: false` sends no mask stroke (cut D10), whatever the decision
    /// fires.
    #[test]
    fn carry_out_sends_no_mask_stroke_when_the_decision_asks_for_none() {
        let hook = KeyboardHook::new();
        let _ = input::recorded();
        carry_out(
            &hook,
            Decision {
                mask: false,
                fire: vec![
                    BindAction::PressKey(VK_LEFT),
                    BindAction::PostMessage {
                        msg: WM_NULL,
                        wparam: 0,
                        lparam: 0,
                    },
                    BindAction::PressKey(VK_HOME),
                ],
                ..Decision::default()
            },
        );
        let (entries, dropped) = input::recorded();
        assert_eq!(dropped, 0, "the record dropped an entry");
        assert_eq!(entries.len(), 3, "{entries:?}");
        for entry in &entries {
            if let input::Recorded::Batch { strokes, len, .. } = entry {
                for stroke in &strokes[..(*len).min(input::BATCH_CAPACITY)] {
                    assert!(
                        !matches!(stroke, input::Stroke::Key { vk, .. } if vk.0 == 0xE8),
                        "a mask stroke went out: {stroke:?}"
                    );
                }
            }
        }
        match (&entries[0], &entries[2]) {
            (
                input::Recorded::Batch {
                    strokes: first,
                    len: 2,
                    ..
                },
                input::Recorded::Batch {
                    strokes: second,
                    len: 2,
                    ..
                },
            ) => {
                assert_eq!(
                    &first[..2],
                    &[
                        input::Stroke::key_down(VK_LEFT),
                        input::Stroke::key_up(VK_LEFT)
                    ]
                );
                assert_eq!(
                    &second[..2],
                    &[
                        input::Stroke::key_down(VK_HOME),
                        input::Stroke::key_up(VK_HOME)
                    ]
                );
            }
            other => panic!("unexpected record: {other:?}"),
        }
    }

    /// A decision with only a non-input action records one `NotInput` and no
    /// batch (cut D10).
    #[test]
    fn a_decision_with_only_a_non_input_action_records_no_batch() {
        let hook = KeyboardHook::new();
        let _ = input::recorded();
        carry_out(
            &hook,
            Decision {
                fire: vec![BindAction::DoNothing],
                ..Decision::default()
            },
        );
        let (entries, dropped) = input::recorded();
        assert_eq!(dropped, 0, "the record dropped an entry");
        assert_eq!(entries, [input::Recorded::NotInput]);
    }

    /// A decision whose actions overflow the batch sends the overflowing
    /// press whole in a second batch (cut D2, D10): a press is never split
    /// between two `SendInput` calls.
    #[test]
    fn a_decision_that_overflows_sends_the_whole_press_in_a_second_batch() {
        let hook = KeyboardHook::new();
        let _ = input::recorded();
        let fire: Vec<BindAction> = (0..8).map(|_| BindAction::PressKey(VK_LEFT)).collect();
        carry_out(
            &hook,
            Decision {
                mask: true,
                fire,
                ..Decision::default()
            },
        );
        let (entries, dropped) = input::recorded();
        assert_eq!(dropped, 0, "the record dropped an entry");
        assert_eq!(entries.len(), 2, "{entries:?}");
        match (&entries[0], &entries[1]) {
            (
                input::Recorded::Batch {
                    strokes: first,
                    len: 16,
                    ..
                },
                input::Recorded::Batch {
                    strokes: second,
                    len: 2,
                    ..
                },
            ) => {
                assert_eq!(
                    &first[..2],
                    &[
                        input::Stroke::key_down(VIRTUAL_KEY(0xE8)),
                        input::Stroke::key_up(VIRTUAL_KEY(0xE8))
                    ]
                );
                for pair in first[2..16].chunks(2) {
                    assert_eq!(
                        pair,
                        &[
                            input::Stroke::key_down(VK_LEFT),
                            input::Stroke::key_up(VK_LEFT)
                        ]
                    );
                }
                assert_eq!(
                    &second[..2],
                    &[
                        input::Stroke::key_down(VK_LEFT),
                        input::Stroke::key_up(VK_LEFT)
                    ]
                );
            }
            other => panic!("unexpected record: {other:?}"),
        }
    }

    /// The two counters count a batch kind, once per batch (cut D11): a
    /// short batch that carried the mask bumps `menu_mask_short`, one that
    /// carried a key press bumps `key_press_short`, a batch of both bumps
    /// both once, and a second batch of the same decision carries only its
    /// own kinds.
    #[test]
    fn a_short_batch_bumps_the_counter_of_each_kind_it_carried() {
        let hook = KeyboardHook::new();
        let mask = counters::COUNTERS.get(Counter::MenuMaskShort);
        let key = counters::COUNTERS.get(Counter::KeyPressShort);

        // A mask batch alone.
        input::force_sent(Some(1));
        let mut batch = input::Batch::new();
        batch.push_mask();
        input::send_counted(&mut batch);
        assert_eq!(counters::COUNTERS.get(Counter::MenuMaskShort), mask + 1);
        assert_eq!(counters::COUNTERS.get(Counter::KeyPressShort), key);

        // A key batch alone.
        let mut batch = input::Batch::new();
        batch.push_press(VK_LEFT);
        input::send_counted(&mut batch);
        assert_eq!(counters::COUNTERS.get(Counter::MenuMaskShort), mask + 1);
        assert_eq!(counters::COUNTERS.get(Counter::KeyPressShort), key + 1);

        // A batch of both kinds bumps both, once each.
        let mut batch = input::Batch::new();
        batch.push_mask();
        batch.push_press(VK_LEFT);
        input::send_counted(&mut batch);
        assert_eq!(counters::COUNTERS.get(Counter::MenuMaskShort), mask + 2);
        assert_eq!(counters::COUNTERS.get(Counter::KeyPressShort), key + 2);

        // A whole count bumps nothing, and neither does an empty batch.
        input::force_sent(None);
        let mut batch = input::Batch::new();
        batch.push_mask();
        batch.push_press(VK_LEFT);
        assert_eq!(input::send_counted(&mut batch), 4);
        let mut empty = input::Batch::new();
        assert_eq!(input::send_counted(&mut empty), 0);
        assert_eq!(counters::COUNTERS.get(Counter::MenuMaskShort), mask + 2);
        assert_eq!(counters::COUNTERS.get(Counter::KeyPressShort), key + 2);

        // A decision that overflows into two batches: the first carries the
        // mask, the second does not, so a short count of both bumps
        // `menu_mask_short` once and `key_press_short` twice.
        input::force_sent(Some(1));
        let fire: Vec<BindAction> = (0..8).map(|_| BindAction::PressKey(VK_LEFT)).collect();
        carry_out(
            &hook,
            Decision {
                mask: true,
                fire,
                ..Decision::default()
            },
        );
        input::force_sent(None);
        assert_eq!(counters::COUNTERS.get(Counter::MenuMaskShort), mask + 3);
        assert_eq!(counters::COUNTERS.get(Counter::KeyPressShort), key + 4);
        let _ = input::recorded();
    }

    #[test]
    fn carry_out_queues_the_slow_actions_in_order_and_runs_none_here() {
        // Only `DoNothing` runs here: a test must not run a real action.
        let (tx, records) = mpsc::channel();
        let (hook, executor) = hook_with_executor(FakeRunner::new(tx), QUEUE_CAPACITY);

        carry_out(
            &hook,
            Decision {
                fire: vec![
                    BindAction::DoNothing,
                    BindAction::Launch {
                        exe: "no-such.exe".to_owned(),
                        args: Vec::new(),
                    },
                    BindAction::OpenUrl("https://example.com".to_owned()),
                    BindAction::Sequence(Arc::new(vec![SequenceStep::PressKey(VK_F13)])),
                ],
                ..Decision::default()
            },
        );

        let ran: Vec<Record> = (0..3).map(|_| next_record(&records)).collect();
        let texts: Vec<&str> = ran.iter().map(Record::text).collect();
        assert_eq!(
            texts,
            ["launch no-such.exe", "open https://example.com", "key F13"]
        );
        for record in &ran {
            assert_eq!(record.thread, executor.thread().id());
            assert_ne!(record.thread, thread::current().id());
        }
        hook.attach_executor(None);
        assert_eq!(executor.stop(), Stopped::Joined);
        assert!(records.try_recv().is_err(), "DoNothing never reaches it");
    }

    #[test]
    fn carry_out_queues_a_text_and_types_nothing_on_the_firing_thread() {
        let (tx, records) = mpsc::channel();
        let (hook, executor) = hook_with_executor(FakeRunner::new(tx), QUEUE_CAPACITY);
        let _ = fast_actions_run();

        carry_out(
            &hook,
            Decision {
                fire: vec![BindAction::Text(Arc::from("abc")), BindAction::DoNothing],
                ..Decision::default()
            },
        );

        let typed = next_record(&records);
        assert_eq!(typed.text(), "text (3 chars)");
        assert_eq!(typed.thread, executor.thread().id());
        assert_ne!(typed.thread, thread::current().id());
        assert_eq!(
            fast_actions_run(),
            [FastAction::DoNothing],
            "only DoNothing ran on the firing thread"
        );
        hook.attach_executor(None);
        assert_eq!(executor.stop(), Stopped::Joined);
        assert!(records.try_recv().is_err(), "the Text reached it once");
    }

    #[test]
    fn carry_out_queues_a_paste_and_sends_nothing_on_the_firing_thread() {
        let (tx, records) = mpsc::channel();
        let (hook, executor) = hook_with_executor(FakeRunner::new(tx), QUEUE_CAPACITY);
        let _ = fast_actions_run();
        let spec = crate::data::paste::PasteSpec::new("abc", vec![VK_CONTROL, VK_V], 50)
            .expect("a valid spec");

        carry_out(
            &hook,
            Decision {
                fire: vec![BindAction::Paste(Arc::new(spec)), BindAction::DoNothing],
                ..Decision::default()
            },
        );

        let pasted = next_record(&records);
        assert_eq!(pasted.text(), "keys Ctrl+V");
        assert_eq!(pasted.thread, executor.thread().id());
        assert_ne!(pasted.thread, thread::current().id());
        assert_eq!(
            fast_actions_run(),
            [FastAction::DoNothing],
            "only DoNothing ran on the firing thread"
        );
        hook.attach_executor(None);
        assert_eq!(executor.stop(), Stopped::Joined);
        assert!(records.try_recv().is_err(), "the Paste reached it once");
    }

    /// How long each of 20 `carry_out` calls with one `OpenUrl` took, on
    /// a fresh executor whose runner blocks 500 ms per call.
    fn twenty_carry_out_times() -> Vec<Duration> {
        let (tx, _records) = mpsc::channel();
        let (hook, executor) = hook_with_executor(
            FakeRunner::new(tx).with_block(Duration::from_millis(500)),
            64,
        );
        let times = (0..20)
            .map(|_| {
                let decision = Decision {
                    fire: vec![BindAction::OpenUrl("https://example.com".to_owned())],
                    ..Decision::default()
                };
                let begun = Instant::now();
                carry_out(&hook, decision);
                begun.elapsed()
            })
            .collect();
        hook.attach_executor(None);
        assert_eq!(executor.stop(), Stopped::Joined);
        times
    }

    #[test]
    fn carry_out_returns_in_under_5_ms_while_slow_actions_block() {
        // Roadmap item 2.1: the runner stands in for OpenUrl against a cold
        // browser. Every one of the 20 under 5 ms, one whole-batch retry.
        let limit = Duration::from_millis(5);
        let first = twenty_carry_out_times();
        if first.iter().all(|took| *took < limit) {
            return;
        }
        let second = twenty_carry_out_times();
        assert!(
            second.iter().all(|took| *took < limit),
            "a carry_out took 5 ms or more twice: {first:?}, then {second:?}"
        );
    }

    /// Detaches the executor from the process-wide hook when dropped, also
    /// on unwind, and only then stops it.
    struct DetachAtEnd(Option<Executor>);

    impl Drop for DetachAtEnd {
        fn drop(&mut self) {
            get_hook().attach_executor(None);
            if let Some(executor) = self.0.take() {
                let _ = executor.stop();
            }
        }
    }

    #[test]
    fn a_thousand_hold_presses_through_the_adapter_keep_at_most_one_timer_queued() {
        // Roadmap item 2.2, KS-33: a Hold press sets the main thread's one
        // gesture timer instead of starting a thread, and a cancelled Hold's
        // timer is dropped when the next one is started. The callback reads
        // the process-wide hook, hence `GLOBAL_HOOK`; the action is
        // `DoNothing`, and none fires within the 10 s term.
        let _global = GLOBAL_HOOK.lock().unwrap_or_else(PoisonError::into_inner);
        let _main = MainThread::new().expect("the main thread is set up");
        get_hook().update_bindings(vec![
            Binding::new(KeyCombination::new(VK_F13), BindAction::DoNothing)
                .with_trigger(Trigger::Hold(10_000))
                .with_allow_extra_modifiers(true),
        ]);
        let f13 = u32::from(VK_F13.0);

        for _ in 0..1000 {
            assert_eq!(call_keyboard_callback(f13, WM_KEYDOWN), LRESULT(1));
            assert_eq!(call_keyboard_callback(f13, WM_KEYUP), LRESULT(1));
        }

        let (queued, live) = with_main(|main| {
            let queued = main.timers.queue.len();
            let far = Instant::now() + Duration::from_secs(60);
            let live = std::iter::from_fn(|| main.timers.queue.take_due(far))
                .filter(|timer| main.engine.is_live(timer.token))
                .count();
            (queued, live)
        })
        .expect("the main state is free");
        assert!(queued <= 1, "{queued} timers queued after 1000 presses");
        assert_eq!(live, 0, "no press is pending after its key-up");
    }

    #[test]
    fn remapping_off_callbacks_pass_without_asking_for_the_engine() {
        // A5-m1, the successor of the engine-lock test: while remapping is
        // off both callbacks return before they ask for the main state. The
        // test holds the state borrowed while they run, so a callback that
        // asks is refused, and the refusal is counted. With remapping on the
        // keyboard callback does ask: the control.
        let _global = GLOBAL_HOOK.lock().unwrap_or_else(PoisonError::into_inner);
        let _main = MainThread::new().expect("the main thread is set up");
        let _on_at_end = RemappingOnAtEnd;
        get_hook().update_bindings(vec![
            Binding::new(KeyCombination::new(VK_F13), BindAction::DoNothing)
                .with_allow_extra_modifiers(true),
        ]);
        assert!(set_enabled(get_hook(), false));
        let f13 = u32::from(VK_F13.0);

        let (down, up, refused) = with_main(|_| {
            let before = REFUSED.with(Cell::get);
            let down = call_keyboard_callback(f13, WM_KEYDOWN);
            let up = call_keyboard_callback(f13, WM_KEYUP);
            // SAFETY: `foreground_changed` reads none of its arguments, so
            // the null handles are never dereferenced or passed on. No hook
            // is installed and no message is pumped here.
            unsafe {
                foreground_changed(
                    HWINEVENTHOOK::default(),
                    EVENT_SYSTEM_FOREGROUND,
                    HWND::default(),
                    0,
                    0,
                    0,
                    0,
                );
            }
            (down, up, REFUSED.with(Cell::get) - before)
        })
        .expect("the main state is free");
        assert_ne!(down, LRESULT(1), "remapping off: the bound key-down passes");
        assert_ne!(up, LRESULT(1), "remapping off: its key-up passes");
        assert_eq!(
            refused, 0,
            "with remapping off neither callback asked for the main state"
        );
        call_desktop_switched();
        assert_eq!(
            take_pending_signals(),
            None,
            "with remapping off the desktop-switch callback notes nothing"
        );

        assert!(set_enabled(get_hook(), true));
        let refused = with_main(|_| {
            let before = REFUSED.with(Cell::get);
            let down = call_keyboard_callback(f13, WM_KEYDOWN);
            assert_ne!(down, LRESULT(1), "a refused key-down passes");
            REFUSED.with(Cell::get) - before
        })
        .expect("the main state is free");
        assert_eq!(
            refused, 1,
            "with remapping on the keyboard callback asks for the main state"
        );
    }

    /// Whether this thread's engine holds `vk`.
    fn holds(vk: VIRTUAL_KEY) -> bool {
        with_main(|main| main.engine.holds(vk)).expect("the main state is free")
    }

    #[test]
    fn the_daemons_own_injected_modifiers_pass_and_are_tracked() {
        // Roadmap item 2.5, cut D2: the daemon's own sentinel-tagged events
        // pass undecided, and the engine follows a modifier among them,
        // since Windows applies it. Nothing reads the live key state here.
        let _main = MainThread::new().expect("the main thread is set up");
        let hook = hook_with(
            Binding::new(KeyCombination::new(VK_F13), BindAction::DoNothing)
                .with_allow_extra_modifiers(true),
        );
        let sentinel = injected_sentinel();
        let lctrl = u32::from(VK_LCONTROL.0);

        assert_eq!(
            decide_event(&hook, message(WM_KEYDOWN), lctrl, sentinel),
            None,
            "the daemon's own key-down passes undecided"
        );
        assert!(holds(VK_LCONTROL), "and the engine holds the modifier");
        assert_eq!(
            decide_event(&hook, message(WM_KEYUP), lctrl, sentinel),
            None
        );
        assert!(!holds(VK_LCONTROL), "its injected key-up releases it");
        assert_eq!(
            decide_event(&hook, message(WM_KEYDOWN), u32::from(VK_A.0), sentinel),
            None
        );
        assert!(!holds(VK_A), "a key that is not a modifier is not followed");
    }

    /// Takes one `MAIN_WAKE` from this thread's own queue, if one is there.
    fn take_main_wake() -> bool {
        let mut msg = MSG::default();
        // SAFETY: `msg` is a local that outlives the call, which only
        // writes it and removes a MAIN_WAKE from this thread's own queue.
        unsafe { PeekMessageW(&mut msg, None, MAIN_WAKE, MAIN_WAKE, PM_REMOVE) }.as_bool()
    }

    #[test]
    fn a_foreground_change_queues_a_wake_for_the_drain() {
        // Roadmap item 2.5, cut D1: a foreground change moves the hiding
        // count, and the callback posts MAIN_WAKE outside the borrow, so the
        // main thread's drain reads the modifiers right after the current
        // message. The callback reads the process-wide hook's switch, hence
        // `GLOBAL_HOOK`; the wake goes to this thread's own queue.
        let _global = GLOBAL_HOOK.lock().unwrap_or_else(PoisonError::into_inner);
        let _main = MainThread::new().expect("the main thread is set up");
        let _on_at_end = RemappingOnAtEnd;
        while take_main_wake() {}
        call_foreground_changed();
        assert!(take_main_wake(), "a foreground change posts a wake");
        assert!(!take_main_wake(), "one wake");
    }

    /// Calls the extern foreground callback as the WinEvent dispatcher
    /// would, with no window.
    fn call_foreground_changed() {
        // SAFETY: `foreground_changed` hands the null window to the
        // foreground cache, which asks nothing about an invalid handle; the
        // other handle arguments are never read. No hook is installed.
        unsafe {
            foreground_changed(
                HWINEVENTHOOK::default(),
                EVENT_SYSTEM_FOREGROUND,
                HWND::default(),
                0,
                0,
                0,
                0,
            );
        }
    }

    #[test]
    fn a_desktop_switch_is_classified_by_where_input_is() {
        // Roadmap item 2.3 (cut D16): `UOI_IO` of this thread's desktop says
        // where keyboard input is after the switch.
        assert_eq!(
            desktop_switch_note(Ok(true)),
            DesktopSwitchNote::Signal(InputSignal::DesktopSwitchedBack)
        );
        assert_eq!(
            desktop_switch_note(Ok(false)),
            DesktopSwitchNote::Signal(InputSignal::DesktopSwitchedAway)
        );
        assert_eq!(
            desktop_switch_note(Err(E_ACCESSDENIED.into())),
            DesktopSwitchNote::Unknown(E_ACCESSDENIED)
        );
    }

    /// Calls the extern desktop-switch callback as the WinEvent dispatcher
    /// would.
    fn call_desktop_switched() {
        // SAFETY: `desktop_switched` reads none of its handle arguments, so
        // the null handles are never dereferenced or passed on. It asks only
        // where this thread's desktop's input is, which reads.
        unsafe {
            desktop_switched(
                HWINEVENTHOOK::default(),
                EVENT_SYSTEM_DESKTOPSWITCH,
                HWND::default(),
                0,
                0,
                0,
                0,
            );
        }
    }

    #[test]
    fn a_desktop_switch_notes_a_signal_only_while_remapping_is_on() {
        // The callback reads the process-wide hook's switch, hence
        // `GLOBAL_HOOK`. Which signal it notes depends on whether this
        // machine's desktop has input now: either direction, or unknown if
        // Windows refuses the question; all three are accepted.
        let _global = GLOBAL_HOOK.lock().unwrap_or_else(PoisonError::into_inner);
        let _main = MainThread::new().expect("the main thread is set up");
        let _on_at_end = RemappingOnAtEnd;

        call_desktop_switched();
        let pending = take_pending_signals().expect("a switch is noted");
        let signals: Vec<InputSignal> = pending.signals().collect();
        match (signals.as_slice(), pending.unknown()) {
            ([InputSignal::DesktopSwitchedBack], None)
            | ([InputSignal::DesktopSwitchedAway], None)
            | ([], Some(_)) => {}
            other => panic!("one note of a desktop switch, got {other:?}"),
        }

        assert!(set_enabled(get_hook(), false));
        call_desktop_switched();
        assert_eq!(take_pending_signals(), None, "remapping off: nothing noted");
    }

    #[test]
    fn remapping_off_keyboard_callback_returns_before_it_times_itself() {
        // The callback's own switch check is the fast gate: it returns before
        // the timing work. `decide_event` has a second check, so the refusal
        // count of the test above cannot tell the two apart; the gauge can,
        // because only the code after the first gate records it. Every test
        // that calls the callback holds `GLOBAL_HOOK` and nothing else writes
        // the gauge, so resetting it here and reading it back is race free.
        let _global = GLOBAL_HOOK.lock().unwrap_or_else(PoisonError::into_inner);
        let _main = MainThread::new().expect("the main thread is set up");
        let _on_at_end = RemappingOnAtEnd;
        get_hook().update_bindings(vec![
            Binding::new(KeyCombination::new(VK_F13), BindAction::DoNothing)
                .with_allow_extra_modifiers(true),
        ]);
        let f13 = u32::from(VK_F13.0);

        assert!(set_enabled(get_hook(), false));
        let _ = counters::COUNTERS.take();
        for _ in 0..100 {
            call_keyboard_callback(f13, WM_KEYDOWN);
            call_keyboard_callback(f13, WM_KEYUP);
        }
        assert_eq!(
            counters::COUNTERS.longest_callback(),
            Duration::ZERO,
            "with remapping off the callback passes the event before it times itself"
        );

        assert!(set_enabled(get_hook(), true));
        for _ in 0..100 {
            call_keyboard_callback(f13, WM_KEYDOWN);
            call_keyboard_callback(f13, WM_KEYUP);
        }
        assert!(
            counters::COUNTERS.longest_callback() > Duration::ZERO,
            "with remapping on the same calls are timed: the control"
        );
    }

    #[test]
    fn a_hold_runs_its_slow_action_on_the_executor_from_the_main_loop() {
        // Roadmap items 2.1 and 2.2: a Hold fires from the main loop's
        // gesture timer, which carries out the decision through the
        // process-wide hook, so the test holds `GLOBAL_HOOK`. Nothing is
        // installed or injected: no hook exists, and the OpenUrl goes to the
        // recording runner. A waiter ends the loop once the runner ran.
        let _global = GLOBAL_HOOK.lock().unwrap_or_else(PoisonError::into_inner);
        let main = MainThread::new().expect("the main thread is set up");
        let (tx, records) = mpsc::channel();
        let executor = Executor::start(FakeRunner::new(tx), QUEUE_CAPACITY, leaked_counters())
            .expect("the executor starts");
        get_hook().attach_executor(Some(executor.handle()));
        let executor = DetachAtEnd(Some(executor));
        get_hook().update_bindings(vec![
            Binding::new(
                KeyCombination::new(VK_F13),
                BindAction::OpenUrl("https://example.com".to_owned()),
            )
            .with_trigger(Trigger::Hold(1))
            .with_allow_extra_modifiers(true),
        ]);
        let f13 = u32::from(VK_F13.0);
        let handle = main.handle();
        let waiter = thread::spawn(move || {
            let record = records.recv_timeout(Duration::from_secs(2));
            let _ = handle.request_exit();
            record
        });

        assert_eq!(call_keyboard_callback(f13, WM_KEYDOWN), LRESULT(1));
        main.run(get_hook()).expect("the loop ends on WM_QUIT");
        let record = waiter
            .join()
            .expect("the waiter does not panic")
            .expect("the Hold fired within 2 s");
        assert_eq!(call_keyboard_callback(f13, WM_KEYUP), LRESULT(1));

        assert_eq!(record.text(), "open https://example.com");
        assert_eq!(record.name.as_deref(), Some("action-executor"));
        let thread = executor.0.as_ref().map(|executor| executor.thread().id());
        assert_eq!(Some(record.thread), thread);
    }

    /// The acceptance line of roadmap item 2.1: `rg "\.execute\(\)"
    /// src/hook` finds nothing, so no action runs through the old entry
    /// that ran every action on the hook thread. Every line of every file
    /// under `src/hook` counts, tests included; the call is assembled, so
    /// this test does not match itself.
    #[test]
    fn the_hook_path_names_no_execute_call() {
        let call = concat!(".exe", "cute()");
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let mut files: Vec<std::path::PathBuf> = std::fs::read_dir(root.join("src/hook"))
            .expect("list src/hook")
            .map(|entry| entry.expect("a folder entry").path())
            .filter(|path| path.extension().is_some_and(|extension| extension == "rs"))
            .collect();
        files.sort();
        assert!(files.len() >= 4, "the scan found the sources: {files:?}");

        let mut sites = Vec::new();
        for file in &files {
            let text = std::fs::read_to_string(file).expect("read a source file");
            let relative = file
                .strip_prefix(root)
                .expect("a file under the manifest folder")
                .to_string_lossy()
                .replace('\\', "/");
            for (index, line) in text.lines().enumerate() {
                if line.contains(call) {
                    sites.push(format!("{relative}:{}: {}", index + 1, line.trim()));
                }
            }
        }
        assert!(
            sites.is_empty(),
            "execute calls under src/hook:\n{}",
            sites.join("\n")
        );
    }

    /// Roadmap item 2.2, KS-33: no thread is started on the gesture path, so
    /// the thread count does not grow with the presses. The non-test lines
    /// of every file under `src/hook` but the IPC server and the config
    /// watcher (which start their own threads once, at startup), of every
    /// file under `src/engine`, and of the files the fast actions, the
    /// gesture timer and the foreground cache run in, name no way to start a
    /// thread. The folder `src/hook/watchdog` is not entered, on purpose: it
    /// starts the hook watchdog's thread once, at startup (roadmap item
    /// 2.4). The tokens are assembled, so this test does not match itself.
    #[test]
    fn the_gesture_path_starts_no_thread() {
        let tokens = [
            concat!("thread::", "spawn"),
            concat!("thread::", "Builder"),
            concat!("thread::", "scope"),
            concat!("use std::", "thread"),
        ];
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let mut files: Vec<std::path::PathBuf> = Vec::new();
        for folder in ["src/hook", "src/engine"] {
            for entry in std::fs::read_dir(root.join(folder)).expect("list a source folder") {
                let path = entry.expect("a folder entry").path();
                let starts_its_own = ["ipc_server.rs", "config_watcher.rs"]
                    .iter()
                    .any(|name| path.file_name().is_some_and(|file| file == *name));
                if path.extension().is_some_and(|extension| extension == "rs") && !starts_its_own {
                    files.push(path);
                }
            }
        }
        for file in [
            "src/core/windows_actions.rs",
            "src/system/system_function.rs",
            "src/platform/timers.rs",
            "src/platform/foreground.rs",
            "src/platform/desktop.rs",
            "src/platform/focus.rs",
            "src/platform/input.rs",
        ] {
            files.push(root.join(file));
        }
        files.sort();
        assert!(files.len() >= 15, "the scan found the sources: {files:?}");

        let mut sites = Vec::new();
        for file in &files {
            let text = std::fs::read_to_string(file).expect("read a source file");
            let relative = file
                .strip_prefix(root)
                .expect("a file under the manifest folder")
                .to_string_lossy()
                .replace('\\', "/");
            let code = code_lines(&text);
            let all: Vec<&str> = code.iter().map(String::as_str).collect();
            for (index, line) in production_lines(&all).iter().enumerate() {
                if tokens.iter().any(|token| line.contains(token)) {
                    sites.push(format!("{relative}:{}: {}", index + 1, line.trim()));
                }
            }
        }
        assert!(
            sites.is_empty(),
            "threads started on the gesture path:\n{}",
            sites.join("\n")
        );
    }

    /// Roadmap item 2.4 (cut D10, Q3): the hold of the keyboard callback for
    /// the watchdog's manual check exists only in debug builds. Its module is
    /// declared under `#[cfg(debug_assertions)]`, and so is every call of it
    /// in the callback and in `App::run`, so a release build, the elevated
    /// daemon, has no code for it.
    #[test]
    fn the_debug_hold_is_compiled_only_into_debug_builds() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let read =
            |file: &str| std::fs::read_to_string(root.join(file)).expect("read a source file");
        let cfg = "#[cfg(debug_assertions)]";

        let modules = read("src/hook/mod.rs");
        let lines: Vec<&str> = modules.lines().collect();
        let declared = lines
            .iter()
            .position(|line| line.trim().ends_with("mod debug_hold;"))
            .expect("src/hook/mod.rs declares debug_hold");
        assert!(
            declared > 0 && lines[declared - 1].trim() == cfg,
            "the line before `mod debug_hold;` is {cfg}"
        );

        let mut report = Vec::new();
        for file in ["src/hook/keyboard_hook_callback.rs", "src/core/app.rs"] {
            let text = read(file);
            let code = code_lines(&text);
            let all: Vec<&str> = code.iter().map(String::as_str).collect();
            let lines = production_lines(&all);
            let mut calls = 0;
            for (index, line) in lines.iter().enumerate() {
                if !line.contains("debug_hold::") {
                    continue;
                }
                calls += 1;
                if index == 0 || lines[index - 1].trim() != cfg {
                    report.push(format!("{file}:{}: {}", index + 1, line.trim()));
                }
            }
            if calls == 0 {
                report.push(format!("no call site of debug_hold:: in {file}"));
            }
        }
        assert!(report.is_empty(), "{}", report.join("\n"));
    }

    /// How many bindings a callback walks to be slower than the 100 us
    /// budget of roadmap item 3.5. Every one of them is a combo of two
    /// keys that the pressed key is not, so the walk compares a key each
    /// and asks Windows for no key state.
    const SLOW_BINDINGS: usize = 100_000;

    /// `count` combos that no pressed key matches, so that a callback over
    /// them spends its time in the engine's walk.
    fn slow_bindings(count: usize) -> Vec<Binding> {
        (0..count)
            .map(|_| {
                Binding::new(
                    KeyCombination::from_keys([VK_F13, VK_F14]),
                    BindAction::DoNothing,
                )
                .with_allow_extra_modifiers(true)
            })
            .collect()
    }

    /// Clears the process-wide hook's bindings when dropped, also on
    /// unwind, so that a failed test leaves no long list behind.
    struct NoBindingsAtEnd;

    impl Drop for NoBindingsAtEnd {
        fn drop(&mut self) {
            get_hook().update_bindings(Vec::new());
        }
    }

    #[test]
    fn an_over_budget_callback_is_counted_by_whether_it_ran_an_action() {
        // Roadmap item 3.5: the two counters split the over-budget
        // callbacks by whether the callback ran an action on its own
        // thread. A count in `callback_over_budget` is a slow decision
        // path, a count in `callback_over_budget_with_action` a slow
        // action. The callback reads the process-wide hook, hence
        // `GLOBAL_HOOK`: every test that calls the callback holds it, so
        // the two counts below are this test's own.
        let _global = GLOBAL_HOOK.lock().unwrap_or_else(PoisonError::into_inner);
        let _main = MainThread::new().expect("the main thread is set up");
        let _on_at_end = RemappingOnAtEnd;
        let _no_bindings = NoBindingsAtEnd;
        let a = u32::from(VK_A.0);

        // The A key is unbound: the callback decides nothing and runs no
        // action.
        get_hook().update_bindings(slow_bindings(SLOW_BINDINGS));
        let over_before = counters::COUNTERS.get(Counter::CallbackOverBudget);
        let with_before = counters::COUNTERS.get(Counter::CallbackOverBudgetWithAction);
        let begun = Instant::now();
        call_keyboard_callback(a, WM_KEYDOWN);
        let ran = begun.elapsed();
        assert!(
            ran >= counters::CALLBACK_BUDGET,
            "the callback must be over the budget for this test to mean anything: {ran:?}"
        );
        // The key-up, so that the next key-down is a press and not a repeat.
        call_keyboard_callback(a, WM_KEYUP);
        assert!(
            counters::COUNTERS.get(Counter::CallbackOverBudget) > over_before,
            "a callback that ran no action is counted in callback_over_budget"
        );
        assert_eq!(
            counters::COUNTERS.get(Counter::CallbackOverBudgetWithAction),
            with_before,
            "a callback that ran no action is not counted in callback_over_budget_with_action"
        );

        // The A key is bound to a fast action, which the callback runs on
        // its own thread.
        let mut bindings = slow_bindings(SLOW_BINDINGS);
        bindings.push(
            Binding::new(KeyCombination::new(VK_A), BindAction::DoNothing)
                .with_allow_extra_modifiers(true),
        );
        get_hook().update_bindings(bindings);
        let over_before = counters::COUNTERS.get(Counter::CallbackOverBudget);
        let with_before = counters::COUNTERS.get(Counter::CallbackOverBudgetWithAction);
        let begun = Instant::now();
        call_keyboard_callback(a, WM_KEYDOWN);
        let ran = begun.elapsed();
        assert!(
            ran >= counters::CALLBACK_BUDGET,
            "the callback must be over the budget for this test to mean anything: {ran:?}"
        );
        call_keyboard_callback(a, WM_KEYUP);
        assert!(
            counters::COUNTERS.get(Counter::CallbackOverBudgetWithAction) > with_before,
            "a callback that ran an action is counted in callback_over_budget_with_action"
        );
        assert_eq!(
            counters::COUNTERS.get(Counter::CallbackOverBudget),
            over_before,
            "a callback that ran an action is not counted in callback_over_budget"
        );

        // A callback inside the budget is not counted at all: the counter
        // is for the callbacks that passed it, and the hook path pays
        // one atomic RMW only for those. A callback the OS preempted is
        // over the budget for real, so the check is made only for a
        // callback that stayed inside it; on a loaded machine the first
        // attempt can be preempted, and the next one decides.
        get_hook().update_bindings(Vec::new());
        let mut inside = false;
        for _ in 0..3 {
            let over_before = counters::COUNTERS.get(Counter::CallbackOverBudget);
            let with_before = counters::COUNTERS.get(Counter::CallbackOverBudgetWithAction);
            let begun = Instant::now();
            call_keyboard_callback(a, WM_KEYDOWN);
            let ran = begun.elapsed();
            call_keyboard_callback(a, WM_KEYUP);
            if ran >= counters::CALLBACK_BUDGET {
                continue;
            }
            assert_eq!(
                counters::COUNTERS.get(Counter::CallbackOverBudget),
                over_before,
                "a callback inside the budget is not counted in callback_over_budget"
            );
            assert_eq!(
                counters::COUNTERS.get(Counter::CallbackOverBudgetWithAction),
                with_before,
                "a callback inside the budget is not counted in callback_over_budget_with_action"
            );
            inside = true;
            break;
        }
        assert!(inside, "no callback inside the budget in three tries");
    }
}
