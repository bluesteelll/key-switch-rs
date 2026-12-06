//! Scenario harness for the engine: a RON config, a script of key events on
//! a fake clock, and assertions on what the engine decided.
//!
//! ```ignore
//! Scenario::from_ron(r#"( bindings: [ (keys: "CapsLock", action: SwitchLanguage) ] )"#)
//!     .down("CapsLock").expect_suppressed().expect_fired(&[BindAction::SwitchLanguage])
//!     .advance_ms(80)
//!     .up("CapsLock").expect_suppressed().expect_nothing_fired();
//! ```
//!
//! Key names are parsed like the config's. The unsided modifier names press
//! the left key, because a real keyboard never reports an unsided code:
//! `"Shift"` is LShift, `"Ctrl"` LCtrl and `"Alt"` LAlt (`"Win"` already
//! parses to LWin). Use `"RShift"` and so on for the right-hand keys.
//!
//! [`FakeEnv`] models the OS key state the way Windows keeps it: a key-down
//! or key-up changes it only if the engine let the event through, or if the
//! hook never saw it ([`Scenario::down_unseen`], [`Scenario::up_unseen`],
//! [`Scenario::down_unnoticed`], [`Scenario::up_unnoticed`]), and a generic
//! modifier code reads as down while either side is. Timers
//! that the engine requests go into a [`TimerQueue`] through
//! [`Engine::start_timers`], as on the daemon's main thread, and fire during
//! [`Scenario::advance_ms`], in due order; [`Scenario::advance_ms_stalled`]
//! holds them back to model a timer that wakes late.
//!
//! The `expect_*` methods check the most recent step: a key event, or an
//! `advance_ms` together with the timers that fired during it.
//! [`Scenario::expect_masked`] and [`Scenario::expect_unmasked`] check
//! whether the engine asked for the menu mask key (`Decision::mask`, KS-12)
//! on a key event. [`Scenario::expect_down_in_windows`] checks the modelled
//! OS key state after it. A failing expectation panics with the whole
//! transcript of the scenario, and with the context set by
//! [`Scenario::with_context`], such as the seed of a generated script.
//!
//! Five checks can also run on every later step:
//! [`Scenario::check_press_symmetry`] (every auto-repeat and the key-up of a
//! press are suppressed or passed like its key-down),
//! [`Scenario::check_nothing_stuck`] (no key is down in the modelled OS
//! while the script has it up), [`Scenario::check_no_lone_key_up`] (no
//! key-up passes while the modelled OS has its key up),
//! [`Scenario::check_repeats_fire_only`] (an auto-repeat fires only actions
//! from a given list) and [`Scenario::check_mask_rule`] (a key event asks
//! for the menu mask exactly when it is suppressed while Windows has Alt or
//! Win down). A timer never asks for the mask: [`Scenario::advance_ms`]
//! asserts it.
//!
//! [`Scenario::reload`] models a hot reload as the daemon's main thread
//! carries it out, in one step between two events (roadmap item 2.3): the
//! bindings are replaced and the engine is reset with
//! [`ResetReason::Reloaded`], which drops every pending gesture, chord and
//! sequence and keeps the held keys and their records.
//!
//! [`Scenario::remapping_off`] and [`Scenario::remapping_on`] model `swch
//! off` and `swch on`: each resets the engine and drops the timers the
//! reset made stale from the queue, as the daemon does. While remapping is
//! off every key event passes without reaching the engine, so the modelled
//! OS sees it, and a foreground change is a script error, because the
//! adapter does not report one then.
//!
//! [`Scenario::session_locked`], [`Scenario::session_unlocked`],
//! [`Scenario::desktop_switched_away`] and
//! [`Scenario::desktop_switched_back`] model the input signals the daemon's
//! main thread notes (roadmap item 2.3), through [`InputSignal::reset`] as
//! the daemon's drain does: a lock or a switch to another desktop resets
//! the engine with [`ResetReason::InputLeft`], and the two signals that
//! input came back reset nothing. Like a foreground change, each is a
//! script error while remapping is off.
//!
//! [`Scenario::down_generic`] and [`Scenario::up_generic`] model another
//! program's injected generic modifier codes (`VK_SHIFT`), which the engine
//! decides and Windows applies to a side; the modelled OS takes the left
//! key. [`Scenario::daemon_injects_down`] and
//! [`Scenario::daemon_injects_up`] model the daemon's own sentinel-tagged
//! events, which the engine only follows (roadmap item 2.5).
//! [`Scenario::down_swallowed_later`], [`Scenario::repeat_swallowed_later`]
//! and [`Scenario::up_swallowed_later`] model a hook after the daemon's in
//! the chain that swallows an event the daemon passed, so Windows never
//! applies it.
//!
//! [`Scenario::hook_reinstalled`] models the reset after the hook watchdog
//! had the keyboard hook reinstalled (roadmap item 2.4): the engine is reset
//! with [`ResetReason::HookReinstalled`], which reads the held keys from the
//! OS as `swch on` does.
//!
//! The daemon's main thread reads the modifiers from the OS key state
//! between key events, in its drain, when something could have hidden a key
//! event since its last read (`Engine::resync_if_due`, roadmap item 2.5).
//! The scenario drains wherever that thread would: once at the start,
//! before any key event (the read of the daemon's start), and after a key
//! event while remapping is on, a foreground change, an input signal,
//! `swch on`, a hook reinstall, a reload, an [`Scenario::advance_ms`] that
//! fired a timer, a note of hidden input ([`Scenario::hidden_input_noted`])
//! and a noticed unseen event. An event the hook did not see is noticed
//! ([`Scenario::up_unseen`], [`Scenario::down_unseen`]: a source such as a
//! foreground change or a refused callback noted it, so the next read is
//! due) or unnoticed ([`Scenario::up_unnoticed`],
//! [`Scenario::down_unnoticed`]: nothing the daemon notices came after it,
//! so no read is due). The scenario does not drain after an unnoticed
//! event, [`Scenario::advance_ms_stalled`], [`Scenario::lose_timers`] or
//! [`Scenario::remapping_off`].

use std::cell::RefCell;
use std::collections::HashMap;
use std::fmt::Write as _;
use std::time::{Duration, Instant};

use windows::Win32::UI::Input::KeyboardAndMouse::*;

use super::{
    Decision, Engine, Env, InputSignal, KeyDirection, KeyEvent, ResetReason, Scheduler, TimerQueue,
    TimerToken, sort_by_specificity,
};
use crate::config::{from_ron_str, from_ron_str_with_hotkeys};
use crate::core::windows_actions::BindAction;
use crate::data::binding::Binding;
use crate::data::key_combination::KeyCombination;
use crate::data::key_spec::KeySpec;
use crate::data::vk_name::parse_vk;

