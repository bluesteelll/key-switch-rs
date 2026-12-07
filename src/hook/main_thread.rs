//! The daemon's main thread (roadmap item 2.2, KS-11, KS-25, KS-33): the
//! thread that installs the hooks and pumps their messages also owns the
//! engine and every gesture timer, and serves `swch on` and `swch off` and
//! config reloads (roadmap item 2.3).
//!
//! # State
//!
//! The engine, the gesture timers and the foreground cache of `when:`
//! (`platform::foreground`, roadmap item 2.3) live in this thread's
//! [`MainState`], a thread-local that only [`with_main`] reaches. Every caller of the engine
//! runs on this thread: the keyboard and foreground hook callbacks, which
//! Windows dispatches inside this thread's message calls, and the loop's
//! timer drain and requests. So no lock guards the engine, and none can be
//! held across a callback or inverted by a thread priority. `with_main`
//! borrows the state with `try_borrow_mut`: a callback that runs while the
//! state is borrowed is refused and its event passes, so a re-entered
//! callback neither panics nor hangs the keyboard. Under the borrow only
//! the engine decides, the gesture timer is set (`SetWaitableTimer`), the
//! foreground cache reads a process name (in the foreground callback), a
//! title condition reads a title of another process's window and the
//! drain reads the modifiers' key state (`GetAsyncKeyState`, roadmap item
//! 2.5); no action runs, nothing is injected or submitted and no message is
//! pumped or sent.
//!
//! # The loop
//!
//! [`MainThread::run`] waits for its gesture timer and its messages at once,
//! in the shape of the action executor's loop (roadmap item 2.1):
//!
//! 1. Drain, until a whole pass finds nothing: the requests (`swch on` and
//!    `off`, a config reload, a reinstall of the keyboard hook that the hook
//!    watchdog asks for), then the input signals noted since the last
//!    pass (keyboard input left this desktop or came back), then every
//!    gesture timer whose due time has passed by the clock, each decided
//!    under the borrow and carried out after it. Last, the modifiers are
//!    read from the OS key state if something could have hidden a key
//!    event since the last read (`Engine::resync_if_due`, roadmap item
//!    2.5): a foreground change, a reset, input coming back to this
//!    desktop, or a note of hidden input. No key event pays for that read.
//! 2. Plan: drop the timers no entry waits for, then set the wake for the
//!    earliest one left unless it is set for it already, or cancel it.
//! 3. Wait: `MsgWaitForMultipleObjectsEx` on the gesture timer, for any
//!    message (`QS_ALLINPUT`, which has `QS_SENDMESSAGE`), also one already
//!    seen but not removed (`MWMO_INPUTAVAILABLE`).
//! 4. Pump: `PeekMessageW` until the queue is empty, a `MAIN_WAKE` comes (a
//!    request or a noted input signal waits: back to 1) or `WM_QUIT` (the
//!    loop ends).
//!
//! The hook callbacks run inside those `PeekMessageW` calls. Windows calls a
//! low-level hook by sending a message to the thread that installed it, a
//! sent message wakes the wait, and `PeekMessageW` dispatches sent messages
//! before it looks at posted ones, so nothing stands between a key event and
//! its callback. A callback that asks for a timer sets the wake itself
//! ([`GestureTimers`] as a [`Scheduler`]), so the wait always holds the
//! earliest deadline, whatever ran inside it. The clock decides: an early,
//! late or stale signal costs one drain.
//!
//! The gesture timer is a high-resolution waitable timer
//! (`platform::timers`), so a deadline is met within about a millisecond,
//! not on the 15.6 ms tick of the system clock.
//!
//! # The reinstall
//!
//! The hook watchdog (`hook::watchdog`, roadmap item 2.4) runs on a thread
//! of its own and asks this thread, through the request queue, to reinstall
//! the keyboard hook when keys arrive and the keyboard callback stays
//! silent: Windows removes a hook whose callback ran past
//! `LowLevelHooksTimeout` (KS-08), and only the thread that installed the
//! hook may install it again (KS-01). The drain first dispatches the hook
//! calls that wait for this thread, then reinstalls only if the heartbeat
//! has not moved since the watchdog read it, so a busy main thread whose
//! hook answers once it is free changes nothing. A reinstall resets the
//! engine as `swch on` does and keeps the running macros.

use std::cell::{Cell, RefCell};
use std::marker::PhantomData;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, SyncSender, TrySendError};
use std::time::{Duration, Instant, SystemTime};

use windows::Win32::{
    Foundation::{E_UNEXPECTED, HWND, LPARAM, WAIT_FAILED, WAIT_OBJECT_0, WPARAM},
    System::{
        SystemInformation::GetTickCount,
        Threading::{GetCurrentThreadId, INFINITE},
    },
    UI::WindowsAndMessaging::*,
};
use windows::core::{Error, HRESULT};

use crate::data::binding::Binding;
use crate::engine::{
    Decision, Engine, InputSignal, ResetReason, Scheduler, TimerQueue, TimerRequest, TimerToken,
};
use crate::hook::config_watcher::ApplyReload;
use crate::hook::health::{ReinstallOutcome, ReinstallRequest};
use crate::hook::keyboard_hook::{KeyboardHook, Reinstalled};
use crate::hook::keyboard_hook_callback::{HookEnv, carry_out, event_age_ms};
use crate::logging::counters::{self, Counter};
use crate::platform::foreground::ForegroundCache;
use crate::platform::message_loop::{self, Pumped};
use crate::platform::timers::WaitableTimer;

/// The thread message that wakes the loop for a request.
pub(crate) const MAIN_WAKE: u32 = WM_APP + 1;

/// How long `swch on` and `off` wait for the main thread's answer. Below the
/// `swch` client's 5 s reply deadline, so the client gets this reason.
pub(crate) const REPLY_TIMEOUT: Duration = Duration::from_secs(2);

/// How many requests wait for the main thread before the next is refused.
const REQUEST_CAPACITY: usize = 8;

thread_local! {
    /// The main state of this thread, if it is the daemon's main thread.
    static MAIN: RefCell<Option<MainState>> = const { RefCell::new(None) };

    /// The input signals noted on this thread since the last drain
    /// (roadmap item 2.3). A `Cell` of plain data: the control window's
    /// procedure and the desktop-switch callback note one, which needs no
    /// borrow, whatever message call they run in.
    static PENDING_SIGNALS: Cell<PendingSignals> = const { Cell::new(PendingSignals::NONE) };

    /// How many times something on this thread noticed that a key event
    /// may have gone past the hook (roadmap item 2.5): a callback that
    /// `with_main` refused, a desktop switch to where Windows would not say.
    /// The drain hands the count to the engine, whose next read of the
    /// modifiers a change makes due. A `Cell` like `PENDING_SIGNALS`, which
    /// needs no borrow.
    static HIDDEN_INPUT: Cell<u64> = const { Cell::new(0) };
}

/// Notes on this thread that a key event may have gone past the hook, so
/// that the main thread's next drain reads the modifiers from Windows
/// (roadmap item 2.5). Main thread only; a TLS add and no post, and nothing
/// here may panic: it runs in the hook callbacks.
pub(crate) fn note_hidden_input() {
    let _ = HIDDEN_INPUT.try_with(|notes| notes.set(notes.get().wrapping_add(1)));
}

/// How many times [`note_hidden_input`] ran on this thread; 0 on a thread
/// whose TLS is gone.
pub(crate) fn hidden_input_notes() -> u64 {
    HIDDEN_INPUT.try_with(Cell::get).unwrap_or(0)
}

/// A keyboard callback that ends this long after its key event, or a main
/// thread this long away from its messages, may have let Windows time out
/// a hook call and apply a key event without the daemon (roadmap item
/// 2.5). Two ticks of the system clock, which `GetTickCount` counts "in
/// the range of 10 milliseconds to 16 milliseconds" (Microsoft Learn), so a
/// prompt event never counts; a stall of about 34 ms or more always does.
pub(crate) const HOOK_LATE_MS: u32 = 17;

/// [`HOOK_LATE_MS`] for a run time measured with `Instant`.
pub(crate) const HOOK_LATE: Duration = Duration::from_millis(HOOK_LATE_MS as u64);

/// The milliseconds since the system started (`GetTickCount`), the clock
/// that `KBDLLHOOKSTRUCT.time` stamps a key event on, as Microsoft
/// documents it for `GetMessageTime` (roadmap item 2.5; that both read the
/// same counter is not stated, and manual check M8 settles it). A
/// user-mode read; it wraps after 49.7 days.
pub(crate) fn tick_count() -> u32 {
    // SAFETY: GetTickCount takes no arguments, reads no memory of ours and
    // cannot fail.
    unsafe { GetTickCount() }
}

/// A callback or a stretch of the main loop ran late (E4, E5): notes hidden
/// input for the next drain and counts `hook_late`. No `log::`, no post:
/// it runs in the keyboard callback.
pub(crate) fn note_late() {
    note_hidden_input();
    counters::bump(Counter::HookLate);
}

/// Whether the main thread, awake from tick `since_ms` to tick `now_ms`
/// without waiting for messages, stayed away from them for
/// [`HOOK_LATE_MS`] or more (E5, roadmap item 2.5): Windows may have timed
/// out a hook call meanwhile. If so it notes that for the next drain and
/// counts `hook_late`.
fn note_if_awake_too_long(since_ms: u32, now_ms: u32) -> bool {
    let late = event_age_ms(now_ms, since_ms) >= HOOK_LATE_MS;
    if late {
        note_late();
    }
    late
}

/// The input signals that wait for the drain (roadmap item 2.3): one flag
/// per [`InputSignal`], so that a signal noted twice before a drain is
/// logged and acted on once, and the error of a desktop switch whose
/// destination could not be told.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct PendingSignals {
    /// Indexed by the position of the signal in [`InputSignal::ALL`].
    seen: [bool; 4],
    unknown: Option<HRESULT>,
}

impl PendingSignals {
    const NONE: PendingSignals = PendingSignals {
        seen: [false; 4],
        unknown: None,
    };

    /// The signals noted, in [`InputSignal::ALL`] order.
    pub(crate) fn signals(self) -> impl Iterator<Item = InputSignal> {
        InputSignal::ALL
            .into_iter()
            .zip(self.seen)
            .filter_map(|(signal, seen)| seen.then_some(signal))
    }

    /// The error of a desktop switch whose destination could not be told.
    pub(crate) fn unknown(self) -> Option<HRESULT> {
        self.unknown
    }
}

/// Notes `signal` for the next drain of this thread's main loop and wakes
/// the loop. Main thread only: called from the control window's procedure
/// and the desktop-switch callback, which may run inside any message call,
/// so it only sets a flag and posts a wake, never resets anything here.
pub(crate) fn note_input_signal(signal: InputSignal) {
    // `ALL` lists every signal, so the position is always found; nothing
    // here may panic inside a window procedure.
    let Some(index) = InputSignal::ALL.iter().position(|&known| known == signal) else {
        return;
    };
    let _ = PENDING_SIGNALS.try_with(|pending| {
        let mut noted = pending.get();
        noted.seen[index] = true;
        pending.set(noted);
    });
    wake_this_thread();
}

/// Notes a desktop switch whose destination Windows would not tell
/// (`error`), for the next drain, which logs it and resets nothing. Input
/// may have been on another desktop meanwhile, so the drain also reads the
/// modifiers again (roadmap item 2.5).
pub(crate) fn note_unknown_desktop_switch(error: HRESULT) {
    let _ = PENDING_SIGNALS.try_with(|pending| {
        let mut noted = pending.get();
        noted.unknown = Some(error);
        pending.set(noted);
    });
    note_hidden_input();
    wake_this_thread();
}

/// The signals noted since the last call, if any, which it clears.
pub(crate) fn take_pending_signals() -> Option<PendingSignals> {
    PENDING_SIGNALS
        .try_with(|pending| pending.replace(PendingSignals::NONE))
        .ok()
        .filter(|noted| *noted != PendingSignals::NONE)
}

/// Posts `MAIN_WAKE` to the calling thread, so that a wait that a noted
/// signal came in returns to the drain. A post that fails loses no signal:
/// the drain also runs when `pump` empties the queue.
pub(crate) fn wake_this_thread() {
    // SAFETY: GetCurrentThreadId takes no arguments; PostThreadMessageW
    // takes the thread id and the message by value, reads no memory of ours
    // and returns without waiting; MAIN_WAKE carries no pointer.
    let _ = unsafe { PostThreadMessageW(GetCurrentThreadId(), MAIN_WAKE, WPARAM(0), LPARAM(0)) };
}