/// An [`Env`] with a hand-driven clock, a modelled OS key state and a
/// configurable foreground window.
pub(crate) struct FakeEnv {
    now: Instant,
    /// What the OS believes is held, by physical (sided) code.
    os_down: [bool; 256],
    app: Option<String>,
    title: Option<String>,
}

impl FakeEnv {
    pub(crate) fn new() -> Self {
        Self {
            now: Instant::now(),
            os_down: [false; 256],
            app: None,
            title: None,
        }
    }

    fn os_down(&self, vk: VIRTUAL_KEY) -> bool {
        self.os_down.get(vk.0 as usize).copied().unwrap_or(false)
    }
}

impl Env for FakeEnv {
    fn now(&self) -> Instant {
        self.now
    }

    fn os_key_down(&self, vk: VIRTUAL_KEY) -> bool {
        match vk {
            VK_SHIFT => self.os_down(VK_LSHIFT) || self.os_down(VK_RSHIFT),
            VK_CONTROL => self.os_down(VK_LCONTROL) || self.os_down(VK_RCONTROL),
            VK_MENU => self.os_down(VK_LMENU) || self.os_down(VK_RMENU),
            other => self.os_down(other),
        }
    }

    fn foreground_app(&self) -> Option<&str> {
        self.app.as_deref()
    }

    fn foreground_title(&self) -> Option<&str> {
        self.title.as_deref()
    }
}

/// The physical key a scenario presses for `name`.
fn physical_key(name: &str) -> VIRTUAL_KEY {
    let vk = parse_vk(name).unwrap_or_else(|| panic!("scenario: unknown key name {name:?}"));
    let vk = match vk {
        VK_SHIFT => VK_LSHIFT,
        VK_CONTROL => VK_LCONTROL,
        VK_MENU => VK_LMENU,
        other => other,
    };
    assert!(vk.0 < 256, "scenario: key {name:?} has no 8-bit code");
    vk
}

/// The Alt and Win keys, by physical code, whose being down in Windows makes
/// a swallowed key event ask for the menu mask key (KS-12).
const ALT_AND_WIN: [VIRTUAL_KEY; 4] = [VK_LMENU, VK_RMENU, VK_LWIN, VK_RWIN];

/// One step of a scenario and what the engine decided for it.
pub(crate) struct Step {
    pub(crate) label: String,
    /// `None` for steps that are not key events (`advance_ms`).
    pub(crate) suppressed: Option<bool>,
    /// Whether the engine asked for the menu mask key; `None` for steps
    /// that are not key events.
    pub(crate) masked: Option<bool>,
    pub(crate) fired: Vec<BindAction>,
    /// The tokens this step's decision asked for.
    pub(crate) armed: Vec<TimerToken>,
    /// The tokens whose timers this step ran.
    pub(crate) fired_tokens: Vec<TimerToken>,
    /// The identities the engine's gestures consumed by a fire in this
    /// step, in the order their actions were pushed.
    pub(crate) consumed: Vec<(u16, u64)>,
}

/// A scripted run of the engine. See the [module documentation](self).
pub(crate) struct Scenario {
    engine: Engine,
    bindings: Vec<Binding>,
    env: FakeEnv,
    start: Instant,
    /// Keys the scenario holds physically, to catch scripts that release a
    /// key they never pressed or repeat a key that is up.
    held: [bool; 256],
    timers: TimerQueue,
    steps: Vec<Step>,
    /// The tokens the step being recorded asked for; moved into the step.
    armed: Vec<TimerToken>,
    /// The tokens whose timers the step being recorded ran; moved into it.
    fired_tokens: Vec<TimerToken>,
    /// The tokens armed on an auto-repeat, and the tokens armed by a timer
    /// that ran from one of them; see
    /// [`check_repeats_fire_only`](Self::check_repeats_fire_only).
    tainted: Vec<TimerToken>,
    /// Whether the step being recorded is a key-down, for the press
    /// numbers of the KS-25 check.
    step_key_down: bool,
    /// The KS-25 check of
    /// [`check_one_gesture_per_press`](Self::check_one_gesture_per_press),
    /// when it is on.
    gesture_check: Option<GestureCheck>,
    /// Scratch for the identities the engine's gestures hold after a step.
    after_ids: Vec<(u16, u64)>,
    /// Printed under a failure message.
    context: Option<String>,
    /// Whether [`check_press_symmetry`](Self::check_press_symmetry) is on.
    check_symmetry: bool,
    /// With the symmetry check on: whether the key-down of each key's
    /// current press was suppressed, `None` for a key with no checked press.
    press_suppressed: [Option<bool>; 256],
    /// Whether [`check_nothing_stuck`](Self::check_nothing_stuck) is on.
    check_stuck: bool,
    /// With [`check_repeats_fire_only`](Self::check_repeats_fire_only) on:
    /// the actions an auto-repeat may fire.
    repeat_fire_allowed: Option<Vec<BindAction>>,
    /// Whether [`check_mask_rule`](Self::check_mask_rule) is on.
    check_mask: bool,
    /// Whether [`check_no_lone_key_up`](Self::check_no_lone_key_up) is on.
    check_lone: bool,
    /// Whether remapping is on; see [`remapping_off`](Self::remapping_off).
    enabled: bool,
    /// The main thread's notes of hidden input so far, which its drain
    /// hands to the engine; see [`hidden_input_noted`](Self::hidden_input_noted).
    notes: u64,
}

impl Scenario {
    /// Loads `text` like a `config.ron` (auto-blockers included, so avoid
    /// `block_original_combo`, which reads the registry; use
    /// [`from_ron_with_language_hotkey`](Self::from_ron_with_language_hotkey)
    /// instead) and starts at +0 ms with nothing held and no foreground
    /// window.
    pub(crate) fn from_ron(text: &str) -> Self {
        let bindings =
            from_ron_str(text).unwrap_or_else(|e| panic!("scenario: config does not load: {e}"));
        Self::with_bindings(bindings)
    }

    /// Like [`from_ron`](Self::from_ron), with `keys` standing in for the
    /// Windows language hotkey that `block_original_combo` reads from the
    /// registry. No other action has a hotkey.
    pub(crate) fn from_ron_with_language_hotkey(text: &str, keys: &[VIRTUAL_KEY]) -> Self {
        let hotkey = KeyCombination::from_keys(keys.iter().copied());
        let language_hotkey = move |action: &BindAction| match action {
            BindAction::SwitchLanguage | BindAction::SwitchLanguageBackward => Some(hotkey.clone()),
            _ => None,
        };
        let bindings = from_ron_str_with_hotkeys(text, &language_hotkey)
            .unwrap_or_else(|e| panic!("scenario: config does not load: {e}"));
        Self::with_bindings(bindings)
    }