#[cfg(test)]
thread_local! {
    /// How many calls `with_main` refused on this thread because the state
    /// was borrowed.
    pub(crate) static REFUSED: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

/// What the main thread owns: the engine and its gesture timers.
pub(crate) struct MainState {
    pub(super) engine: Engine,
    pub(super) timers: GestureTimers,
    /// The foreground window's executable name for `when:`, filled from the
    /// foreground hook and never in the keyboard callback (roadmap item 2.3).
    pub(super) foreground: ForegroundCache,
}

/// Runs `f` on this thread's main state and returns what it returns.
///
/// `None`, without running `f`, if this thread has no main state, or if the
/// state is borrowed already: a callback re-entered under the borrow then
/// passes its event, and nothing panics or waits. Such a refusal is counted
/// in `main_state_refused` (roadmap item 2.4) and noted as hidden input,
/// since the engine did not see that event (roadmap item 2.5); a thread
/// without a main state is no refusal. `f` must only decide, reset, set the
/// gesture timer or read the key state (see the module docs).
pub(crate) fn with_main<R>(f: impl FnOnce(&mut MainState) -> R) -> Option<R> {
    MAIN.try_with(|main| {
        let Ok(mut state) = main.try_borrow_mut() else {
            // Counted, never logged: this runs in the hook callback.
            counters::bump(Counter::MainStateRefused);
            note_hidden_input();
            #[cfg(test)]
            REFUSED.with(|refused| refused.set(refused.get() + 1));
            return None;
        };
        state.as_mut().map(f)
    })
    .ok()
    .flatten()
}

impl MainState {
    /// Turns remapping on or off (`swch on`, `swch off`; KS-31) and returns
    /// whether the switch changed. On the main thread, between callbacks:
    /// an event is decided either before the flip with the old state or
    /// after it with the reset one. A real change resets the transient
    /// state ([`reset_transient_state`](Self::reset_transient_state)). A
    /// change that is no change resets nothing: it would drop the gestures
    /// pending right now.
    pub(crate) fn set_enabled(&mut self, hook: &KeyboardHook, enabled: bool) -> bool {
        if !hook.switch_enabled(enabled, self) {
            return false;
        }
        self.reset_transient_state(hook, ResetReason::RemappingSwitched);
        true
    }

    /// Drops every pending gesture, chord, sequence and owed mask, starts a
    /// new timer generation and drops the timers it made stale, takes the
    /// held keys as `reason` says ([`Engine::reset`]), and stops every macro
    /// running and every slow action still queued (roadmap items 2.1 and
    /// 2.3). On the main thread, between two events.
    pub(crate) fn reset_transient_state(&mut self, hook: &KeyboardHook, reason: ResetReason) {
        self.reset_engine(reason);
        hook.cancel_actions();
    }

    /// Makes `bindings` the live list and resets the engine with it, on the
    /// main thread, between two events (roadmap item 2.3, KS-31): no key
    /// event is decided with the new list and a gesture of the old one.
    /// `update_bindings` sorts the list, stores it and stops the macros of
    /// the old list, so the reset here only resets the engine.
    pub(crate) fn reload(&mut self, hook: &KeyboardHook, bindings: Vec<Binding>) {
        hook.update_bindings(bindings);
        self.reset_engine(ResetReason::Reloaded);
    }

    /// The engine half of [`reset_transient_state`](Self::reset_transient_state).
    fn reset_engine(&mut self, reason: ResetReason) {
        // The foreground hook reports nothing while remapping is off, so a
        // window that took the foreground meanwhile is read here.
        if reason == ResetReason::RemappingSwitched {
            self.foreground.resync();
        }
        self.engine.reset(&HookEnv::new(&self.foreground), reason);
        let engine = &self.engine;
        self.timers.retain(&|token| engine.is_live(token));
    }

    /// `window` took the foreground (`EVENT_SYSTEM_FOREGROUND`): the cache
    /// reads its executable once, here and not in the keyboard callback,
    /// and the engine's hiding count moves, so the drain reads the
    /// modifiers (roadmap item 2.5).
    pub(crate) fn foreground_changed(&mut self, window: HWND) {
        self.foreground.window_changed(window);
        self.engine.on_foreground_changed();
    }

    /// Keyboard input came back to this desktop: the window that has the
    /// foreground now is read again, since the foreground hook may have
    /// reported nothing meanwhile, and the next drain reads the modifiers
    /// (roadmap item 2.5). Nothing is reset (ruling R2).
    pub(crate) fn input_returned(&mut self) {
        self.foreground.resync();
        self.engine.input_returned();
    }

    /// The drain's read of the modifiers from the OS key state (roadmap
    /// item 2.5), if something could have hidden a key event since the last
    /// one: the engine decides from its hiding count, this thread's notes
    /// and the hook watchdog's (`HealthState::unseen_input`). Nothing while
    /// remapping is off: the reset of `swch on` reads every key. Only
    /// `GetAsyncKeyState` runs under the borrow. Returns whether the OS was
    /// asked.
    pub(crate) fn resync_if_due(&mut self, hook: &KeyboardHook) -> bool {
        if !hook.is_enabled() {
            return false;
        }
        let notes = hidden_input_notes().wrapping_add(hook.health().unseen_input());
        self.engine
            .resync_if_due(&HookEnv::new(&self.foreground), notes)
    }

    /// The keyboard hook was reinstalled (roadmap item 2.4): the engine is
    /// reset with the held keys read from the OS, which saw every key event
    /// while the hook was gone. No macro is stopped: a macro's keys carry the
    /// sentinel and pass whatever the hook's state, and nobody asked to stop
    /// it. The foreground cache stays: the foreground hook was not affected.
    pub(crate) fn hook_reinstalled(&mut self) {
        self.reset_engine(ResetReason::HookReinstalled);
    }
}

/// The main thread's gesture timers: the queue of every timer the engine
/// asked for, and one waitable timer set for the earliest.
pub(crate) struct GestureTimers {
    pub(super) queue: TimerQueue,
    wake: WaitableTimer,
    /// The due time the waitable timer is set for, until it signals or is
    /// cancelled.
    armed: Option<Instant>,
}

/// What [`GestureTimers::plan_wake`] did.
enum Wake {
    /// The wake is set for the earliest timer, or no timer is queued.
    Wait,
    /// The earliest timer is due: drain without waiting.
    Due,
    /// The waitable timer could not be set: every queued timer was
    /// forgotten, and `dropped` Holds with them.
    Failed { error: Error, dropped: usize },
}

/// What to do with the gesture timer, decided without a Win32 call.
#[derive(Debug, PartialEq, Eq)]
enum Plan {
    Cancel,
    Due,
    Keep,
    Arm { after: Duration, at: Instant },
}

/// The plan for a timer set for `armed` when the earliest queued deadline is
/// `next`. A timer set for that deadline stands: its signal is not a
/// message, so nothing that ran on this thread since can have taken it.
fn plan(armed: Option<Instant>, next: Option<Instant>, now: Instant) -> Plan {
    match next {
        None => Plan::Cancel,
        Some(at) if at <= now => Plan::Due,
        Some(at) if armed == Some(at) => Plan::Keep,
        Some(at) => Plan::Arm {
            after: at.duration_since(now),
            at,
        },
    }
}

impl GestureTimers {
    pub(crate) fn new() -> windows::core::Result<Self> {
        Ok(Self {
            queue: TimerQueue::new(),
            wake: WaitableTimer::new()?,
            armed: None,
        })
    }

    /// The wait took the timer's signal: it is set for nothing now.
    fn fired(&mut self) {
        self.armed = None;
    }

    fn cancel(&mut self) {
        if self.armed.take().is_some() {
            // A timer that fails to stop signals once more, and the loop
            // takes that for a wake.
            let _ = self.wake.cancel();
        }
    }

    /// Step 2 of the loop: drops the timers no entry of `engine` waits for
    /// and sets the wake for the earliest one left. If the waitable timer
    /// cannot be set, every queued timer is forgotten, so that no Hold waits
    /// for a wake that never comes.
    fn plan_wake(&mut self, engine: &mut Engine, now: Instant) -> Wake {
        let live = &*engine;
        self.queue.retain(&|token| live.is_live(token));
        match plan(self.armed, self.queue.next_due(), now) {
            Plan::Cancel => {
                self.cancel();
                Wake::Wait
            }
            Plan::Due => Wake::Due,
            Plan::Keep => Wake::Wait,
            Plan::Arm { after, at } => {
                // Setting the timer replaces the due time it had.
                self.armed = None;
                match self.wake.set(after) {
                    Ok(()) => {
                        self.armed = Some(at);
                        Wake::Wait
                    }
                    Err(error) => {
                        let lost = RefCell::new(Vec::new());
                        self.queue.retain(&|token| {
                            lost.borrow_mut().push(token);
                            false
                        });
                        let dropped = lost
                            .into_inner()
                            .into_iter()
                            .filter(|token| engine.forget_timer(*token))
                            .count();
                        Wake::Failed { error, dropped }
                    }
                }
            }
        }
    }
}

impl Scheduler for GestureTimers {
    /// Queues `request` and, if it is due before the deadline the wake is set
    /// for, sets the wake for it. Runs in the hook callback, under the
    /// borrow: one `SetWaitableTimer` at most, no allocation while the
    /// queue has room. False, with `request` taken out again, if the timer
    /// could not be set.
    fn start(&mut self, request: TimerRequest) -> bool {
        self.queue.start(request);
        if self.armed.is_none_or(|armed| request.due < armed) {
            let after = request.due.saturating_duration_since(Instant::now());
            if self.wake.set(after).is_err() {
                let token = request.token;
                self.queue.retain(&|queued| queued != token);
                // A failed set leaves the timer set for no deadline the loop
                // can name, so the next plan sets it again for the earliest
                // one left instead of keeping it.
                self.armed = None;
                return false;
            }
            self.armed = Some(request.due);
        }
        true
    }

    fn retain(&mut self, live: &dyn Fn(TimerToken) -> bool) {
        self.queue.retain(live);
    }
}

/// A request to the main thread.
enum Request {
    /// `swch on` or `swch off`; the answer is whether the switch changed.
    SetEnabled {
        enabled: bool,
        reply: SyncSender<bool>,
    },
    /// A config reload from the watcher thread: the new list, swapped in
    /// together with an engine reset (roadmap item 2.3).
    Reload {
        bindings: Vec<Binding>,
        reply: SyncSender<()>,
    },
    /// The hook watchdog saw keys arrive while the keyboard callback stayed
    /// silent (roadmap item 2.4): reinstall the keyboard hook if it is still
    /// silent, and answer what was done.
    ReinstallHook {
        request: ReinstallRequest,
        reply: SyncSender<ReinstallOutcome>,
    },
}

/// Why a request to the main thread got no answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum MainThreadError {
    /// The main thread did not answer within [`REPLY_TIMEOUT`]. The request
    /// stays queued and is carried out when the main thread reaches it.
    NoAnswer,
    /// The main loop has ended, or is ending.
    ShuttingDown,
    /// Too many requests wait already.
    Busy,
}

impl std::fmt::Display for MainThreadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            MainThreadError::NoAnswer => "the daemon's main thread did not answer within 2 s",
            MainThreadError::ShuttingDown => "the daemon is shutting down",
            MainThreadError::Busy => "the daemon is busy; try again",
        })
    }
}

impl std::error::Error for MainThreadError {}

impl ApplyReload for MainThreadHandle {
    fn apply(&self, bindings: Vec<Binding>) -> Result<(), MainThreadError> {
        self.reload(bindings)
    }
}

/// How another thread reaches the main thread: the IPC connection workers,
/// and a test's helper thread.
#[derive(Clone)]
pub(crate) struct MainThreadHandle {
    thread_id: u32,
    requests: SyncSender<Request>,
}

impl MainThreadHandle {
    /// Asks the main thread to turn remapping on or off and waits up to
    /// [`REPLY_TIMEOUT`] for its answer: whether the switch changed.
    pub(crate) fn set_enabled(&self, enabled: bool) -> Result<bool, MainThreadError> {
        Self::answer(self.send(|reply| Request::SetEnabled { enabled, reply })?)
    }

    /// Asks the main thread to make `bindings` the live list, with the
    /// engine reset that goes with it (`MainState::reload`), and waits up
    /// to [`REPLY_TIMEOUT`] for it. On `NoAnswer` the reload stays queued
    /// and goes live when the main thread reaches it.
    pub(crate) fn reload(&self, bindings: Vec<Binding>) -> Result<(), MainThreadError> {
        Self::answer(self.send(|reply| Request::Reload { bindings, reply })?)
    }