    /// Starts from a ready-made binding list, sorted like a hot reload does,
    /// and drains once, as the daemon's main thread does before its first
    /// key event.
    pub(crate) fn with_bindings(mut bindings: Vec<Binding>) -> Self {
        sort_by_specificity(&mut bindings);
        let env = FakeEnv::new();
        let mut scenario = Self {
            engine: Engine::new(),
            bindings,
            start: env.now,
            env,
            held: [false; 256],
            timers: TimerQueue::new(),
            steps: Vec::new(),
            armed: Vec::new(),
            fired_tokens: Vec::new(),
            tainted: Vec::new(),
            step_key_down: false,
            gesture_check: None,
            after_ids: Vec::new(),
            context: None,
            check_symmetry: false,
            press_suppressed: [None; 256],
            check_stuck: false,
            repeat_fire_allowed: None,
            check_mask: false,
            check_lone: false,
            enabled: true,
            notes: 0,
        };
        scenario.drain();
        scenario
    }

    /// Sets a line printed with any failure, after the failure message.
    pub(crate) fn with_context(mut self, context: impl Into<String>) -> Self {
        self.context = Some(context.into());
        self
    }

    /// From now on, every auto-repeat and the key-up of a press must be
    /// suppressed exactly when its key-down was. A press whose key-down came
    /// before this call is not checked.
    pub(crate) fn check_press_symmetry(mut self) -> Self {
        self.check_symmetry = true;
        self
    }

    /// From now on, every step is followed by
    /// [`expect_nothing_stuck`](Self::expect_nothing_stuck).
    pub(crate) fn check_nothing_stuck(mut self) -> Self {
        self.check_stuck = true;
        self
    }

    /// From now on, every [`repeat`](Self::repeat) step may fire only
    /// actions contained in `allowed`.
    pub(crate) fn check_repeats_fire_only(mut self, allowed: &[BindAction]) -> Self {
        self.repeat_fire_allowed = Some(allowed.to_vec());
        self
    }

    /// From now on, every key event must ask for the menu mask key exactly
    /// when it is suppressed while the modelled OS has an Alt or Win key
    /// down (KS-12). The oracle reads the modelled OS, not the engine's
    /// records. A `MaskOnly` auto-blocker masks events it lets through, so
    /// do not combine this check with one.
    pub(crate) fn check_mask_rule(mut self) -> Self {
        self.check_mask = true;
        self
    }

    /// From now on, every key-up that passes while remapping is on must
    /// find its key down in the modelled OS before the event: no key-up
    /// reaches Windows without its key-down (the lone key-up of the KS-06
    /// status, roadmap item 2.3). While remapping is off every event passes
    /// unread, so a key swallowed before `swch off` and released while off
    /// is not checked (known issue 59).
    pub(crate) fn check_no_lone_key_up(mut self) -> Self {
        self.check_lone = true;
        self
    }

    /// From now on, every gesture fire must name a press of its own: the
    /// press it consumed must be gone after the step, and no press number
    /// may appear twice among the fires (KS-25). `markers` names the marker
    /// action of every deferred binding and the keys of that binding; a
    /// fire that equals no marker is no gesture fire and is not examined.
    pub(crate) fn check_one_gesture_per_press(
        mut self,
        markers: Vec<(BindAction, Vec<KeySpec>)>,
    ) -> Self {
        self.gesture_check = Some(GestureCheck {
            markers,
            records_seen: Vec::new(),
            press_no: HashMap::new(),
            fired_presses: HashMap::new(),
            next_no: 0,
        });
        self
    }

    /// Every step so far, in order.
    pub(crate) fn steps(&self) -> &[Step] {
        &self.steps
    }

    /// Replaces the bindings with those of `text`, loaded like
    /// [`from_ron`](Self::from_ron) and sorted, as a hot reload does through
    /// `KeyboardHook::update_bindings`, and resets the engine with
    /// [`ResetReason::Reloaded`], dropping the timers that made stale, as the
    /// daemon's main thread does in the same step.
    #[track_caller]
    pub(crate) fn reload(mut self, text: &str) -> Self {
        let mut bindings =
            from_ron_str(text).unwrap_or_else(|e| panic!("scenario: config does not load: {e}"));
        sort_by_specificity(&mut bindings);
        self.bindings = bindings;
        self.engine.reset(&self.env, ResetReason::Reloaded);
        self.drop_stale_timers();
        self.drain();
        let label = format!("reload at {}", self.clock());
        self.push_step(label, None, None, Vec::new());
        self
    }

    /// Sets the foreground window that `when:` conditions see.
    pub(crate) fn foreground(mut self, app: &str, title: &str) -> Self {
        self.env.app = Some(app.to_owned());
        self.env.title = Some(title.to_owned());
        self
    }

    /// Presses `key`, which must be up.
    #[track_caller]
    pub(crate) fn down(self, key: &str) -> Self {
        if self.is_held(key) {
            self.fail(&format!("down {key}: the key is already held; use repeat"));
        }
        self.key_event(key, KeyDirection::Down, "down")
    }

    /// Sends an auto-repeat key-down for `key`, which must be held.
    #[track_caller]
    pub(crate) fn repeat(self, key: &str) -> Self {
        if !self.is_held(key) {
            self.fail(&format!("repeat {key}: the key is not held"));
        }
        self.key_event(key, KeyDirection::Down, "repeat")
    }

    /// Releases `key`, which must be held.
    #[track_caller]
    pub(crate) fn up(self, key: &str) -> Self {
        if !self.is_held(key) {
            self.fail(&format!("up {key}: the key is not held"));
        }
        self.key_event(key, KeyDirection::Up, "up")
    }

    /// Releases `key` without the hook seeing it, as when the key-up goes to
    /// the secure desktop: the OS key state changes, the engine is not told.
    /// An event the hook did not see, which a source noticed (roadmap item
    /// 2.5): the main thread reads the modifiers at its next drain.
    #[track_caller]
    pub(crate) fn up_unseen(self, key: &str) -> Self {
        self.release_unseen(key, true)
    }

    /// Releases `key` as [`up_unseen`](Self::up_unseen) does, with nothing
    /// the daemon notices after it (roadmap item 2.5): no read is due.
    #[track_caller]
    pub(crate) fn up_unnoticed(self, key: &str) -> Self {
        self.release_unseen(key, false)
    }

    #[track_caller]
    fn release_unseen(mut self, key: &str, noticed: bool) -> Self {
        let step = if noticed { "up_unseen" } else { "up_unnoticed" };
        if !self.is_held(key) {
            self.fail(&format!("{step} {key}: the key is not held"));
        }
        let vk = physical_key(key);
        self.held[vk.0 as usize] = false;
        self.env.os_down[vk.0 as usize] = false;
        self.press_suppressed[vk.0 as usize] = None;
        let label = format!("up {key} {} at {}", unseen_how(noticed), self.clock());
        if noticed {
            self.note_hidden_input();
        }
        self.push_step(label, None, None, Vec::new());
        self
    }

    /// Presses `key` without the hook seeing it, as when it went down while
    /// remapping was off or before the daemon started: the OS key state
    /// changes, the engine is not told. Windows saw this key-down, so the
    /// symmetry check counts the press as passed. An event the hook did not
    /// see, which a source noticed (roadmap item 2.5): the main thread reads
    /// the modifiers at its next drain.
    #[track_caller]
    pub(crate) fn down_unseen(self, key: &str) -> Self {
        self.press_unseen(key, true)
    }

    /// Presses `key` as [`down_unseen`](Self::down_unseen) does, with
    /// nothing the daemon notices after it (roadmap item 2.5): no read is
    /// due.
    #[track_caller]
    pub(crate) fn down_unnoticed(self, key: &str) -> Self {
        self.press_unseen(key, false)
    }

    #[track_caller]
    fn press_unseen(mut self, key: &str, noticed: bool) -> Self {
        let step = if noticed {
            "down_unseen"
        } else {
            "down_unnoticed"
        };
        if self.is_held(key) {
            self.fail(&format!("{step} {key}: the key is already held"));
        }
        let vk = physical_key(key);
        self.held[vk.0 as usize] = true;
        self.env.os_down[vk.0 as usize] = true;
        if self.check_symmetry {
            self.press_suppressed[vk.0 as usize] = Some(false);
        }
        let label = format!("down {key} {} at {}", unseen_how(noticed), self.clock());
        if noticed {
            self.note_hidden_input();
        }
        self.push_step(label, None, None, Vec::new());
        self
    }

    /// A source the daemon has besides the engine noticed that a key event
    /// may have gone past the hook (roadmap item 2.5): a callback that found
    /// the main state busy or ended late, a stretch away from the messages,
    /// a gap the hook watchdog saw, a desktop switch to where Windows would
    /// not say. The main thread reads the modifiers at its drain.
    #[track_caller]
    pub(crate) fn hidden_input_noted(mut self) -> Self {
        self.note_hidden_input();
        let label = format!("hidden input noted at {}", self.clock());
        self.push_step(label, None, None, Vec::new());
        self
    }

    /// One more note of hidden input, and the drain that follows it.
    fn note_hidden_input(&mut self) {
        self.notes += 1;
        self.drain();
    }

    /// The main thread's drain: its read of the modifiers, if one is due.
    /// None while remapping is off, as `MainState::resync_if_due` reads
    /// none then.
    fn drain(&mut self) {
        if self.enabled {
            let _ = self.engine.resync_if_due(&self.env, self.notes);
        }
    }

    /// Reports a foreground window change to the engine.
    #[track_caller]
    pub(crate) fn foreground_changed(mut self) -> Self {
        if !self.enabled {
            self.fail(&format!(
                "foreground change at {}: the adapter reports none while remapping is off",
                self.clock()
            ));
        }
        self.engine.on_foreground_changed();
        self.drain();
        let label = format!("foreground change at {}", self.clock());
        self.push_step(label, None, None, Vec::new());
        self
    }

    /// The session was locked (`WTS_SESSION_LOCK`): keyboard input leaves
    /// this desktop, and the engine is reset as the daemon's main thread
    /// resets it. The script then releases the keys held there with
    /// [`up_unseen`](Self::up_unseen).
    #[track_caller]
    pub(crate) fn session_locked(self) -> Self {
        self.input_signal(InputSignal::SessionLocked)
    }

    /// The session was unlocked (`WTS_SESSION_UNLOCK`): keyboard input is
    /// back on this desktop.
    #[track_caller]
    pub(crate) fn session_unlocked(self) -> Self {
        self.input_signal(InputSignal::SessionUnlocked)
    }

    /// Keyboard input switched to another desktop
    /// (`EVENT_SYSTEM_DESKTOPSWITCH` while another desktop has input: the
    /// Ctrl+Alt+Del screen, a UAC prompt on the secure desktop).
    #[track_caller]
    pub(crate) fn desktop_switched_away(self) -> Self {
        self.input_signal(InputSignal::DesktopSwitchedAway)
    }

    /// Keyboard input switched back to this desktop.
    #[track_caller]
    pub(crate) fn desktop_switched_back(self) -> Self {
        self.input_signal(InputSignal::DesktopSwitchedBack)
    }

    /// One input signal, which resets the engine as the main thread's
    /// drain does: [`InputSignal::reset`] decides, and a signal that input
    /// came back makes the drain read the modifiers (roadmap item 2.5).
    /// Like a foreground change, a script error while remapping is off: the
    /// daemon drops the signals then.
    #[track_caller]
    fn input_signal(mut self, signal: InputSignal) -> Self {
        if !self.enabled {
            self.fail(&format!(
                "{signal} at {}: the daemon acts on none while remapping is off",
                self.clock()
            ));
        }
        if let Some(reason) = signal.reset() {
            self.engine.reset(&self.env, reason);
            self.drop_stale_timers();
        }
        if signal.input_returned() {
            self.engine.input_returned();
        }
        self.drain();
        let label = format!("{signal} at {}", self.clock());
        self.push_step(label, None, None, Vec::new());
        self
    }

    /// Turns remapping off, as `swch off` does: the engine is reset, and
    /// until [`remapping_on`](Self::remapping_on) every key event passes
    /// without reaching it. The symmetry check forgets every press: a key
    /// swallowed before this step and released while remapping is off gives
    /// Windows a lone key-up, on purpose.
    #[track_caller]
    pub(crate) fn remapping_off(mut self) -> Self {
        if !self.enabled {
            self.fail(&format!(
                "remapping off at {}: remapping is already off",
                self.clock()
            ));
        }
        self.engine.reset(&self.env, ResetReason::RemappingSwitched);
        self.drop_stale_timers();
        self.enabled = false;
        self.press_suppressed = [None; 256];
        let label = format!("remapping off at {}", self.clock());
        self.push_step(label, None, None, Vec::new());
        self
    }

    /// Turns remapping back on, as `swch on` does: the engine is reset and
    /// decides every later key event again. A press the symmetry check
    /// recorded while remapping was off stays on record: Windows saw that
    /// key-down, so its repeats and its key-up must still pass.
    #[track_caller]
    pub(crate) fn remapping_on(mut self) -> Self {
        if self.enabled {
            self.fail(&format!(
                "remapping on at {}: remapping is already on",
                self.clock()
            ));
        }
        self.engine.reset(&self.env, ResetReason::RemappingSwitched);
        self.drop_stale_timers();
        self.enabled = true;
        self.drain();
        let label = format!("remapping on at {}", self.clock());
        self.push_step(label, None, None, Vec::new());
        self
    }