    /// Asks the main thread to reinstall the keyboard hook if it is still
    /// silent, without waiting: the answer comes on the receiver once the
    /// main thread reaches the request, which the watchdog polls.
    pub(crate) fn request_reinstall(
        &self,
        request: ReinstallRequest,
    ) -> Result<Receiver<ReinstallOutcome>, MainThreadError> {
        self.send(|reply| Request::ReinstallHook { request, reply })
    }

    /// Queues a request for the main thread and wakes it. A full queue is
    /// `Busy`; a queue whose receiver is gone is `ShuttingDown`.
    fn send<T>(
        &self,
        request: impl FnOnce(SyncSender<T>) -> Request,
    ) -> Result<Receiver<T>, MainThreadError> {
        let (reply, answer) = mpsc::sync_channel(1);
        match self.requests.try_send(request(reply)) {
            Ok(()) => {}
            Err(TrySendError::Full(_)) => return Err(MainThreadError::Busy),
            Err(TrySendError::Disconnected(_)) => return Err(MainThreadError::ShuttingDown),
        }
        self.wake();
        Ok(answer)
    }

    /// Waits up to [`REPLY_TIMEOUT`] for the answer of a request made by
    /// [`MainThreadHandle::send`].
    fn answer<T>(answer: Receiver<T>) -> Result<T, MainThreadError> {
        answer
            .recv_timeout(REPLY_TIMEOUT)
            .map_err(|error| match error {
                RecvTimeoutError::Timeout => MainThreadError::NoAnswer,
                RecvTimeoutError::Disconnected => MainThreadError::ShuttingDown,
            })
    }
    /// Ends the main loop: posts `WM_QUIT` to the main thread, which then
    /// removes the hooks itself.
    pub(crate) fn request_exit(&self) -> windows::core::Result<()> {
        // SAFETY: PostThreadMessageW takes the thread id and the message by
        // value and reads no memory of ours; WM_QUIT carries no pointer in
        // its parameters. A thread id that is no longer valid only makes the
        // call fail, and that error is returned.
        unsafe { PostThreadMessageW(self.thread_id, WM_QUIT, WPARAM(0), LPARAM(0)) }
    }

    /// Wakes the main thread for a note of hidden input that the hook
    /// watchdog made (roadmap item 2.5): its drain then reads the
    /// modifiers. A lost wake loses no note: the next drain sums it.
    pub(crate) fn wake_for_hidden_input(&self) {
        self.wake();
    }

    /// Posted after the request it announces, so that a drain that missed
    /// it is followed by this wake. A lost wake loses no request: it waits
    /// in the queue until the loop's next wake of any kind.
    fn wake(&self) {
        // SAFETY: PostThreadMessageW takes the thread id and the message by
        // value, reads no memory of ours and returns without waiting;
        // MAIN_WAKE carries no pointer. An id that is no longer valid only
        // makes the call fail.
        let _ = unsafe { PostThreadMessageW(self.thread_id, MAIN_WAKE, WPARAM(0), LPARAM(0)) };
    }

    /// A handle with no main thread behind it, as one whose main thread has
    /// ended: every request fails at once.
    #[cfg(test)]
    pub(crate) fn without_a_thread() -> Self {
        let (requests, _) = mpsc::sync_channel(1);
        Self {
            thread_id: 0,
            requests,
        }
    }
}

/// The calling thread as the daemon's main thread: its [`MainState`] and its
/// requests. Dropping it removes the state, after which every callback on
/// this thread passes its event, and closes the request queue, after which
/// every request fails at once. Not `Send`: the state belongs to the thread
/// that made it.
pub(crate) struct MainThread {
    requests: Receiver<Request>,
    handle: MainThreadHandle,
    _thread_bound: PhantomData<*const ()>,
}

impl MainThread {
    /// Makes the calling thread the main thread: creates its message queue,
    /// its gesture timer and its engine. An error if the timer cannot be
    /// made, or if this thread is a main thread already.
    pub(crate) fn new() -> windows::core::Result<Self> {
        let timers = GestureTimers::new()?;
        if !timers.wake.is_high_resolution() {
            log::warn!(
                "gesture timers wake on the 15.6 ms system tick: no high-resolution timer before Windows 10 version 1803"
            );
        }
        let state = MainState {
            engine: Engine::new(),
            timers,
            foreground: ForegroundCache::new(),
        };
        // The scan table is filled before the `installed` check, so that a
        // `new()` which fails on that check still leaves every record with
        // its scan code (cut D6, K1-M11).
        crate::platform::input::init_scan_table();
        let installed = MAIN.with(|main| match main.try_borrow_mut() {
            Ok(mut slot) if slot.is_none() => {
                *slot = Some(state);
                true
            }
            _ => false,
        });
        if !installed {
            return Err(Error::new(
                E_UNEXPECTED,
                "this thread is the daemon's main thread already",
            ));
        }
        // A signal noted on this thread before it was a main thread is no
        // signal for this loop.
        let _ = take_pending_signals();
        let mut msg = MSG::default();
        // SAFETY: `msg` is a local that outlives the call, which only writes
        // it; the call creates this thread's message queue, as
        // PostThreadMessageW asks of the receiving thread, and removes
        // nothing.
        let _ = unsafe { PeekMessageW(&mut msg, None, WM_USER, WM_USER, PM_NOREMOVE) };
        // SAFETY: GetCurrentThreadId takes no arguments, touches no memory of
        // ours and cannot fail.
        let thread_id = unsafe { GetCurrentThreadId() };
        let (requests_tx, requests) = mpsc::sync_channel(REQUEST_CAPACITY);
        Ok(Self {
            requests,
            handle: MainThreadHandle {
                thread_id,
                requests: requests_tx,
            },
            _thread_bound: PhantomData,
        })
    }

    /// A handle for the threads that send requests.
    pub(crate) fn handle(&self) -> MainThreadHandle {
        self.handle.clone()
    }

    /// Reads the foreground window into the cache (roadmap item 2.3).
    /// `App::run` calls it right after the hooks are installed: a window
    /// change from then on is a foreground event, so no change falls
    /// between this read and the hook.
    pub(crate) fn refresh_foreground(&self) {
        let _ = with_main(|main| main.foreground.resync());
    }

    /// The title of the foreground window, read now through the cache the
    /// engine's `when:` conditions ask (roadmap item 3.5): the same
    /// source the engine reads, so that a probe and the engine cannot
    /// disagree about the title. `None` with no main state, with no
    /// foreground window, for a window of this process, or for a window
    /// without a title. The bench's title probe is the only reader.
    #[cfg(test)]
    pub(crate) fn foreground_title(&self) -> Option<String> {
        with_main(|main| main.foreground.read_title()).flatten()
    }

    /// Runs the main loop (see the module docs) until `WM_QUIT`, carrying
    /// out every decision on `hook`. An error if the wait fails; the caller
    /// then removes the hooks.
    pub(crate) fn run(&self, hook: &KeyboardHook) -> windows::core::Result<()> {
        let Some(timer) = with_main(|main| main.timers.wake.handle()) else {
            return Err(Error::new(
                E_UNEXPECTED,
                "the main loop runs without its main state",
            ));
        };
        let mut msg = MSG::default();
        let mut awake_since = tick_count();
        loop {
            self.drain(hook);
            match with_main(|main| main.timers.plan_wake(&mut main.engine, Instant::now())) {
                Some(Wake::Due) => continue,
                Some(Wake::Failed { error, dropped }) => log::error!(
                    "could not set the gesture timer ({error}); {dropped} pending Holds dropped"
                ),
                Some(Wake::Wait) | None => {}
            }
            // E5 (roadmap item 2.5): a stretch away from the messages that
            // long may have let Windows time out a hook call. Back to the
            // drain, which reads the modifiers before anything else is
            // dispatched; the stretch starts again, so this cannot spin.
            let now = tick_count();
            if note_if_awake_too_long(awake_since, now) {
                awake_since = now;
                continue;
            }
            // `timer` is the gesture timer's handle, which the WaitableTimer
            // in this thread's main state keeps open for the whole call.
            let woke = message_loop::wait(timer, INFINITE, QS_ALLINPUT, MWMO_INPUTAVAILABLE);
            awake_since = tick_count();
            if woke == WAIT_OBJECT_0 {
                with_main(|main| main.timers.fired());
                continue;
            }
            if woke == WAIT_FAILED {
                return Err(Error::from_thread());
            }
            // A message waits. MWMO_INPUTAVAILABLE also counts one queued
            // before the wait began, such as the messages behind a MAIN_WAKE
            // that `pump` left for after the drain.
            if message_loop::pump(&mut msg, MAIN_WAKE) == Pumped::Quit {
                return Ok(());
            }
        }
    }

    /// Step 1 of the loop: serves the requests, answers the noted input
    /// signals and carries out the due timers until a whole pass finds none
    /// of them, then reads the modifiers from the OS if something could
    /// have hidden a key event since the last read (roadmap item 2.5).
    fn drain(&self, hook: &KeyboardHook) {
        loop {
            let mut busy = false;
            while let Ok(request) = self.requests.try_recv() {
                serve(hook, request);
                busy = true;
            }
            if let Some(signals) = take_pending_signals() {
                answer_input_signals(hook, signals);
                busy = true;
            }
            while let Some(decision) = with_main(take_due_timer).flatten() {
                // Not a hook callback: the main thread's timer drain is not
                // counted in the over-budget counters.
                let _ = carry_out(hook, decision);
                busy = true;
            }
            if !busy {
                break;
            }
        }
        let _ = with_main(|main| main.resync_if_due(hook));
    }
}

impl Drop for MainThread {
    fn drop(&mut self) {
        // In a thread's end the slot may be gone already; and a drop inside
        // `with_main` leaves the state to the thread's end.
        let _ = MAIN.try_with(|main| {
            if let Ok(mut slot) = main.try_borrow_mut() {
                slot.take();
            }
        });
        let _ = take_pending_signals();
    }
}

/// Step 1 of the loop, for the input signals noted since the last drain
/// (roadmap item 2.3, ruling R2). While remapping is off they are dropped:
/// the reset of `swch on` reads the keys and the foreground anyway.
/// Otherwise each is logged once, in [`InputSignal::ALL`] order; a signal
/// that keyboard input left this desktop resets the transient state once,
/// however many such signals there are; a signal that input came back
/// reads the foreground window again and resets nothing, however late it
/// comes. The logging and the reset run outside the main state's borrow
/// and outside every callback, between two events.
fn answer_input_signals(hook: &KeyboardHook, signals: PendingSignals) {
    if !hook.is_enabled() {
        return;
    }
    for signal in signals.signals() {
        log::info!("{signal}");
    }
    if let Some(error) = signals.unknown() {
        log::warn!(
            "keyboard input switched desktops, but the daemon could not tell where it went ({}); nothing was reset",
            Error::from(error)
        );
    }
    if let Some(reason) = signals.signals().find_map(InputSignal::reset)
        && with_main(|main| main.reset_transient_state(hook, reason)).is_some()
    {
        log::info!("state reset: {reason}");
    }
    if signals.signals().any(InputSignal::input_returned) {
        let _ = with_main(MainState::input_returned);
    }
}

/// Decides the earliest timer that is due by the clock, if any, and starts
/// the timers its decision asks for.
fn take_due_timer(main: &mut MainState) -> Option<Decision> {
    let request = main.timers.queue.take_due(Instant::now())?;
    let mut decision = main.engine.on_timer(request.token);
    let timers = std::mem::take(&mut decision.timers);
    for _ in 0..main.engine.start_timers(timers, &mut main.timers) {
        counters::bump(Counter::HoldTimerNotStarted);
    }
    Some(decision)
}

/// Carries out one request. The answer never blocks: a requester that gave
/// up has dropped its receiver, and its request still took effect.
fn serve(hook: &KeyboardHook, request: Request) {
    match request {
        Request::SetEnabled { enabled, reply } => {
            // `None` only if the loop itself ran inside `with_main`, which it
            // never does; the requester then hears that the daemon stops.
            if let Some(changed) = with_main(|main| main.set_enabled(hook, enabled)) {
                let _ = reply.try_send(changed);
            }
        }
        Request::Reload { bindings, reply } => {
            let count = bindings.len();
            if with_main(|main| main.reload(hook, bindings)).is_some()
                && reply.try_send(()).is_err()
            {
                // The watcher stopped waiting after 2 s and logged that the
                // bindings go live later; this is when (critic OQ4).
                log::info!("config reload carried out late: {count} bindings live");
            }
        }
        Request::ReinstallHook { request, reply } => {
            let outcome = reinstall_if_silent(hook, request, || hook.reinstall_keyboard_hook());
            let _ = reply.try_send(outcome);
        }
    }
}