    /// The keyboard hook was reinstalled after Windows had removed it, as
    /// the hook watchdog has the main thread do (roadmap item 2.4): the
    /// engine is reset with [`ResetReason::HookReinstalled`], which reads the
    /// held keys from the OS, and the timers the reset made stale are
    /// dropped. The script models the keys typed while the hook was gone
    /// with [`down_unseen`](Self::down_unseen) and
    /// [`up_unseen`](Self::up_unseen).
    #[track_caller]
    pub(crate) fn hook_reinstalled(mut self) -> Self {
        self.engine.reset(&self.env, ResetReason::HookReinstalled);
        self.drop_stale_timers();
        self.drain();
        let label = format!("keyboard hook reinstalled at {}", self.clock());
        self.push_step(label, None, None, Vec::new());
        self
    }

    /// Moves the clock forward by `ms`, firing every timer that falls due on
    /// the way, earliest first, with the clock set to its due time.
    #[track_caller]
    pub(crate) fn advance_ms(mut self, ms: u64) -> Self {
        let target = self.env.now + Duration::from_millis(ms);
        let mut fired = Vec::new();
        let mut woke = false;
        let mut from_tainted = false;
        while let Some(timer) = self.timers.take_due(target) {
            woke = true;
            self.fired_tokens.push(timer.token);
            let tainted = self.tainted.contains(&timer.token);
            from_tainted |= tainted;
            self.env.now = self.env.now.max(timer.due);
            let decision = self.engine.on_timer(timer.token);
            assert!(!decision.suppress, "a timer has no event to suppress");
            assert!(!decision.mask, "a timer has no event to mask");
            if tainted {
                // A timer armed on an auto-repeat hands its taint on to
                // the timers its own decision asks for.
                self.tainted
                    .extend(decision.timers.iter().map(|request| request.token));
            }
            self.engine.start_timers(decision.timers, &mut self.timers);
            fired.extend(decision.fire);
        }
        self.env.now = target;
        // The main thread drains after a timer that woke it.
        if woke {
            self.drain();
        }
        let label = format!("advance {ms} ms to {}", self.clock());
        if from_tainted
            && let Some(allowed) = &self.repeat_fire_allowed
            && fired.iter().any(|action| !allowed.contains(action))
        {
            self.fail(&format!(
                "{label}: fired {fired:?} from a timer armed on an auto-repeat; only {allowed:?} may fire on one"
            ));
        }
        self.push_step(label, None, None, fired);
        self
    }

    /// Moves the clock forward by `ms` without firing any timer, as when a
    /// timer thread wakes late. The next [`advance_ms`](Self::advance_ms)
    /// fires every timer that fell due in the meantime, at its own clock.
    #[track_caller]
    pub(crate) fn advance_ms_stalled(mut self, ms: u64) -> Self {
        self.env.now += Duration::from_millis(ms);
        let label = format!("advance {ms} ms to {}, timers stalled", self.clock());
        self.push_step(label, None, None, Vec::new());
        self
    }

    /// Drops every timer that has not fired yet, as when the caller cannot
    /// start them, and tells the engine through [`Engine::forget_timer`].
    #[track_caller]
    pub(crate) fn lose_timers(mut self) -> Self {
        let lost = RefCell::new(Vec::new());
        self.timers.retain(&|token| {
            lost.borrow_mut().push(token);
            false
        });
        for token in lost.into_inner() {
            self.engine.forget_timer(token);
        }
        let label = format!("timers lost at {}", self.clock());
        self.push_step(label, None, None, Vec::new());
        self
    }

    /// The last key event was swallowed.
    #[track_caller]
    pub(crate) fn expect_suppressed(self) -> Self {
        self.expect_suppression(true)
    }

    /// The last key event was passed on to the OS.
    #[track_caller]
    pub(crate) fn expect_passed(self) -> Self {
        self.expect_suppression(false)
    }

    /// The engine asked for the menu mask key on the last key event.
    #[track_caller]
    pub(crate) fn expect_masked(self) -> Self {
        self.expect_mask(true)
    }

    /// The engine did not ask for the menu mask key on the last key event.
    #[track_caller]
    pub(crate) fn expect_unmasked(self) -> Self {
        self.expect_mask(false)
    }

    /// The last step fired exactly `expected`, in order.
    #[track_caller]
    pub(crate) fn expect_fired(self, expected: &[BindAction]) -> Self {
        let step = self.last_step();
        if step.fired != expected {
            let message = format!(
                "{}: expected to fire {expected:?}, fired {:?}",
                step.label, step.fired
            );
            self.fail(&message);
        }
        self
    }

    /// The last step fired nothing.
    #[track_caller]
    pub(crate) fn expect_nothing_fired(self) -> Self {
        self.expect_fired(&[])
    }

    /// Every step so far fired exactly `expected` between them, in order.
    #[track_caller]
    pub(crate) fn expect_total_fired(self, expected: &[BindAction]) -> Self {
        let total: Vec<&BindAction> = self.steps.iter().flat_map(|s| &s.fired).collect();
        let expected: Vec<&BindAction> = expected.iter().collect();
        if total != expected {
            self.fail(&format!(
                "expected the scenario to fire {expected:?} in total, it fired {total:?}"
            ));
        }
        self
    }

    /// No key is down in the modelled OS while the script has it up: every
    /// key-down that reached Windows has had its key-up reach it too.
    #[track_caller]
    pub(crate) fn expect_nothing_stuck(self) -> Self {
        self.fail_if_stuck();
        self
    }

    /// The modelled OS has `key` down now, as when a modifier the engine let
    /// through is still held while another key goes down.
    #[track_caller]
    pub(crate) fn expect_down_in_windows(self, key: &str) -> Self {
        if !self.env.os_down(physical_key(key)) {
            let label = &self.last_step().label;
            self.fail(&format!("{label}: {key} is not down in Windows"));
        }
        self
    }

    /// Another program's key-down of the generic modifier code that `name`
    /// names (`"Shift"` `VK_SHIFT`, `"Ctrl"` `VK_CONTROL`, `"Alt"`
    /// `VK_MENU`), which the engine decides (roadmap item 2.5). Windows
    /// applies a passed one to a side the event does not name; the modelled
    /// OS applies it to the left key, since which side does not matter to a
    /// scenario, and `held` and the lone key-up check follow the left key,
    /// which must be up.
    #[track_caller]
    pub(crate) fn down_generic(self, name: &str) -> Self {
        let code = generic_code(name);
        if self.is_held(name) {
            self.fail(&format!("down_generic {name}: the key is already held"));
        }
        self.key_event_of(name, code, KeyDirection::Down, "down", false)
    }

    /// Another program's key-up of the generic code of `name`, which the
    /// engine decides; see [`down_generic`](Self::down_generic).
    #[track_caller]
    pub(crate) fn up_generic(self, name: &str) -> Self {
        let code = generic_code(name);
        if !self.is_held(name) {
            self.fail(&format!("up_generic {name}: the key is not held"));
        }
        self.key_event_of(name, code, KeyDirection::Up, "up", false)
    }

    /// Another program's key-up of the generic code of `name`, which the
    /// hook did not see, with nothing the daemon notices after it: Windows
    /// takes the left key up, the engine is not told; see
    /// [`down_generic`](Self::down_generic).
    #[track_caller]
    pub(crate) fn up_generic_unnoticed(self, name: &str) -> Self {
        let _ = generic_code(name);
        self.release_unseen(name, false)
    }

    /// Presses `key`, which must be up, as [`down`](Self::down) does, with
    /// a hook after the daemon's in the chain that swallows the key-down if
    /// the daemon passes it (roadmap item 2.5): an AutoHotkey remap or a
    /// Win-key blocker started before the daemon. Windows then never applies
    /// it, and the modelled OS does not change.
    #[track_caller]
    pub(crate) fn down_swallowed_later(self, key: &str) -> Self {
        if self.is_held(key) {
            self.fail(&format!(
                "down_swallowed_later {key}: the key is already held; use repeat_swallowed_later"
            ));
        }
        let code = physical_key(key);
        self.key_event_of(key, code, KeyDirection::Down, "down", true)
    }

    /// An auto-repeat of the held `key` that a later hook swallows if the
    /// daemon passes it; see [`down_swallowed_later`](Self::down_swallowed_later).
    #[track_caller]
    pub(crate) fn repeat_swallowed_later(self, key: &str) -> Self {
        if !self.is_held(key) {
            self.fail(&format!(
                "repeat_swallowed_later {key}: the key is not held"
            ));
        }
        let code = physical_key(key);
        self.key_event_of(key, code, KeyDirection::Down, "repeat", true)
    }

    /// Releases the held `key`, with a later hook that swallows the key-up
    /// if the daemon passes it, so the lone key-up check does not apply;
    /// see [`down_swallowed_later`](Self::down_swallowed_later).
    #[track_caller]
    pub(crate) fn up_swallowed_later(self, key: &str) -> Self {
        if !self.is_held(key) {
            self.fail(&format!("up_swallowed_later {key}: the key is not held"));
        }
        let code = physical_key(key);
        self.key_event_of(key, code, KeyDirection::Up, "up", true)
    }

    /// The daemon's own injected key-down of `key`, tagged with the
    /// sentinel: the adapter passes it undecided, the engine follows a
    /// modifier ([`Engine::track_injected`], roadmap item 2.5), and Windows
    /// applies it. `held` follows it, so that the stuck check counts the key
    /// as held; no lone key-up or symmetry check applies. The main thread
    /// drains after it.
    #[track_caller]
    pub(crate) fn daemon_injects_down(self, key: &str) -> Self {
        self.daemon_injects(key, KeyDirection::Down)
    }

    /// The daemon's own injected key-up of `key`; see
    /// [`daemon_injects_down`](Self::daemon_injects_down).
    #[track_caller]
    pub(crate) fn daemon_injects_up(self, key: &str) -> Self {
        self.daemon_injects(key, KeyDirection::Up)
    }

    #[track_caller]
    fn daemon_injects(mut self, key: &str, direction: KeyDirection) -> Self {
        let vk = physical_key(key);
        let down = direction == KeyDirection::Down;
        if self.enabled {
            self.engine.track_injected(KeyEvent { vk, direction });
        }
        self.env.os_down[vk.0 as usize] = down;
        self.held[vk.0 as usize] = down;
        let what = if down { "down" } else { "up" };
        let label = format!("the daemon injects {what} {key} at {}", self.clock());
        self.drain();
        self.push_step(label, None, None, Vec::new());
        self
    }

    #[track_caller]
    fn key_event(self, key: &str, direction: KeyDirection, what: &str) -> Self {
        let code = physical_key(key);
        self.key_event_of(key, code, direction, what, false)
    }

    /// One key event of `code`, which the engine decides while remapping is
    /// on; the modelled OS, `held` and the checks follow the physical key of
    /// `key`, which is `code` but for a generic modifier code. With
    /// `swallowed_later`, a hook after the daemon's swallows the event if the
    /// daemon passes it: the modelled OS does not change, and no lone key-up
    /// is possible.
    #[track_caller]
    fn key_event_of(
        mut self,
        key: &str,
        code: VIRTUAL_KEY,
        direction: KeyDirection,
        what: &str,
        swallowed_later: bool,
    ) -> Self {
        let vk = physical_key(key);
        let decision = if self.enabled {
            self.engine.on_key(
                KeyEvent {
                    vk: code,
                    direction,
                },
                &self.bindings,
                &self.env,
            )
        } else {
            // While remapping is off the adapter passes every event without
            // asking the engine.
            Decision::default()
        };
        let suppressed = decision.suppress;
        let masked = decision.mask;
        let down = direction == KeyDirection::Down;
        // A later hook in the chain swallows what the daemon passes.
        let applied = !suppressed && !swallowed_later;
        let lone = self.check_lone && self.enabled && !down && applied && !self.env.os_down(vk);
        // The OS only learns about events the hooks pass on.
        if applied {
            self.env.os_down[vk.0 as usize] = down;
        }
        self.held[vk.0 as usize] = down;
        let generic = if code == vk { "" } else { " (generic code)" };
        let later = if swallowed_later && !suppressed {
            ", swallowed by a later hook"
        } else {
            ""
        };
        let label = format!("{what} {key}{generic} at {}{later}", self.clock());
        let Decision { fire, timers, .. } = decision;
        self.armed
            .extend(timers.iter().map(|request| request.token));
        if what == "repeat" {
            self.tainted
                .extend(timers.iter().map(|request| request.token));
        }
        self.step_key_down = down && what == "down";
        self.engine.start_timers(timers, &mut self.timers);
        // The main thread drains after the callback returned.
        self.drain();
        self.push_step(label, Some(suppressed), Some(masked), fire);
        if lone {
            let label = &self.last_step().label;
            self.fail(&format!("{label}: Windows got a lone key-up of {key}"));
        }
        if self.check_symmetry {
            self.check_press(vk, key, what, suppressed);
        }
        if what == "repeat" {
            self.check_repeat_fire();
        }
        if self.check_mask {
            self.check_mask_of(suppressed, masked);
        }
        self
    }