/// Serves a reinstall request of the hook watchdog (roadmap item 2.4, cut
/// D4), in the drain, outside the main state's borrow and every callback.
/// The hook calls that wait for this thread are dispatched first; if one of
/// them, or any call since the watchdog's snapshot, moved the heartbeat, the
/// hook is alive and kept. Otherwise `replace` replaces it
/// ([`KeyboardHook::reinstall_keyboard_hook`] in the daemon), and a
/// replaced hook resets the engine. Every outcome but a hook that is not
/// installed is logged.
fn reinstall_if_silent(
    hook: &KeyboardHook,
    request: ReinstallRequest,
    replace: impl FnOnce() -> windows::core::Result<Reinstalled>,
) -> ReinstallOutcome {
    dispatch_sent_messages();
    if hook.health().callbacks() != request.seen {
        log::info!("the keyboard hook answered before its reinstall; it was kept");
        return ReinstallOutcome::Alive;
    }
    match replace() {
        // The daemon is shutting down, or the session ends: no hook to
        // replace, and nothing to say.
        Ok(Reinstalled::NotInstalled) => ReinstallOutcome::NotInstalled,
        Ok(Reinstalled::Replaced { old }) => {
            hook.health().record_reinstall(SystemTime::now());
            log::warn!(
                "the keyboard hook got no key event for {} ms while keys were typed; reinstalled it ({old}; longest_callback_us={})",
                request.silent_for.as_millis(),
                counters::COUNTERS.longest_callback().as_micros()
            );
            if with_main(MainState::hook_reinstalled).is_some() {
                log::info!("state reset: {}", ResetReason::HookReinstalled);
            }
            ReinstallOutcome::Reinstalled
        }
        Err(error) => {
            hook.health().record_failed_attempt();
            log::error!("could not reinstall the keyboard hook ({error}); the old one is kept");
            ReinstallOutcome::Failed
        }
    }
}