    /// The mask rule for the key event just recorded. A suppressed event
    /// leaves the modelled OS as it was, so reading it after the decision
    /// reads what Windows had down while the event was in the hook.
    #[track_caller]
    fn check_mask_of(&self, suppressed: bool, masked: bool) {
        let alt_or_win = ALT_AND_WIN.iter().any(|&key| self.env.os_down(key));
        let want = suppressed && alt_or_win;
        if masked != want {
            let label = &self
                .steps
                .last()
                .expect("invariant: the event was just recorded")
                .label;
            self.fail(&format!(
                "{label}: mask {masked}, the rule says {want} (suppressed {suppressed}, Alt or Win down in Windows {alt_or_win})"
            ));
        }
    }

    /// The auto-repeat check for the repeat just recorded, if it is on.
    #[track_caller]
    fn check_repeat_fire(&self) {
        let Some(allowed) = &self.repeat_fire_allowed else {
            return;
        };
        let step = self
            .steps
            .last()
            .expect("invariant: the event was just recorded");
        if step.fired.iter().any(|action| !allowed.contains(action)) {
            self.fail(&format!(
                "{}: fired {:?} on an auto-repeat; only {allowed:?} may fire on one",
                step.label, step.fired
            ));
        }
    }

    /// The symmetry check for one key event of `vk`: a key-down starts a
    /// press, and its auto-repeats and its key-up must match it.
    #[track_caller]
    fn check_press(&mut self, vk: VIRTUAL_KEY, key: &str, what: &str, suppressed: bool) {
        let index = vk.0 as usize;
        if what == "down" {
            self.press_suppressed[index] = Some(suppressed);
            return;
        }
        if let Some(down) = self.press_suppressed[index]
            && down != suppressed
        {
            let label = &self
                .steps
                .last()
                .expect("invariant: the event was just recorded")
                .label;
            self.fail(&format!(
                "{label}: press of {key}: key-down {}, {what} {}",
                outcome(down),
                outcome(suppressed)
            ));
        }
        if what == "up" {
            self.press_suppressed[index] = None;
        }
    }

    /// Records a step, then runs the gesture check if it is on and the
    /// stuck check if it is on.
    #[track_caller]
    fn push_step(
        &mut self,
        label: String,
        suppressed: Option<bool>,
        masked: Option<bool>,
        fired: Vec<BindAction>,
    ) {
        let mut consumed = Vec::new();
        self.engine.take_gesture_fires(&mut consumed);
        let key_down = std::mem::take(&mut self.step_key_down);
        self.steps.push(Step {
            label,
            suppressed,
            masked,
            fired,
            armed: std::mem::take(&mut self.armed),
            fired_tokens: std::mem::take(&mut self.fired_tokens),
            consumed,
        });
        if let Some(check) = self.gesture_check.as_mut() {
            let step = self
                .steps
                .last()
                .expect("invariant: the step was just pushed");
            let result = check.examine(step, &self.engine, &mut self.after_ids, key_down);
            if let Err(message) = result {
                self.fail(&message);
            }
        }
        if self.check_stuck {
            self.fail_if_stuck();
        }
    }

    /// Fails, naming the last step, if a key is down in the modelled OS
    /// while the script has it up.
    #[track_caller]
    fn fail_if_stuck(&self) {
        if let Some(vk) = (0..256).find(|&vk| self.env.os_down[vk] && !self.held[vk]) {
            let label = self
                .steps
                .last()
                .map_or("start", |step| step.label.as_str());
            self.fail(&format!(
                "{label}: VK 0x{vk:02X} is down in Windows but physically up"
            ));
        }
    }

    /// Drops every queued timer the engine no longer waits for, as the
    /// daemon does after a reset.
    fn drop_stale_timers(&mut self) {
        let engine = &self.engine;
        self.timers.retain(&|token| engine.is_live(token));
    }

    fn is_held(&self, key: &str) -> bool {
        self.held[physical_key(key).0 as usize]
    }

    fn clock(&self) -> String {
        format!("+{} ms", (self.env.now - self.start).as_millis())
    }

    #[track_caller]
    pub(crate) fn last_step(&self) -> &Step {
        match self.steps.last() {
            Some(step) => step,
            None => self.fail("no step to check yet"),
        }
    }

    #[track_caller]
    fn expect_suppression(self, expected: bool) -> Self {
        let step = self.last_step();
        match step.suppressed {
            Some(actual) if actual == expected => {}
            Some(actual) => {
                let message = format!(
                    "{}: expected the event to be {}, it was {}",
                    step.label,
                    outcome(expected),
                    outcome(actual)
                );
                self.fail(&message);
            }
            None => {
                let message = format!("{}: not a key event, nothing to suppress", step.label);
                self.fail(&message);
            }
        }
        self
    }

    #[track_caller]
    fn expect_mask(self, expected: bool) -> Self {
        let step = self.last_step();
        let message = match step.masked {
            Some(actual) if actual == expected => return self,
            Some(_) if expected => format!("{}: expected the menu mask, got none", step.label),
            Some(_) => format!("{}: expected no menu mask, got one", step.label),
            None => format!("{}: not a key event, nothing to mask", step.label),
        };
        self.fail(&message)
    }

    #[track_caller]
    fn fail(&self, message: &str) -> ! {
        let mut transcript = String::new();
        for step in &self.steps {
            let outcome = match step.suppressed {
                Some(true) => "suppressed",
                Some(false) => "passed",
                None => "-",
            };
            let mask = if step.masked == Some(true) {
                ", masked"
            } else {
                ""
            };
            let _ = writeln!(
                transcript,
                "  {}: {outcome}{mask}, fired {:?}",
                step.label, step.fired
            );
        }
        let context = self
            .context
            .as_ref()
            .map(|context| format!("context: {context}\n"))
            .unwrap_or_default();
        panic!("scenario: {message}\n{context}transcript:\n{transcript}");
    }
}

fn outcome(suppressed: bool) -> &'static str {
    if suppressed { "suppressed" } else { "passed" }
}

/// The generic modifier code that `name` names: `VK_SHIFT`, `VK_CONTROL`
/// or `VK_MENU`.
fn generic_code(name: &str) -> VIRTUAL_KEY {
    match parse_vk(name) {
        Some(code @ (VK_SHIFT | VK_CONTROL | VK_MENU)) => code,
        _ => panic!("scenario: {name:?} names no generic modifier code"),
    }
}

/// How an event the hook did not see is labelled in the transcript.
fn unseen_how(noticed: bool) -> &'static str {
    if noticed {
        "unseen by the hook"
    } else {
        "unseen by the hook and unnoticed"
    }
}

/// How many marker fires one step may carry before the KS-25 check gives up
/// as a harness limit. The fires of a step are bounded by the engine's
/// gesture records, which the keys of a script bound.
const MAX_GESTURE_FIRES: usize = 8;

/// The state of [`Scenario::check_one_gesture_per_press`] between two steps
/// (KS-25): the identities the engine's gestures held after the last step,
/// the press number of every identity seen, and what each press number has
/// already fired.
struct GestureCheck {
    /// The marker action of every deferred binding and the keys of that
    /// binding.
    markers: Vec<(BindAction, Vec<KeySpec>)>,
    /// The identities the engine's gestures held after the previous step.
    records_seen: Vec<(u16, u64)>,
    /// The press number of every identity seen so far.
    press_no: HashMap<(u16, u64), u32>,
    /// The first action that fired for a press number.
    fired_presses: HashMap<u32, BindAction>,
    /// How many presses the key-down steps of the script have numbered.
    next_no: u32,
}

impl GestureCheck {
    /// The press number of `id`, if the harness has seen it.
    fn number_of(&self, id: (u16, u64)) -> Option<u32> {
        self.press_no.get(&id).copied()
    }

    /// Examines `step`, which was just recorded, against the records the
    /// engine's gestures hold now; `after` is scratch for those records and
    /// `key_down` says whether the step was a key-down. `Err` carries the
    /// failure message.
    fn examine(
        &mut self,
        step: &Step,
        engine: &Engine,
        after: &mut Vec<(u16, u64)>,
        key_down: bool,
    ) -> Result<(), String> {
        after.clear();
        engine.gesture_record_ids(after);
        let fires: Vec<&BindAction> = step
            .fired
            .iter()
            .filter(|action| self.markers.iter().any(|(marker, _)| marker == *action))
            .collect();
        if !fires.is_empty() {
            if fires.len() > MAX_GESTURE_FIRES {
                return Err(format!(
                    "{}: {} gesture fires in one step; the harness examines at most {MAX_GESTURE_FIRES}",
                    step.label,
                    fires.len()
                ));
            }
            let mut claimed: Vec<(u16, u64)> = Vec::new();
            // Every fire that gets past the checks below is one press
            // resolved, so the fires before the one examined are the
            // resolved ones.
            for (resolved, marker) in fires.iter().enumerate() {
                let keys = self
                    .markers
                    .iter()
                    .find(|(candidate, _)| candidate == *marker)
                    .expect("invariant: a fire that is a marker names a marker")
                    .1
                    .clone();
                // `KeySpec::accepts` takes a `VIRTUAL_KEY`, as the engine's
                // own match of a key against a group's keys does.
                let accepts =
                    |id: &(u16, u64)| keys.iter().any(|key| key.accepts(VIRTUAL_KEY(id.0)));
                let claim = step
                    .consumed
                    .iter()
                    .copied()
                    .filter(|id| !claimed.contains(id) && accepts(id))
                    .min_by_key(|id| (self.number_of(*id).unwrap_or(u32::MAX), id.1));
                let Some(identity) = claim else {
                    // The fire names no press of its own: the message comes
                    // from the candidates among the records the engine held
                    // before this step, which this binding's keys accept.
                    let candidates: Vec<(u16, u64)> =
                        self.records_seen.iter().copied().filter(accepts).collect();
                    let fired = candidates.iter().copied().find(|id| {
                        self.number_of(*id)
                            .is_some_and(|number| self.fired_presses.contains_key(&number))
                    });
                    if let Some(candidate) = fired {
                        let number = self
                            .number_of(candidate)
                            .expect("invariant: a candidate that fired has a press number");
                        let first = self
                            .fired_presses
                            .get(&number)
                            .expect("invariant: the press number fired");
                        return Err(already_fired(
                            &step.label,
                            candidate.0,
                            number,
                            first,
                            marker,
                        ));
                    }
                    if let Some(candidate) =
                        candidates.iter().copied().find(|id| after.contains(id))
                    {
                        let number = self
                            .number_of(candidate)
                            .expect("invariant: an identity seen has a press number");
                        return Err(still_waits(&step.label, marker, candidate.0, number));
                    }
                    return Err(unresolved(&step.label, fires.len(), resolved));
                };
                let Some(number) = self.number_of(identity) else {
                    // A claimed identity the harness never saw cannot occur:
                    // every fire consumes a record that existed before its
                    // call, and a step is one call.
                    return Err(unresolved(&step.label, fires.len(), resolved));
                };
                claimed.push(identity);
                if after.contains(&identity) {
                    return Err(still_waits(&step.label, marker, identity.0, number));
                }
                if let Some(first) = self.fired_presses.get(&number) {
                    return Err(already_fired(
                        &step.label,
                        identity.0,
                        number,
                        first,
                        marker,
                    ));
                }
                self.fired_presses.insert(number, (*marker).clone());
            }
        }
        // Every identity the engine holds now and the harness has not seen
        // gets a press number.
        let last_key_down = self.next_no.saturating_sub(1);
        for id in after.iter().copied() {
            if self.records_seen.contains(&id) || self.press_no.contains_key(&id) {
                continue;
            }
            let number = if key_down {
                let number = self.next_no;
                self.next_no += 1;
                number
            } else {
                // A DoubleTap window that re-arms replaces one record of
                // the key with one new record: the press goes on under the
                // number it had.
                let lost = self
                    .records_seen
                    .iter()
                    .filter(|gone| gone.0 == id.0 && !after.contains(gone))
                    .count();
                let gained = after
                    .iter()
                    .filter(|other| other.0 == id.0 && !self.records_seen.contains(other))
                    .count();
                if lost == 1 && gained == 1 {
                    self.records_seen
                        .iter()
                        .find(|gone| gone.0 == id.0 && !after.contains(gone))
                        .and_then(|gone| self.number_of(*gone))
                        .unwrap_or(last_key_down)
                } else {
                    last_key_down
                }
            };
            self.press_no.insert(id, number);
        }
        std::mem::swap(&mut self.records_seen, after);
        Ok(())
    }
}

/// A marker fire that names no press of its own.
fn unresolved(label: &str, fires: usize, resolved: usize) -> String {
    format!(
        "{label}: {fires} gesture fires but only {resolved} presses were resolved in this step; a press fires at most one of its Tap, Hold and DoubleTap (KS-25)"
    )
}

/// A marker fire whose press still waits in the engine.
fn still_waits(label: &str, marker: &BindAction, vk: u16, number: u32) -> String {
    format!(
        "{label}: {marker:?} fired for press {vk:#06X}/{number}, which still waits in the engine after the step; a press fires at most one of its Tap, Hold and DoubleTap (KS-25)"
    )
}

/// A marker fire for a press that already fired.
fn already_fired(
    label: &str,
    vk: u16,
    number: u32,
    first: &BindAction,
    marker: &BindAction,
) -> String {
    format!(
        "{label}: press {vk:#06X}/{number} already fired {first:?}; {marker:?} fired for it again; a press fires at most one of its Tap, Hold and DoubleTap (KS-25)"
    )
}