/// Lets the hook calls that wait for this thread run before the heartbeat
/// is read: `PeekMessageW` with `PM_QS_SENDMESSAGE` dispatches the pending
/// sent messages, and `PM_NOREMOVE` takes no posted one. Whether that covers
/// a pending low-level hook call is not documented; the check stands
/// without it, since every call dispatched before also moved the heartbeat.
fn dispatch_sent_messages() {
    let mut msg = MSG::default();
    // SAFETY: `msg` is a local that outlives the call, which only writes it;
    // PM_NOREMOVE leaves every posted message in this thread's queue, and the
    // sent messages it dispatches run this thread's own hook callbacks and
    // window procedures, outside the main state's borrow.
    let _ = unsafe { PeekMessageW(&mut msg, None, 0, 0, PM_NOREMOVE | PM_QS_SENDMESSAGE) };
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::sync::{Arc, mpsc};
    use std::thread;
    use std::time::{Duration, Instant};

    use windows::Win32::{Foundation::*, UI::Input::KeyboardAndMouse::*};
    use windows::core::w;

    use super::*;
    use crate::core::executor::testing::{
        FakeRunner, Record, leaked_counters, next_record, wait_until,
    };
    use crate::core::executor::{Executor, QUEUE_CAPACITY, Stopped, Submitted, TargetWindow};
    use crate::core::windows_actions::BindAction;
    use crate::data::binding::Binding;
    use crate::data::key_combination::KeyCombination;
    use crate::data::sequence::SequenceStep;
    use crate::data::trigger::Trigger;
    use crate::engine::{Engine, Env, InputSignal, KeyEvent, TimerToken, sort_by_specificity};
    use crate::hook::health::{ReinstallOutcome, ReinstallRequest};
    use crate::hook::keyboard_hook::{KeyboardHook, OldHook, Reinstalled};
    use crate::hook::keyboard_hook_callback::decide_event;
    use crate::logging::testing::capture;

    // No test installs a hook or injects input. The loop tests run
    // `MainThread::run` on a thread of their own with a local hook, send
    // only `WM_NULL` and `WM_CLOSE` to a message-only window of that thread,
    // and every action is `DoNothing` or a macro that a recording runner
    // takes; a fast action is only recorded under test anyway.

    /// Every key record carries its scan code, and the extended flag the
    /// table gives it, once the main thread has filled the table (cut C6,
    /// D6, D7; scope A2, A4). The table is built in `MainThread::new`,
    /// before its `installed` check, so what that call returns does not
    /// matter. The Left arrow's flag is asserted as D7's rule gives it,
    /// because the layout this lane ran on returns 0x4B without the 0xE0
    /// prefix Microsoft's table documents (FU-I5, impl.md).
    #[test]
    fn every_key_record_carries_its_scan_code_and_the_extended_flag() {
        let _ = MainThread::new();
        let table = crate::platform::input::table();
        let keyboard = |input: INPUT| -> KEYBDINPUT {
            // SAFETY: every record `input_of` builds has
            // `r#type: INPUT_KEYBOARD`, so `ki` is its initialised field.
            unsafe { input.Anonymous.ki }
        };

        let left_extended = ((table.lookup(VK_LEFT) >> 8) & 0xFF) == 0xE0;

        let down = keyboard(crate::platform::input::input_of(
            crate::platform::input::Stroke::key_down(VK_LEFT),
            table,
        ));
        assert_eq!(
            down.wScan, 0x4B,
            "the Left key-down's wScan is {}, expected 0x4B",
            down.wScan
        );
        assert_eq!(
            down.dwFlags.0 & KEYEVENTF_EXTENDEDKEY.0 != 0,
            left_extended,
            "the Left key-down's extended flag does not follow the table"
        );

        let up = keyboard(crate::platform::input::input_of(
            crate::platform::input::Stroke::key_up(VK_LEFT),
            table,
        ));
        assert_eq!(
            up.wScan, 0x4B,
            "the Left key-up's wScan is {}, expected 0x4B",
            up.wScan
        );
        assert_eq!(
            up.dwFlags.0 & KEYEVENTF_EXTENDEDKEY.0 != 0,
            left_extended,
            "the Left key-up's extended flag does not follow the table"
        );
        assert!(up.dwFlags.0 & KEYEVENTF_KEYUP.0 != 0, "it is a key-up");

        let rctrl = keyboard(crate::platform::input::input_of(
            crate::platform::input::Stroke::key_down(VK_RCONTROL),
            table,
        ));
        assert_eq!(
            rctrl.wScan, 0x1D,
            "the RCtrl key-down's wScan is {}, expected 0x1D",
            rctrl.wScan
        );
        assert!(
            rctrl.dwFlags.0 & KEYEVENTF_EXTENDEDKEY.0 != 0,
            "the RCtrl key-down carries no extended flag"
        );

        let mask = keyboard(crate::platform::input::input_of(
            crate::platform::input::Stroke::key_down(VIRTUAL_KEY(
                crate::core::constants::MENU_MASK_VK,
            )),
            table,
        ));
        assert_eq!(mask.wScan, 0, "the mask key has no scan code");
        assert!(
            mask.dwFlags.0 & KEYEVENTF_EXTENDEDKEY.0 == 0,
            "the mask key carries an extended flag"
        );
    }

    /// An [`Env`] stopped at one instant with nothing held and no
    /// foreground window.
    struct QuietEnv(Instant);

    impl Env for QuietEnv {
        fn now(&self) -> Instant {
            self.0
        }
        fn os_key_down(&self, _vk: VIRTUAL_KEY) -> bool {
            false
        }
        fn foreground_app(&self) -> Option<&str> {
            None
        }
        fn foreground_title(&self) -> Option<&str> {
            None
        }
    }

    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    /// A local hook with `binding` on F13, which allows extra modifiers: the
    /// adapter reads the live key state of this machine.
    fn hook_with(binding: Binding) -> KeyboardHook {
        let hook = KeyboardHook::new();
        hook.update_bindings(vec![binding.with_allow_extra_modifiers(true)]);
        hook
    }

    fn f13_hold(term_ms: u64, action: BindAction) -> Binding {
        Binding::new(KeyCombination::new(VK_F13), action).with_trigger(Trigger::Hold(term_ms))
    }

    fn key_macro() -> BindAction {
        BindAction::Sequence(Arc::new(vec![SequenceStep::PressKey(VK_F13)]))
    }

    fn f13(msg: u32) -> (WPARAM, u32) {
        (WPARAM(msg as usize), u32::from(VK_F13.0))
    }

    /// A message-only `STATIC` window of the calling thread, as an integer,
    /// since an `HWND` is not `Send`.
    fn message_only_window() -> isize {
        // SAFETY: the class name is a static wide literal and the window
        // name is null; HWND_MESSAGE makes a message-only window, which no
        // other process enumerates or sends input to. No creation data is
        // passed.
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
        .expect("a message-only STATIC window is created");
        hwnd.0 as isize
    }

    fn hwnd(raw: isize) -> HWND {
        HWND(raw as *mut std::ffi::c_void)
    }

    #[test]
    fn with_main_refuses_reentry_on_the_same_thread() {
        // On its own thread, so that a broken refusal fails the test
        // instead of the suite.
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || {
            let _main = MainThread::new().expect("the main thread is set up");
            let before = REFUSED.with(Cell::get);
            let nested = with_main(|_| with_main(|_| ()));
            let _ = tx.send((nested, REFUSED.with(Cell::get) - before));
        });
        let (nested, refused) = rx
            .recv_timeout(Duration::from_secs(5))
            .expect("re-entry panicked or hung");
        assert_eq!(nested, Some(None));
        assert_eq!(refused, 1, "the refusal is counted");
    }

    #[test]
    fn a_refused_reentry_is_counted_in_main_state_refused() {
        // Roadmap item 2.4: a refusal is counted in the daemon's counters,
        // never logged on the hook path. Other tests refuse too, so the
        // count may rise by more; the one test that takes the counters
        // holds `GLOBAL_HOOK`, so this one does too (ruling M4).
        let _global = crate::hook::keyboard_hook_callback::GLOBAL_HOOK
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || {
            let _main = MainThread::new().expect("the main thread is set up");
            let before = counters::COUNTERS.get(Counter::MainStateRefused);
            let nested = with_main(|_| with_main(|_| ()));
            let after = counters::COUNTERS.get(Counter::MainStateRefused);
            let _ = tx.send((nested, after.saturating_sub(before)));
        });
        let (nested, refused) = rx
            .recv_timeout(Duration::from_secs(5))
            .expect("re-entry panicked or hung");
        assert_eq!(nested, Some(None));
        assert!(refused >= 1, "the refusal is counted: {refused}");
    }

    #[test]
    fn with_main_works_again_after_a_call() {
        let _main = MainThread::new().expect("the main thread is set up");
        assert_eq!(with_main(|_| 1), Some(1));
        assert_eq!(with_main(|_| 2), Some(2));
    }

    #[test]
    fn with_main_is_none_without_a_main_state() {
        assert_eq!(with_main(|_| ()), None);
        let main = MainThread::new().expect("the main thread is set up");
        assert_eq!(with_main(|_| ()), Some(()));
        drop(main);
        assert_eq!(with_main(|_| ()), None, "dropping it clears the state");
    }

    #[test]
    fn a_second_main_thread_on_one_thread_is_refused() {
        let _main = MainThread::new().expect("the main thread is set up");
        assert!(MainThread::new().is_err());
        assert_eq!(with_main(|_| ()), Some(()), "the first one stays");
    }

    #[test]
    fn plan_sets_the_timer_only_for_another_deadline() {
        // The gesture timer's signal is not a message, so nothing the loop
        // dispatched since it was set can have taken it: a timer set for the
        // earliest deadline stands.
        let now = Instant::now();
        let at = now + ms(100);
        let sooner = now + ms(50);

        assert_eq!(plan(None, None, now), Plan::Cancel);
        assert_eq!(plan(Some(at), None, now), Plan::Cancel);
        assert_eq!(plan(Some(at), Some(now), now), Plan::Due);
        assert_eq!(plan(None, Some(at), now), Plan::Arm { after: ms(100), at });
        assert_eq!(
            plan(Some(at), Some(at), now),
            Plan::Keep,
            "set for this deadline: the timer stands"
        );
        assert_eq!(
            plan(Some(at), Some(sooner), now),
            Plan::Arm {
                after: ms(50),
                at: sooner
            }
        );
    }

    #[test]
    fn a_timer_started_for_an_earlier_deadline_resets_the_wake() {
        // The wake is set inside `start`, which a hook callback calls, so the
        // loop's wait always holds the earliest deadline, whatever ran
        // inside the wait.
        let mut bindings = crate::config::from_ron_str(
            r#"( bindings: [
                (keys: "F13", action: DoNothing, trigger: Hold(100)),
                (keys: "F14", action: DoNothing, trigger: Hold(50)),
                (keys: "F15", action: DoNothing, trigger: Hold(200)),
            ] )"#,
        )
        .expect("config parses");
        sort_by_specificity(&mut bindings);
        let mut engine = Engine::new();
        let mut timers = GestureTimers::new().expect("the gesture timer is made");
        let env = QuietEnv(Instant::now());
        let mut press = |vk: VIRTUAL_KEY, timers: &mut GestureTimers| {
            let mut decision = engine.on_key(KeyEvent::down(vk), &bindings, &env);
            let due = decision.timers[0].due;
            assert_eq!(
                engine.start_timers(std::mem::take(&mut decision.timers), timers),
                0
            );
            due
        };

        assert_eq!(timers.armed, None);
        let first = press(VK_F13, &mut timers);
        assert_eq!(timers.armed, Some(first));
        let earlier = press(VK_F14, &mut timers);
        assert_eq!(timers.armed, Some(earlier), "an earlier deadline resets it");
        press(VK_F15, &mut timers);
        assert_eq!(timers.armed, Some(earlier), "a later one leaves it");
        assert_eq!(timers.queue.len(), 3);
    }

    #[test]
    fn a_gesture_timer_that_cannot_be_moved_earlier_is_set_again_by_the_loop() {
        // Review OQ3 of roadmap item 2.2: after a failed set the waitable
        // timer is set for no deadline the loop can name. If `armed` still
        // named the old one, the plan would keep it, and the loop could wait
        // for a wake that never comes.
        let mut bindings = crate::config::from_ron_str(
            r#"( bindings: [
                (keys: "F13", action: DoNothing, trigger: Hold(10000)),
                (keys: "F14", action: DoNothing, trigger: Hold(5000)),
            ] )"#,
        )
        .expect("config parses");
        sort_by_specificity(&mut bindings);
        let mut engine = Engine::new();
        let mut timers = GestureTimers::new().expect("the gesture timer is made");
        let env = QuietEnv(Instant::now());

        let mut f13 = engine.on_key(KeyEvent::down(VK_F13), &bindings, &env);
        let f13_due = f13.timers[0].due;
        assert_eq!(
            engine.start_timers(std::mem::take(&mut f13.timers), &mut timers),
            0
        );
        assert_eq!(timers.armed, Some(f13_due));

        timers.wake = WaitableTimer::not_a_timer();
        assert!(
            WaitableTimer::not_a_timer().set(ms(10)).is_err(),
            "precondition: Windows refuses to set an event as a timer"
        );
        let mut f14 = engine.on_key(KeyEvent::down(VK_F14), &bindings, &env);
        assert_eq!(
            engine.start_timers(std::mem::take(&mut f14.timers), &mut timers),
            1,
            "the earlier deadline could not be set"
        );
        assert_eq!(
            timers.armed, None,
            "a failed set leaves the timer set for no deadline the loop knows"
        );

        timers.wake = WaitableTimer::new().expect("the gesture timer is made");
        assert!(matches!(
            timers.plan_wake(&mut engine, Instant::now()),
            Wake::Wait
        ));
        assert_eq!(
            timers.armed,
            Some(f13_due),
            "the loop sets the wake again for the Hold that is left"
        );
    }

    #[test]
    fn a_wake_that_cannot_be_set_counts_only_the_holds_it_drops() {
        // Review m2 of roadmap item 2.2: a wake that cannot be set forgets
        // every queued timer, but only a Hold is dropped with it. The Tap
        // that waits for its DoubleTap window stays and fires at the next
        // key-down; a chord's expiry drops nothing.
        let mut bindings = crate::config::from_ron_str(
            r#"( bindings: [
                (keys: "F13", action: DoNothing, trigger: Hold(10000)),
                (keys: "F14", action: SwitchLanguage, trigger: Tap(200)),
                (keys: "F14", action: ToggleCapsLock, trigger: DoubleTap(6000)),
                (chord: (keys: ["J", "K"], window_ms: 5000), action: ToggleCapsLock),
            ] )"#,
        )
        .expect("config parses");
        sort_by_specificity(&mut bindings);
        let mut engine = Engine::new();
        let mut timers = GestureTimers::new().expect("the gesture timer is made");
        let env = QuietEnv(Instant::now());
        // J before F14: a first key-down fires a Tap that waits for its
        // window, so the window must open last.
        for event in [
            KeyEvent::down(VK_F13),
            KeyEvent::down(VK_J),
            KeyEvent::down(VK_F14),
            KeyEvent::up(VK_F14),
        ] {
            let mut decision = engine.on_key(event, &bindings, &env);
            assert_eq!(
                engine.start_timers(std::mem::take(&mut decision.timers), &mut timers),
                0
            );
        }
        assert_eq!(timers.queue.len(), 3, "a Hold, a window and a chord expiry");

        timers.wake = WaitableTimer::not_a_timer();
        timers.armed = None;
        let Wake::Failed { dropped, .. } = timers.plan_wake(&mut engine, Instant::now()) else {
            panic!("a wake that cannot be set fails");
        };
        assert_eq!(dropped, 1, "only the Hold is dropped");

        let decision = engine.on_key(KeyEvent::down(VK_F15), &bindings, &env);
        assert_eq!(
            decision.fire,
            [BindAction::SwitchLanguage],
            "the waiting Tap fires at the next key-down"
        );
    }

    #[test]
    fn a_message_posted_behind_a_wake_is_dispatched_without_more_input() {
        // Technical debt m-1 of roadmap item 2.1, for the main loop: `pump`
        // goes back to the drain at a MAIN_WAKE and leaves the messages
        // behind it, which are then no longer new input. Without
        // MWMO_INPUTAVAILABLE the wait would block on them until more input
        // came; here nothing else comes until the watchdog's WM_QUIT.
        let (ready_tx, ready) = mpsc::channel();
        let (done_tx, done) = mpsc::channel();
        let looper = thread::spawn(move || {
            let main = MainThread::new().expect("the main thread is set up");
            let hook = KeyboardHook::new();
            let window = message_only_window();
            let handle = main.handle();
            // SAFETY: PostThreadMessageW and PostMessageW take their
            // arguments by value and read no memory of ours; both post to
            // this thread's own queue, a MAIN_WAKE first and the window's
            // WM_CLOSE behind it, and neither message carries a pointer.
            unsafe {
                PostThreadMessageW(handle.thread_id, MAIN_WAKE, WPARAM(0), LPARAM(0))
                    .expect("this thread has a message queue");
                PostMessageW(Some(hwnd(window)), WM_CLOSE, WPARAM(0), LPARAM(0))
                    .expect("the window takes a posted message");
            }
            let _ = ready_tx.send((window, handle));
            let outcome = main.run(&hook);
            let _ = done_tx.send(());
            outcome
        });
        let (window, handle) = ready
            .recv_timeout(Duration::from_secs(5))
            .expect("the loop thread is ready");

        let begun = Instant::now();
        let closed = loop {
            // SAFETY: IsWindow only reads the handle's value; a window that
            // was destroyed reads as no window.
            if !unsafe { IsWindow(Some(hwnd(window))) }.as_bool() {
                break true;
            }
            if begun.elapsed() > Duration::from_secs(1) {
                break false;
            }
            thread::sleep(ms(1));
        };
        handle
            .request_exit()
            .expect("the loop thread takes WM_QUIT");
        // A loop whose pump never consumes the wake message spins and never
        // ends, so its end is waited for with a bound: a wrong pump fails the
        // assertion below instead of hanging the suite. This is the bound the
        // executor's twin has.
        let ended = done.recv_timeout(Duration::from_secs(5)).is_ok();
        assert!(
            closed,
            "the WM_CLOSE posted behind a MAIN_WAKE was not dispatched within 1 s"
        );
        assert!(ended, "the loop thread did not end on WM_QUIT within 5 s");
        looper
            .join()
            .expect("the loop thread does not panic")
            .expect("the loop ends on WM_QUIT without an error");
    }

    #[test]
    fn a_message_sent_from_another_thread_is_handled_while_the_loop_waits_on_its_timer() {
        // A low-level hook call is a message sent to the thread that
        // installed the hook. A wait blind to sent messages would leave each
        // one to the 1 s timeout below.
        let (ready_tx, ready) = mpsc::channel();
        let looper = thread::spawn(move || {
            let main = MainThread::new().expect("the main thread is set up");
            let hook = hook_with(f13_hold(10_000, BindAction::DoNothing));
            let window = message_only_window();
            let (wparam, vk) = f13(WM_KEYDOWN);
            let armed = decide_event(&hook, wparam, vk, 0).is_some();
            let queued = with_main(|main| main.timers.queue.len());
            let _ = ready_tx.send((window, main.handle(), armed, queued));
            main.run(&hook)
        });
        let (window, handle, armed, queued) = ready
            .recv_timeout(Duration::from_secs(5))
            .expect("the loop thread is ready");
        assert!(armed, "the F13 key-down reached the engine");
        assert_eq!(queued, Some(1), "a Hold timer 10 s out is queued");

        let mut trips = Vec::new();
        let mut failed = 0;
        for _ in 0..100 {
            let begun = Instant::now();
            // SAFETY: `window` belongs to the loop thread, which keeps it
            // until it ends after the WM_QUIT below; WM_NULL carries no
            // pointer and no result pointer is passed.
            let answered = unsafe {
                SendMessageTimeoutW(
                    hwnd(window),
                    WM_NULL,
                    WPARAM(0),
                    LPARAM(0),
                    SMTO_ABORTIFHUNG,
                    1000,
                    None,
                )
            };
            trips.push(begun.elapsed());
            if answered == LRESULT(0) {
                failed += 1;
            }
        }
        handle
            .request_exit()
            .expect("the loop thread takes WM_QUIT");
        looper
            .join()
            .expect("the loop thread does not panic")
            .expect("the loop ends on WM_QUIT without an error");

        assert_eq!(failed, 0, "every sent message is answered: {trips:?}");
        trips.sort();
        let median = trips[trips.len() / 2];
        assert!(
            median < ms(2),
            "a sent message took {median:?} in the median; sorted: {trips:?}"
        );
    }

    #[test]
    fn a_200_ms_hold_fires_within_a_few_ms_of_its_deadline() {
        // A wake on the system clock tick (about 15.6 ms) is about 7.8 ms
        // late on average, and a high-resolution timer under 1 ms. 5 ms sits
        // between the two; the median of five ignores one press in which a
        // loaded machine did not run the thread at once. The key-down's time
        // is read before the engine reads its own, so no lateness is
        // negative.
        let (tx, records) = mpsc::channel::<Record>();
        let executor = Executor::start(FakeRunner::new(tx), QUEUE_CAPACITY, leaked_counters())
            .expect("the executor starts");
        let hook = hook_with(f13_hold(200, key_macro()));
        hook.attach_executor(Some(executor.handle()));
        let main = MainThread::new().expect("the main thread is set up");
        let handle = main.handle();
        let (fired_tx, fired) = mpsc::channel();
        let waiter = thread::spawn(move || {
            for _ in 0..5 {
                let record = records.recv_timeout(Duration::from_secs(2));
                let _ = handle.request_exit();
                let _ = fired_tx.send(record.map(|record| record.at));
            }
        });

        let mut late = Vec::new();
        for _ in 0..5 {
            let pressed = Instant::now();
            let (wparam, vk) = f13(WM_KEYDOWN);
            assert!(decide_event(&hook, wparam, vk, 0).is_some());
            main.run(&hook).expect("the loop ends on WM_QUIT");
            let at = fired
                .recv_timeout(Duration::from_secs(5))
                .expect("the waiter answers")
                .expect("the Hold fired within 2 s");
            let (wparam, vk) = f13(WM_KEYUP);
            assert!(decide_event(&hook, wparam, vk, 0).is_some());
            let held = at.duration_since(pressed);
            assert!(
                held >= ms(200),
                "the Hold fired early, {held:?} after its key-down"
            );
            late.push(held - ms(200));
        }
        waiter.join().expect("the waiter does not panic");
        hook.attach_executor(None);
        assert_eq!(executor.stop(), Stopped::Joined);

        late.sort();
        let median = late[late.len() / 2];
        assert!(
            median < ms(5),
            "a 200 ms Hold fired {median:?} late in the median; sorted: {late:?}"
        );
    }

    #[test]
    fn remapping_switches_through_the_main_thread_and_drops_pending_timers() {
        let (tx, records) = mpsc::channel::<Record>();
        let executor = Executor::start(FakeRunner::new(tx), QUEUE_CAPACITY, leaked_counters())
            .expect("the executor starts");
        // Leaked, so that the loop thread and this one share it, as the
        // daemon's threads share the process-wide hook.
        let hook: &'static KeyboardHook =
            Box::leak(Box::new(hook_with(f13_hold(300, key_macro()))));
        hook.attach_executor(Some(executor.handle()));
        let (ready_tx, ready) = mpsc::channel();
        let looper = thread::spawn(move || {
            let main = MainThread::new().expect("the main thread is set up");
            let (wparam, vk) = f13(WM_KEYDOWN);
            let armed = decide_event(hook, wparam, vk, 0).is_some();
            let _ = ready_tx.send((main.handle(), armed));
            main.run(hook)
        });
        let (handle, armed) = ready
            .recv_timeout(Duration::from_secs(5))
            .expect("the loop thread is ready");
        assert!(armed, "a 300 ms Hold is armed");

        assert_eq!(handle.set_enabled(false), Ok(true));
        assert!(!hook.is_enabled());
        assert_eq!(handle.set_enabled(false), Ok(false), "already off");
        assert!(
            records.recv_timeout(ms(500)).is_err(),
            "a Hold armed before remapping went off never fires"
        );
        assert_eq!(handle.set_enabled(true), Ok(true));
        assert!(hook.is_enabled());

        handle
            .request_exit()
            .expect("the loop thread takes WM_QUIT");
        looper
            .join()
            .expect("the loop thread does not panic")
            .expect("the loop ends on WM_QUIT without an error");
        hook.attach_executor(None);
        assert_eq!(executor.stop(), Stopped::Joined);
    }

    #[test]
    fn a_reload_on_the_main_thread_drops_an_armed_tap_so_its_key_up_fires_nothing() {
        // Roadmap item 2.3's acceptance (KS-31): the swap and the reset are
        // one step on the main thread, between two events, so the key-up
        // that follows a reload finds no Tap of the old bindings to fire.
        let _main = MainThread::new().expect("the main thread is set up");
        let hook = hook_with(
            Binding::new(KeyCombination::new(VK_F13), BindAction::SwitchLanguage)
                .with_trigger(Trigger::Tap(10_000)),
        );
        let (wparam, vk) = f13(WM_KEYDOWN);
        let down = decide_event(&hook, wparam, vk, 0).expect("the key-down reaches the engine");
        assert!(down.suppress, "the Tap swallows its key-down");

        with_main(|main| {
            main.reload(
                &hook,
                vec![
                    Binding::new(KeyCombination::new(VK_F13), BindAction::ToggleCapsLock)
                        .with_trigger(Trigger::Tap(10_000))
                        .with_allow_extra_modifiers(true),
                ],
            );
        })
        .expect("the main state is free");
        assert_eq!(
            hook.bindings()[0].action,
            BindAction::ToggleCapsLock,
            "the new bindings are live"
        );

        let (wparam, vk) = f13(WM_KEYUP);
        let up = decide_event(&hook, wparam, vk, 0).expect("the key-up reaches the engine");
        assert!(up.fire.is_empty(), "the old Tap fired: {:?}", up.fire);
        assert!(up.suppress, "the key-up follows its swallowed key-down");
    }

    #[test]
    fn a_reload_request_is_carried_out_by_the_main_thread_and_drops_a_pending_hold() {
        let (tx, records) = mpsc::channel::<Record>();
        let executor = Executor::start(FakeRunner::new(tx), QUEUE_CAPACITY, leaked_counters())
            .expect("the executor starts");
        // Leaked, so that the loop thread and this one share it, as the
        // daemon's threads share the process-wide hook.
        let hook: &'static KeyboardHook =
            Box::leak(Box::new(hook_with(f13_hold(300, key_macro()))));
        hook.attach_executor(Some(executor.handle()));
        let (ready_tx, ready) = mpsc::channel();
        let looper = thread::spawn(move || {
            let main = MainThread::new().expect("the main thread is set up");
            let (wparam, vk) = f13(WM_KEYDOWN);
            let armed = decide_event(hook, wparam, vk, 0).is_some();
            let _ = ready_tx.send((main.handle(), armed));
            main.run(hook)
        });
        let (handle, armed) = ready
            .recv_timeout(Duration::from_secs(5))
            .expect("the loop thread is ready");
        assert!(armed, "a 300 ms Hold is armed");

        assert_eq!(
            handle.reload(vec![f13_hold(300, BindAction::DoNothing)]),
            Ok(())
        );
        assert_eq!(
            hook.bindings()[0].action,
            BindAction::DoNothing,
            "the new bindings are live once the main thread answers"
        );
        assert!(
            records.recv_timeout(ms(500)).is_err(),
            "a Hold armed before the reload never fires"
        );

        handle
            .request_exit()
            .expect("the loop thread takes WM_QUIT");
        looper
            .join()
            .expect("the loop thread does not panic")
            .expect("the loop ends on WM_QUIT without an error");
        hook.attach_executor(None);
        assert_eq!(executor.stop(), Stopped::Joined);
    }

    #[test]
    fn a_reload_the_watcher_stopped_waiting_for_is_logged_when_it_lands() {
        // Critic OQ4: a reload that the main thread reaches after the
        // watcher's 2 s wait still goes live, and says so.
        let _main = MainThread::new().expect("the main thread is set up");
        let hook = KeyboardHook::new();
        let (reply, answer) = mpsc::sync_channel(1);
        drop(answer);
        let ((), lines) = crate::logging::testing::capture(|| {
            serve(
                &hook,
                Request::Reload {
                    bindings: vec![f13_hold(300, BindAction::DoNothing)],
                    reply,
                },
            );
        });
        assert_eq!(hook.bindings().len(), 1, "the reload went live");
        assert!(
            lines
                .iter()
                .any(|line| line.contains("config reload carried out late: 1 bindings live")),
            "{lines:?}"
        );
    }

    /// `[F15, Delay(10000), F16]`: a macro that runs until it is stopped.
    fn long_macro() -> BindAction {
        BindAction::Sequence(Arc::new(vec![
            SequenceStep::PressKey(VK_F15),
            SequenceStep::Delay(10_000),
            SequenceStep::PressKey(VK_F16),
        ]))
    }

    /// The bindings of the lock tests: an F13 Hold(300) of `key_macro()`
    /// and an F14 `SwitchLanguage` that swallows F14 and does not repeat.
    fn lock_test_hook() -> &'static KeyboardHook {
        let hook = KeyboardHook::new();
        hook.update_bindings(vec![
            f13_hold(300, key_macro()).with_allow_extra_modifiers(true),
            Binding::new(KeyCombination::new(VK_F14), BindAction::SwitchLanguage)
                .with_allow_extra_modifiers(true),
        ]);
        Box::leak(Box::new(hook))
    }

    #[test]
    fn a_lock_signal_drops_gestures_cancels_macros_and_releases_a_swallowed_key() {
        // Roadmap item 2.3's acceptance "nothing is stuck after Win+L",
        // through the request path and without a session change: the lock
        // signal, as the control window notes it, is drained by the loop,
        // which drops the armed Hold, stops the running macro and releases
        // F14, swallowed and held when the session locked.
        let (tx, records) = mpsc::channel::<Record>();
        let executor = Executor::start(FakeRunner::new(tx), QUEUE_CAPACITY, leaked_counters())
            .expect("the executor starts");
        let runs = executor.handle();
        let hook = lock_test_hook();
        hook.attach_executor(Some(executor.handle()));
        let (ready_tx, ready) = mpsc::channel();
        let looper = thread::spawn(move || {
            let main = MainThread::new().expect("the main thread is set up");
            let pressed = [
                f13(WM_KEYDOWN),
                (WPARAM(WM_KEYDOWN as usize), u32::from(VK_F14.0)),
            ]
            .map(|(wparam, vk)| decide_event(hook, wparam, vk, 0));
            assert!(
                pressed.iter().all(Option::is_some),
                "both key-downs reach the engine"
            );
            assert_eq!(
                hook.submit(long_macro(), TargetWindow::NONE),
                Submitted::Queued
            );
            let _ = ready_tx.send(main.handle());
            wait_until("the macro waits in its Delay", || runs.active_runs() == 1);
            note_input_signal(InputSignal::SessionLocked);
            main.run(hook).expect("the loop ends on WM_QUIT");
            let down = decide_event(hook, WPARAM(WM_KEYDOWN as usize), u32::from(VK_F14.0), 0)
                .expect("the key-down reaches the engine");
            let up = decide_event(hook, WPARAM(WM_KEYUP as usize), u32::from(VK_F14.0), 0)
                .expect("the key-up reaches the engine");
            (down, up)
        });
        let handle = ready
            .recv_timeout(Duration::from_secs(5))
            .expect("the loop thread is ready");
        assert_eq!(next_record(&records).text(), "key F15", "the macro runs");

        let begun = Instant::now();
        wait_until("the macro is gone", || executor.handle().active_runs() == 0);
        let stopped = begun.elapsed();
        assert!(
            records.recv_timeout(ms(500)).is_err(),
            "neither the Hold armed before the lock nor the macro's F16 runs"
        );
        handle
            .request_exit()
            .expect("the loop thread takes WM_QUIT");
        let (down, up) = looper.join().expect("the loop thread does not panic");
        hook.attach_executor(None);
        assert_eq!(executor.stop(), Stopped::Joined);

        assert!(
            stopped < ms(100),
            "the macro stopped {stopped:?} after the lock"
        );
        assert_eq!(
            down.fire,
            [BindAction::SwitchLanguage],
            "the first F14 after the lock is a press, not a repeat (owner decision, open question 9)"
        );
        assert!(down.suppress);
        assert!(up.suppress, "its key-up follows its swallowed key-down");
    }

    #[test]
    fn a_late_return_signal_keeps_a_running_macro_and_an_armed_hold() {
        // Ruling R2 at the adapter: signals that input came back reset
        // nothing, so a Hold armed and a macro started after the return
        // survive them.
        let (tx, records) = mpsc::channel::<Record>();
        let executor = Executor::start(FakeRunner::new(tx), QUEUE_CAPACITY, leaked_counters())
            .expect("the executor starts");
        let runs = executor.handle();
        let hook = lock_test_hook();
        hook.attach_executor(Some(executor.handle()));
        let (ready_tx, ready) = mpsc::channel();
        let looper = thread::spawn(move || {
            let main = MainThread::new().expect("the main thread is set up");
            note_input_signal(InputSignal::SessionLocked);
            main.drain(hook);
            let (wparam, vk) = f13(WM_KEYDOWN);
            assert!(decide_event(hook, wparam, vk, 0).is_some(), "the Hold arms");
            assert_eq!(
                hook.submit(long_macro(), TargetWindow::NONE),
                Submitted::Queued
            );
            wait_until("the macro waits in its Delay", || runs.active_runs() == 1);
            note_input_signal(InputSignal::SessionUnlocked);
            note_input_signal(InputSignal::DesktopSwitchedBack);
            let _ = ready_tx.send(main.handle());
            main.run(hook)
        });
        let handle = ready
            .recv_timeout(Duration::from_secs(5))
            .expect("the loop thread is ready");
        assert_eq!(next_record(&records).text(), "key F15", "the macro runs");
        thread::sleep(ms(100));
        let running = executor.handle().active_runs();
        let held = records.recv_timeout(ms(500));
        handle
            .request_exit()
            .expect("the loop thread takes WM_QUIT");
        looper
            .join()
            .expect("the loop thread does not panic")
            .expect("the loop ends on WM_QUIT without an error");
        hook.attach_executor(None);
        assert_eq!(executor.stop(), Stopped::Joined);

        assert_eq!(running, 1, "the macro started after the return still runs");
        assert_eq!(
            held.expect("the Hold armed after the return fires").text(),
            "key F13"
        );
    }

    #[test]
    fn the_drain_logs_one_line_per_input_signal() {
        // Critique M1 and ruling R2: one timestamped line per signal, in
        // `InputSignal::ALL` order within one drain, and one reset however
        // many departure signals the drain finds.
        let main = MainThread::new().expect("the main thread is set up");
        let hook = KeyboardHook::new();
        let ((), lines) = crate::logging::testing::capture(|| {
            for signal in InputSignal::ALL {
                note_input_signal(signal);
            }
            note_unknown_desktop_switch(E_ACCESSDENIED);
            main.drain(&hook);
        });
        let expected = [
            "[INFO] session locked",
            "[INFO] session unlocked",
            "[INFO] keyboard input switched to another desktop",
            "[INFO] keyboard input switched back to this desktop",
            "[WARN] keyboard input switched desktops, but the daemon could not tell where it went",
            "[INFO] state reset: keyboard input left this desktop",
        ];
        for text in expected {
            assert_eq!(
                lines.iter().filter(|line| line.contains(text)).count(),
                1,
                "{text:?} once in {lines:?}"
            );
        }
        assert_eq!(take_pending_signals(), None, "the drain took them");
    }

    #[test]
    fn a_signal_noted_before_remapping_went_off_is_dropped_by_the_drain() {
        // Ruling R2 and the drain's own gate: signals still pending when
        // `swch off` lands are dropped, not logged and not answered, since
        // the reset of `swch on` reads the keys again anyway.
        let main = MainThread::new().expect("the main thread is set up");
        let hook = KeyboardHook::new();
        note_input_signal(InputSignal::SessionLocked);
        assert_eq!(
            with_main(|state| state.set_enabled(&hook, false)),
            Some(true),
            "remapping goes off"
        );
        let ((), lines) = crate::logging::testing::capture(|| main.drain(&hook));
        assert!(
            lines
                .iter()
                .all(|line| !line.contains("session locked") && !line.contains("state reset")),
            "a drain with remapping off logs and resets nothing: {lines:?}"
        );
        assert_eq!(take_pending_signals(), None, "the drain still took them");
    }

    /// A [`WindowQuery`](crate::platform::foreground::WindowQuery) whose
    /// foreground window the test moves; window `n` belongs to process `n`
    /// and process `n` runs `p<n>.exe`. The tests use odd window numbers:
    /// a real process id is a multiple of 4, so an odd one can never be
    /// this test process's own, which the cache would take for the daemon's
    /// and name no executable for.
    struct MovingQuery(std::rc::Rc<Cell<usize>>);

    impl crate::platform::foreground::WindowQuery for MovingQuery {
        fn foreground(&self) -> HWND {
            HWND(self.0.get() as *mut std::ffi::c_void)
        }
        fn owner(&self, window: HWND) -> u32 {
            window.0 as usize as u32
        }
        fn image_name(&self, pid: u32) -> Option<String> {
            Some(format!("p{pid}.exe"))
        }
        fn title(&self, _window: HWND) -> Option<String> {
            None
        }
    }

    #[test]
    fn a_return_signal_reads_the_foreground_window_again() {
        // Roadmap 2.3, ruling M3: the foreground hook reports nothing while
        // input is on another desktop, so the drain of a return signal
        // reads the window that has the foreground now.
        for signal in [
            InputSignal::SessionUnlocked,
            InputSignal::DesktopSwitchedBack,
        ] {
            let main = MainThread::new().expect("the main thread is set up");
            let hook = KeyboardHook::new();
            let window = std::rc::Rc::new(Cell::new(0x1001));
            with_main(|state| {
                state.foreground =
                    ForegroundCache::with_query(Box::new(MovingQuery(window.clone())));
                state.foreground_changed(HWND(0x1001 as *mut std::ffi::c_void));
            })
            .expect("the main state is free");
            window.set(0x2001);
            assert_eq!(
                with_main(|state| state.foreground.app().map(str::to_owned)),
                Some(Some("p4097.exe".to_owned())),
                "the cache still names the window of before the {signal}"
            );

            note_input_signal(signal);
            main.drain(&hook);

            assert_eq!(
                with_main(|state| state.foreground.app().map(str::to_owned)),
                Some(Some("p8193.exe".to_owned())),
                "the drain of {signal} reads the foreground window again"
            );
        }
    }

    /// Whether this thread's main state has a read of the modifiers due,
    /// which this call takes. The read itself asks the live key state of
    /// this machine, read only; the tests look only at whether it is due.
    fn read_due(hook: &KeyboardHook) -> bool {
        with_main(|main| main.resync_if_due(hook)).expect("the main state is free")
    }

    #[test]
    fn the_drain_reads_the_modifiers_after_a_note_and_not_again() {
        // Roadmap item 2.5, cut D4: the drain ends with the read of the
        // modifiers, due at the start and after a note of hidden input.
        let main = MainThread::new().expect("the main thread is set up");
        let hook = KeyboardHook::new();
        main.drain(&hook);
        assert!(!read_due(&hook), "the first drain read the start");
        note_hidden_input();
        main.drain(&hook);
        assert!(!read_due(&hook), "the drain read after the note");
        note_hidden_input();
        assert!(read_due(&hook), "a note makes a read due");
        assert!(!read_due(&hook), "one read per note");
    }

    #[test]
    fn the_drain_counts_the_watchdogs_notes() {
        // Roadmap item 2.5, E6: a note of the hook watchdog, an atomic in
        // the hook's health, makes the main thread's read due too.
        let main = MainThread::new().expect("the main thread is set up");
        let hook = KeyboardHook::new();
        main.drain(&hook);
        assert!(!read_due(&hook));
        hook.health().note_unseen_input();
        assert!(read_due(&hook), "the watchdog's note makes a read due");
        assert!(!read_due(&hook), "once");
    }

    #[test]
    fn the_drain_reads_nothing_while_remapping_is_off() {
        // Roadmap item 2.5: the engine sees no key event while remapping is
        // off, and the reset of `swch on` reads every key, so a note made
        // meanwhile asks Windows nothing; once on again, a note reads.
        let main = MainThread::new().expect("the main thread is set up");
        let hook = KeyboardHook::new();
        main.drain(&hook);
        assert!(!read_due(&hook), "the first drain read the start");
        assert_eq!(
            with_main(|state| state.set_enabled(&hook, false)),
            Some(true),
            "remapping is off"
        );
        note_hidden_input();
        assert!(!read_due(&hook), "no read while remapping is off");
        assert_eq!(
            with_main(|state| state.set_enabled(&hook, true)),
            Some(true),
            "remapping is on"
        );
        note_hidden_input();
        assert!(read_due(&hook), "on again, a note reads");
    }

    #[test]
    fn a_refused_call_notes_hidden_input() {
        // E8: a callback that `with_main` refuses passes its event
        // undecided, so the engine may hold a stale modifier.
        let _main = MainThread::new().expect("the main thread is set up");
        let before = hidden_input_notes();
        assert_eq!(with_main(|_| with_main(|_| ())), Some(None));
        assert_eq!(hidden_input_notes(), before + 1);
    }

    #[test]
    fn a_desktop_switch_to_an_unknown_destination_notes_hidden_input() {
        // E3u: input may have been on another desktop meanwhile.
        let _main = MainThread::new().expect("the main thread is set up");
        let before = hidden_input_notes();
        note_unknown_desktop_switch(E_ACCESSDENIED);
        assert_eq!(hidden_input_notes(), before + 1);
        assert!(
            take_pending_signals().is_some(),
            "and is noted for the drain"
        );
    }

    #[test]
    fn a_return_signal_makes_the_next_drain_read_the_modifiers() {
        // E3, D6: nothing is read while input is on another desktop, not
        // even after a note; once it is back, a note reads again.
        let main = MainThread::new().expect("the main thread is set up");
        let hook = KeyboardHook::new();
        main.drain(&hook);
        note_input_signal(InputSignal::SessionLocked);
        main.drain(&hook);
        note_hidden_input();
        assert!(!read_due(&hook), "no read while input is away");
        note_input_signal(InputSignal::SessionUnlocked);
        main.drain(&hook);
        assert!(!read_due(&hook), "the drain of the return signal read");
        note_hidden_input();
        assert!(read_due(&hook), "input is back: a note reads again");
    }

    #[test]
    fn an_awake_stretch_of_17_ms_notes_hidden_input() {
        // Roadmap item 2.5, E5, in ticks of GetTickCount.
        let _main = MainThread::new().expect("the main thread is set up");
        let before = hidden_input_notes();
        assert!(note_if_awake_too_long(1000, 1020), "20 ms away");
        assert_eq!(hidden_input_notes(), before + 1);
        assert!(!note_if_awake_too_long(1000, 1005), "5 ms away");
        assert!(!note_if_awake_too_long(1000, 1016), "16 ms away");
        assert!(note_if_awake_too_long(1000, 1017), "17 ms away");
        assert!(
            note_if_awake_too_long(u32::MAX - 5, 14),
            "20 ms across the wrap of the tick count"
        );
        assert!(
            !note_if_awake_too_long(1020, 1000),
            "a start after now counts as no stretch"
        );
        assert_eq!(hidden_input_notes(), before + 3);
    }

    /// The production code lines of this file, and the index of
    /// `MainThread::run` among them.
    fn run_lines() -> (Vec<String>, usize) {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let text =
            std::fs::read_to_string(root.join("src/hook/main_thread.rs")).expect("read the source");
        let code = crate::scan::code_lines(&text);
        let refs: Vec<&str> = code.iter().map(String::as_str).collect();
        let production = crate::scan::production_lines(&refs);
        let start = production
            .iter()
            .position(|line| line.contains("pub(crate) fn run("))
            .expect("MainThread::run is there");
        let lines: Vec<String> = production.iter().map(|line| (*line).to_owned()).collect();
        (lines, start)
    }

    /// The index one past the last line of `MainThread::run`.
    fn run_end(lines: &[String], start: usize) -> usize {
        let mut depth = 0_i64;
        for (index, line) in lines.iter().enumerate().skip(start) {
            depth += line.matches('{').count() as i64 - line.matches('}').count() as i64;
            if depth == 0 && index > start {
                return index + 1;
            }
        }
        lines.len()
    }

    #[test]
    fn the_main_loop_checks_its_awake_stretch_before_every_wait() {
        // Roadmap item 2.5, E5: the check runs right before the wait, so
        // nothing is dispatched between a long stretch and the drain's read,
        // and the stretch starts again as soon as the wait returns.
        let (lines, start) = run_lines();
        let at = |token: &str| {
            lines[start..]
                .iter()
                .position(|line| line.contains(token))
                .map(|offset| start + offset)
                .unwrap_or_else(|| panic!("{token} in MainThread::run"))
        };
        let check = at("note_if_awake_too_long(");
        let wait = at("message_loop::wait(");
        assert!(check < wait, "the check comes before the wait");
        // The wait is one line; the next code line starts the stretch again.
        let next = lines[wait + 1..]
            .iter()
            .position(|line| !line.trim().is_empty())
            .map(|offset| wait + 1 + offset)
            .expect("a code line follows the wait");
        assert_eq!(
            lines[next].trim(),
            "awake_since = tick_count();",
            "the stretch starts again right after the wait"
        );
    }

    #[test]
    fn a_long_stretch_sends_the_main_loop_back_to_the_drain_before_the_wait() {
        // Roadmap item 2.5, E5: the note made by a long stretch is read by
        // the drain, so the loop goes back to it (`continue`) with a fresh
        // stretch, and never waits on a note nobody reads. The wait has no
        // timeout.
        let (lines, start) = run_lines();
        let at = |token: &str| {
            lines[start..]
                .iter()
                .position(|line| line.contains(token))
                .map(|offset| start + offset)
                .unwrap_or_else(|| panic!("{token} in MainThread::run"))
        };
        let check = at("note_if_awake_too_long(");
        let wait = at("message_loop::wait(");
        assert!(check < wait, "the check comes before the wait");
        let between: Vec<&str> = lines[check..wait]
            .iter()
            .map(|line| line.trim())
            .filter(|line| !line.is_empty())
            .collect();
        assert_eq!(
            between[..4],
            [
                "if note_if_awake_too_long(awake_since, now) {",
                "awake_since = now;",
                "continue;",
                "}"
            ],
            "a note sends the loop back to the drain with a fresh stretch"
        );
    }

    #[test]
    fn the_main_loop_waits_once_and_never_sleeps() {
        // The loop waits once, through the shared helper, and never sleeps
        // or blocks in a wait of its own: a second wait or a sleep would
        // leave the hook callbacks undelivered for its duration.
        let (lines, start) = run_lines();
        let end = run_end(&lines, start);
        let body: Vec<&str> = lines[start..end].iter().map(String::as_str).collect();
        let banned = [
            concat!("sle", "ep("),
            concat!("MsgWaitFor", "MultipleObjectsEx("),
            concat!("GetMess", "ageW("),
            concat!("WaitFor", "SingleObject("),
            concat!("WaitFor", "MultipleObjects("),
        ];
        let sites: Vec<&str> = body
            .iter()
            .copied()
            .filter(|line| banned.iter().any(|name| line.contains(name)))
            .collect();
        assert!(
            sites.is_empty(),
            "MainThread::run waits or sleeps of its own: {sites:?}"
        );
        let waits: Vec<&str> = body
            .iter()
            .copied()
            .filter(|line| line.contains("message_loop::wait("))
            .collect();
        assert_eq!(waits.len(), 1, "MainThread::run waits once: {waits:?}");
    }

    #[test]
    fn a_switch_request_to_an_ended_main_thread_fails_at_once() {
        let handle = thread::spawn(|| {
            MainThread::new()
                .expect("the main thread is set up")
                .handle()
        })
        .join()
        .expect("the scratch thread does not panic");

        let begun = Instant::now();
        assert_eq!(
            handle.set_enabled(false),
            Err(MainThreadError::ShuttingDown)
        );
        let took = begun.elapsed();
        assert!(took < ms(100), "the request waited {took:?}");
    }

    #[test]
    fn a_request_to_a_full_queue_is_busy() {
        // The main thread's queue holds `REQUEST_CAPACITY` requests; the
        // next one is refused at once with `Busy` instead of waiting.
        let main = MainThread::new().expect("the main thread is set up");
        let handle = main.handle();
        for _ in 0..REQUEST_CAPACITY {
            handle
                .request_reinstall(reinstall_request(0))
                .expect("the queue takes the request");
        }
        assert_eq!(
            handle.request_reinstall(reinstall_request(0)).err(),
            Some(MainThreadError::Busy),
            "a full queue refuses the next request"
        );
    }

    #[test]
    fn a_request_that_nobody_answers_times_out() {
        // Nobody runs the main loop, so the request stays queued and the
        // handle gives up after `REPLY_TIMEOUT`.
        let main = MainThread::new().expect("the main thread is set up");
        let handle = main.handle();
        let begun = Instant::now();
        assert_eq!(
            handle.set_enabled(false),
            Err(MainThreadError::NoAnswer),
            "a request nobody answers times out"
        );
        assert!(
            begun.elapsed() >= REPLY_TIMEOUT,
            "the answer was waited for"
        );
    }

    /// A reinstall request of a watchdog that read `seen` on the heartbeat.
    fn reinstall_request(seen: u64) -> ReinstallRequest {
        ReinstallRequest {
            seen,
            silent_for: ms(1250),
            attempt: 1,
        }
    }

    /// Runs the main loop for `hook` on a thread of its own and returns its
    /// handle and the thread.
    fn looping(
        hook: &'static KeyboardHook,
    ) -> (
        MainThreadHandle,
        thread::JoinHandle<windows::core::Result<()>>,
    ) {
        let (ready_tx, ready) = mpsc::channel();
        let looper = thread::spawn(move || {
            let main = MainThread::new().expect("the main thread is set up");
            let _ = ready_tx.send(main.handle());
            main.run(hook)
        });
        let handle = ready
            .recv_timeout(Duration::from_secs(5))
            .expect("the loop thread is ready");
        (handle, looper)
    }

    /// Asks the loop behind `handle` for `request`, waits for its answer and
    /// ends the loop.
    fn answer_of_the_loop(
        handle: &MainThreadHandle,
        looper: thread::JoinHandle<windows::core::Result<()>>,
        request: ReinstallRequest,
    ) -> ReinstallOutcome {
        let reply = handle
            .request_reinstall(request)
            .expect("the main thread takes the request");
        let outcome = reply
            .recv_timeout(Duration::from_secs(5))
            .expect("the main thread answers within 5 s");
        handle
            .request_exit()
            .expect("the loop thread takes WM_QUIT");
        looper
            .join()
            .expect("the loop thread does not panic")
            .expect("the loop ends on WM_QUIT without an error");
        outcome
    }

    #[test]
    fn a_reinstall_request_finds_a_hook_that_answered_and_changes_nothing() {
        // Rule 3 of the anti-loop rule (cut D3): the main thread reinstalls
        // only if the heartbeat has not moved since the watchdog read it. A
        // hook that answered once the main thread was free is kept.
        let hook: &'static KeyboardHook = Box::leak(Box::new(KeyboardHook::new()));
        let (handle, looper) = looping(hook);
        hook.health().callback_seen();
        assert_eq!(
            answer_of_the_loop(&handle, looper, reinstall_request(0)),
            ReinstallOutcome::Alive
        );
        assert!(!hook.is_installed());
    }

    #[test]
    fn a_reinstall_request_for_a_hook_that_is_not_installed_installs_nothing() {
        // Through `serve` and the system installer, which panics at any call
        // under test (ruling S1): the null handle stops the reinstall first,
        // as after `uninstall` at exit or at the session end.
        let hook: &'static KeyboardHook = Box::leak(Box::new(KeyboardHook::new()));
        let (handle, looper) = looping(hook);
        assert_eq!(
            answer_of_the_loop(&handle, looper, reinstall_request(0)),
            ReinstallOutcome::NotInstalled
        );
        assert!(!hook.is_installed());
    }

    #[test]
    fn a_reinstall_request_to_an_ended_main_thread_fails_at_once() {
        let handle = thread::spawn(|| {
            MainThread::new()
                .expect("the main thread is set up")
                .handle()
        })
        .join()
        .expect("the scratch thread does not panic");

        let begun = Instant::now();
        assert_eq!(
            handle.request_reinstall(reinstall_request(0)).err(),
            Some(MainThreadError::ShuttingDown)
        );
        let took = begun.elapsed();
        assert!(took < ms(100), "the request waited {took:?}");
    }

    /// The bindings of the reinstall tests: an F13 Hold(10000) that does
    /// nothing, and an F14 `SwitchLanguage` that swallows F14 and does not
    /// repeat. No action runs: the tests never carry a decision out.
    fn reinstall_test_hook() -> KeyboardHook {
        let hook = KeyboardHook::new();
        hook.update_bindings(vec![
            f13_hold(10_000, BindAction::DoNothing).with_allow_extra_modifiers(true),
            Binding::new(KeyCombination::new(VK_F14), BindAction::SwitchLanguage)
                .with_allow_extra_modifiers(true),
        ]);
        hook
    }

    /// The tokens of the timers queued on this thread's main state.
    fn queued_tokens() -> Vec<TimerToken> {
        with_main(|main| {
            let tokens = RefCell::new(Vec::new());
            main.timers.queue.retain(&|token| {
                tokens.borrow_mut().push(token);
                true
            });
            tokens.into_inner()
        })
        .expect("the main state is free")
    }

    fn is_live(token: TimerToken) -> bool {
        with_main(|main| main.engine.is_live(token)).expect("the main state is free")
    }

    /// Arms the F13 Hold of `hook` on this thread and returns its timer.
    fn armed_hold(hook: &KeyboardHook) -> TimerToken {
        let (wparam, vk) = f13(WM_KEYDOWN);
        assert!(decide_event(hook, wparam, vk, 0).is_some());
        let tokens = queued_tokens();
        assert_eq!(tokens.len(), 1, "the F13 Hold is armed");
        tokens[0]
    }

    #[test]
    fn a_reinstall_resets_the_engine_and_keeps_the_macros() {
        // Cut D4 and D13 (Q2): after the replace the main thread drops the
        // pending gestures and reads the held keys from the OS, as `swch on`
        // does, and keeps the running macros.
        let (tx, records) = mpsc::channel::<Record>();
        let executor = Executor::start(FakeRunner::new(tx), QUEUE_CAPACITY, leaked_counters())
            .expect("the executor starts");
        let _main = MainThread::new().expect("the main thread is set up");
        let hook = reinstall_test_hook();
        hook.attach_executor(Some(executor.handle()));
        let f14 = |msg: u32| {
            decide_event(&hook, WPARAM(msg as usize), u32::from(VK_F14.0), 0)
                .expect("the F14 event reaches the engine")
        };
        assert_eq!(f14(WM_KEYDOWN).fire, [BindAction::SwitchLanguage]);
        // F14's key-up is lost while the hook is gone.
        let hold = armed_hold(&hook);
        assert_eq!(
            hook.submit(long_macro(), TargetWindow::NONE),
            Submitted::Queued
        );
        assert_eq!(next_record(&records).text(), "key F15", "the macro runs");
        wait_until("the macro waits in its Delay", || {
            executor.handle().active_runs() == 1
        });

        let (outcome, lines) = capture(|| {
            reinstall_if_silent(&hook, reinstall_request(hook.health().callbacks()), || {
                Ok(Reinstalled::Replaced {
                    old: OldHook::StillInstalled,
                })
            })
        });

        assert_eq!(outcome, ReinstallOutcome::Reinstalled);
        assert_eq!(
            hook.health().snapshot().reinstalls,
            1,
            "swch status counts it"
        );
        assert!(hook.health().snapshot().last_reinstall.is_some());
        assert!(
            !is_live(hold),
            "the Hold armed before the loss fires nothing"
        );
        assert_eq!(
            f14(WM_KEYDOWN).fire,
            [BindAction::SwitchLanguage],
            "F14, released while the hook was gone, is a press again"
        );
        thread::sleep(ms(100));
        assert_eq!(executor.handle().active_runs(), 1, "the macro still runs");
        for text in [
            "[WARN] the keyboard hook got no key event for 1250 ms while keys were typed; reinstalled it (the old hook was still installed; longest_callback_us=",
            "[INFO] state reset: the keyboard hook was reinstalled",
        ] {
            assert!(
                lines.iter().any(|line| line.contains(text)),
                "{text:?} in {lines:?}"
            );
        }
        hook.attach_executor(None);
        assert_eq!(executor.stop(), Stopped::Joined);
    }

    #[test]
    fn a_failed_reinstall_keeps_the_old_hook_and_resets_nothing() {
        let _main = MainThread::new().expect("the main thread is set up");
        let hook = reinstall_test_hook();
        let hold = armed_hold(&hook);

        let (outcome, lines) = capture(|| {
            reinstall_if_silent(&hook, reinstall_request(hook.health().callbacks()), || {
                Err(E_ACCESSDENIED.into())
            })
        });

        assert_eq!(outcome, ReinstallOutcome::Failed);
        assert!(hook.health().snapshot().last_attempt_failed);
        assert_eq!(hook.health().snapshot().reinstalls, 0);
        assert!(is_live(hold), "nothing was reset");
        assert!(
            lines.iter().any(|line| {
                line.contains("[ERROR] could not reinstall the keyboard hook (")
                    && line.contains("); the old one is kept")
            }),
            "{lines:?}"
        );
    }

    #[test]
    fn a_reinstall_that_finds_no_hook_resets_nothing() {
        let _main = MainThread::new().expect("the main thread is set up");
        let hook = reinstall_test_hook();
        let hold = armed_hold(&hook);

        let (outcome, lines) = capture(|| {
            reinstall_if_silent(&hook, reinstall_request(hook.health().callbacks()), || {
                Ok(Reinstalled::NotInstalled)
            })
        });

        assert_eq!(outcome, ReinstallOutcome::NotInstalled);
        assert!(is_live(hold), "nothing was reset");
        assert!(lines.is_empty(), "{lines:?}");
    }

    #[test]
    fn a_hook_that_answered_is_kept_without_a_replace() {
        let _main = MainThread::new().expect("the main thread is set up");
        let hook = reinstall_test_hook();
        let hold = armed_hold(&hook);
        let seen = hook.health().callbacks();
        hook.health().callback_seen();

        let (outcome, lines) = capture(|| {
            reinstall_if_silent(&hook, reinstall_request(seen), || {
                panic!("a hook that answered is not replaced")
            })
        });

        assert_eq!(outcome, ReinstallOutcome::Alive);
        assert!(is_live(hold), "nothing was reset");
        assert!(
            lines.iter().any(|line| line
                .contains("[INFO] the keyboard hook answered before its reinstall; it was kept")),
            "{lines:?}"
        );
    }
}
