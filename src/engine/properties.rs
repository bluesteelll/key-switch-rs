//! Property tests of the suppression invariant: generated scripts of
//! key-downs, auto-repeats, key-ups, clock steps and focus changes, run
//! through the scenario harness against configs that cover every binding
//! kind and trigger. Their `Tap`, `Hold` and `DoubleTap` bindings include
//! ones that swallow their key and ones that let it through
//! (`block_default`, roadmap item 1.3), so a press is checked on both
//! paths. The `winners` config puts bindings on the same key that compete
//! for one press (roadmap item 1.6): a more specific or conditional winner
//! that lets the key through next to a loser that would swallow it, and a
//! deferred winner next to an `Immediate` loser. The `mask_only` config is
//! the `default` one with the experimental `MaskOnly` auto-blocker in place
//! of the one that swallows (roadmap item 1.2, KS-05). The `tap_double_tap`
//! config puts a Tap, a Hold and a DoubleTap on one key, and a Tap and a
//! DoubleTap on a passing modifier, so that a Tap waits for its DoubleTap
//! window and another key-down ends it (roadmap item 2.2). The
//! `shared_key_groups` config puts a Hold on `Ctrl+CapsLock` next to a Tap
//! and a DoubleTap on `CapsLock`, so that a due Hold and a Tap that waits
//! for its DoubleTap window, of one key, can fire in one step (FU-O1).
//!
//! The scripts come from an in-house SplitMix64 generator with fixed seeds,
//! so every run is the same, and a failure names its config, seed and mode
//! (`Scenario::with_context`) above the transcript. Three properties, and in
//! every run but `mask_only`'s the menu mask rule (`check_mask_rule`,
//! KS-12): a key event asks for the mask key exactly when it is suppressed
//! while the modelled OS has Alt down. A `MaskOnly` blocker also masks
//! events it lets through.
//!
//! - Strict mode, with no focus change and no lost key-up: every press is
//!   suppressed or passed as a whole, its key-down, auto-repeats and key-up
//!   alike (`check_press_symmetry`), and no key is left down in Windows
//!   (`check_nothing_stuck`).
//! - Focus mode, which adds foreground changes and key-ups the hook never
//!   sees: no key is left down in Windows. A key-up the hook never sees
//!   makes the key's next press read as an auto-repeat of the old one
//!   (known issue 63), so whole-press symmetry is not checked there.
//! - Focus mode again: an auto-repeat fires only an action that repeats
//!   (`check_repeats_fire_only`, KS-10). `PressKey("Left")` is the only
//!   `Immediate` action of the configs that repeats by default; deferred
//!   triggers, chords and sequences fire nothing on a repeat. A `repeat`
//!   step is always an auto-repeat for the engine too: the scripts never
//!   press a key the hook does not see, a held key stays held for the
//!   engine until a key-up it sees, and the modifier resync skips a
//!   swallowed modifier and finds a passed one down in Windows.
//! - Unseen mode, the Focus steps plus key-downs the hook never sees (a
//!   higher-integrity window, the secure desktop; roadmap item 2.3, ruling
//!   R1): no key is left down in Windows. The release of a swallowed key
//!   that was pressed again unseen reaches Windows because Windows has the
//!   key down. Such an Alt or Win does not count for the menu mask (known
//!   issue 78), so the mask rule is not checked, nor is symmetry.
//! - FocusWhole mode, foreground changes with no lost or unseen event:
//!   every press is suppressed or passed as a whole, across the focus
//!   changes (rule L, roadmap item 2.3), and the mask rule holds.
//! - Unlock mode, the Unseen steps with the four input signals of a lock
//!   or a desktop switch drawn next to the focus change: no key is left
//!   down in Windows and no key-up reaches Windows alone
//!   (`check_no_lone_key_up`, the KS-06 status). A key held through a lock
//!   reads its next repeat as a press (known issue 76), so symmetry is not
//!   checked.
//! - Unnoticed mode, the Unlock steps with the key-downs and key-ups the
//!   hook does not see left unnoticed (`down_unnoticed`, `up_unnoticed`):
//!   nothing the daemon notices comes after them, so the main thread's
//!   read of the modifiers is not due (roadmap item 2.5, known issue 88).
//!   One press in ten also goes through a hook after the daemon's that
//!   swallows the events of that press the daemon passes
//!   (`down_swallowed_later` and its repeats and key-up), so Windows never
//!   applies them. No key is left down in Windows and no key-up reaches
//!   Windows alone, whatever flags the engine holds (cut D11).
//!
//! In the modes before Unnoticed every key event the hook does not see is
//! noticed (`down_unseen`, `up_unseen`), so the main thread reads the
//! modifiers right after it, as the daemon does for almost every such
//! event.

use std::sync::Arc;

use windows::Win32::UI::Input::KeyboardAndMouse::{VK_CAPITAL, VK_LEFT};

use super::TimerSlot;
use super::scenarios::{with_alt_shift_blocker, with_alt_shift_mask_only_blocker};
use super::testing::{Scenario, Step};
use crate::core::windows_actions::BindAction;
use crate::data::binding::{Binding, BlockerMode};
use crate::data::key_spec::KeySpec;
use crate::data::trigger::Trigger;

/// SplitMix64 (Steele, Lea and Flood, 2014): a tiny generator whose output
/// is fixed by its seed, which is all a script generator needs.
struct SplitMix64(u64);

impl SplitMix64 {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A number in `0..n`. The modulo bias is negligible for an `n` this
    /// small.
    fn below(&mut self, n: usize) -> usize {
        (self.next_u64() % n as u64) as usize
    }
}

const SEEDS: u64 = 64;
/// The seeds of the two press-symmetry properties (Strict and FocusWhole):
/// 2 properties x 9 configs x 556 seeds = 10,008 scripts, the 10,000 that
/// roadmap item 3.4 asks for. Seeds 0..63 keep the scripts they had at 64
/// seeds, because the generator is seeded per (config index, seed).
const SYMMETRY_SEEDS: u64 = 556;
const STEPS: usize = 250;

const KEYS: [&str; 13] = [
    "LShift", "RShift", "LCtrl", "LAlt", "CapsLock", "F13", "F14", "F15", "F16", "J", "K", "Space",
    "A",
];

/// Clock steps: auto-repeat intervals, the repeat delay and both sides of
/// the configs' terms and windows.
const DELAYS_MS: [u64; 13] = [0, 1, 20, 33, 49, 50, 199, 200, 201, 250, 500, 600, 1000];

struct Config {
    name: &'static str,
    /// Put the `Alt+Shift` auto-blocker that `block_original_combo` adds in
    /// front of the bindings, of this mode (`with_alt_shift_blocker`,
    /// `with_alt_shift_mask_only_blocker`).
    blocker: Option<BlockerMode>,
    ron: &'static str,
}

/// The `default` config's bindings.
const DEFAULT_BINDINGS: &str = r#"( bindings: [
    (keys: "CapsLock", action: SwitchLanguage),
    (keys: "Shift+CapsLock", action: ToggleCapsLock),
    (keys: "Alt+Shift+K", action: ToggleCapsLock),
] )"#;

const CONFIGS: [Config; 10] = [
    Config {
        name: "default",
        blocker: Some(BlockerMode::Swallow),
        ron: DEFAULT_BINDINGS,
    },
    Config {
        name: "immediate",
        blocker: None,
        ron: r#"( bindings: [
            (keys: "Ctrl+Alt+J", action: ToggleCapsLock),
            (keys: "F13", action: PressKey("Left")),
            (keys: "F14", action: ToggleCapsLock, block_default: false),
            (keys: "CapsLock", action: SwitchLanguage, allow_extra_modifiers: true),
            (keys: "Shift+Space", action: SwitchLanguage),
        ] )"#,
    },
    Config {
        name: "gestures",
        blocker: None,
        ron: r#"( bindings: [
            (keys: "CapsLock", action: SwitchLanguage, trigger: Tap(200)),
            (keys: "CapsLock", action: PressKey("LShift"), trigger: Hold(200)),
            (keys: "LShift", action: ToggleCapsLock, trigger: DoubleTap(600)),
            (keys: "Ctrl+Shift", action: SwitchLanguage, trigger: Hold(1000), block_default: true),
            (keys: "RShift", action: SwitchLanguage, trigger: Tap(300)),
            (keys: "F15", action: SwitchLanguage, trigger: Tap(200), block_default: false),
        ] )"#,
    },
    Config {
        name: "chords",
        blocker: None,
        ron: r#"( bindings: [
            (chord: (keys: ["Shift", "Space"], window_ms: 500), action: SwitchLanguage),
            (chord: (keys: ["J", "K"], window_ms: 50), action: ToggleCapsLock),
            (chord: (keys: ["F13", "F14"], window_ms: 2000), action: SwitchLanguage),
        ] )"#,
    },
    Config {
        name: "sequences",
        blocker: None,
        ron: r#"( bindings: [
            (sequence: (steps: ["F13", "F14"]), action: SwitchLanguage),
            (sequence: (steps: ["F14+F15", "F14+F16"]), action: ToggleCapsLock),
            (sequence: (steps: ["Ctrl+J", "Ctrl+K"]), action: SwitchLanguage),
        ] )"#,
    },
    Config {
        name: "mixed",
        blocker: Some(BlockerMode::Swallow),
        ron: r#"( bindings: [
            (keys: "CapsLock", action: SwitchLanguage),
            (keys: "Shift+CapsLock", action: ToggleCapsLock),
            (keys: "LShift", action: ToggleCapsLock, trigger: DoubleTap(600), block_default: true),
            (keys: "Ctrl+Shift", action: SwitchLanguage, trigger: Hold(1000)),
            (chord: (keys: ["J", "K"], window_ms: 50), action: ToggleCapsLock),
            (sequence: (steps: ["F13", "F14"]), action: SwitchLanguage),
            (sequence: (steps: ["F14+F15", "F14+F16"]), action: ToggleCapsLock),
        ] )"#,
    },
    Config {
        name: "winners",
        blocker: None,
        ron: r#"( bindings: [
            (keys: "Shift+CapsLock", action: ToggleCapsLock),
            (keys: "CapsLock", action: SwitchLanguage, trigger: Tap(200), allow_extra_modifiers: true),
            (keys: "CapsLock", action: PressKey("LShift"), trigger: Hold(200), allow_extra_modifiers: true),
            (keys: "F13", action: SwitchLanguage, allow_extra_modifiers: true),
            (keys: "Shift+F13", action: ToggleCapsLock, block_default: false),
            (keys: "F14", action: PressKey("Left"), allow_extra_modifiers: true),
            (keys: "Ctrl+F14", action: ToggleCapsLock, trigger: Tap(200), block_default: false),
            (keys: "F15", action: SwitchLanguage),
            (keys: "F15", action: ToggleCapsLock, block_default: false, when: Not(AppEquals("game.exe"))),
        ] )"#,
    },
    // These come last, in the order they were added, so that the scripts
    // of the configs above keep their seeds.
    Config {
        name: "mask_only",
        blocker: Some(BlockerMode::MaskOnly),
        ron: DEFAULT_BINDINGS,
    },
    Config {
        name: "tap_double_tap",
        blocker: None,
        ron: r#"( bindings: [
            (keys: "CapsLock", action: SwitchLanguage, trigger: Tap(200)),
            (keys: "CapsLock", action: PressKey("LShift"), trigger: Hold(400)),
            (keys: "CapsLock", action: ToggleCapsLock, trigger: DoubleTap(300)),
            (keys: "LShift", action: SwitchLanguage, trigger: Tap(200)),
            (keys: "LShift", action: ToggleCapsLock, trigger: DoubleTap(300)),
        ] )"#,
    },
    Config {
        name: "shared_key_groups",
        blocker: None,
        ron: r#"( bindings: [
            (keys: "Ctrl+CapsLock", action: SwitchLanguage, trigger: Hold(200)),
            (keys: "CapsLock", action: ToggleCapsLock, trigger: Tap(200)),
            (keys: "CapsLock", action: PressKey("LShift"), trigger: DoubleTap(300)),
        ] )"#,
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mode {
    Strict,
    Focus,
    /// The Focus steps, and key-downs the hook does not see (roadmap item
    /// 2.3, ruling R1).
    Unseen,
    /// Focus changes only, with no lost or unseen event (roadmap item 2.3).
    FocusWhole,
    /// The Unseen steps, with the four input signals besides the focus
    /// change (roadmap item 2.3).
    Unlock,
    /// The Unlock steps, with every key event the hook does not see left
    /// unnoticed (roadmap item 2.5).
    Unnoticed,
}

impl Mode {
    /// Whether the script changes the foreground.
    fn changes_focus(self) -> bool {
        self != Mode::Strict
    }

    /// Whether the script loses key-ups.
    fn loses_key_ups(self) -> bool {
        matches!(
            self,
            Mode::Focus | Mode::Unseen | Mode::Unlock | Mode::Unnoticed
        )
    }

    /// Whether the script presses keys the hook does not see.
    fn presses_unseen(self) -> bool {
        matches!(self, Mode::Unseen | Mode::Unlock | Mode::Unnoticed)
    }

    /// Whether the script draws the input signals besides the focus change.
    fn signals_input(self) -> bool {
        matches!(self, Mode::Unlock | Mode::Unnoticed)
    }

    /// Whether nothing the daemon notices comes after a key event the hook
    /// does not see.
    fn unnoticed(self) -> bool {
        self == Mode::Unnoticed
    }
}

/// The bindings of `config`: the config's own, with the `Alt+Shift`
/// auto-blocker of its mode in front where it has one.
fn bindings_of(config: &Config) -> Vec<Binding> {
    match config.blocker {
        Some(BlockerMode::Swallow) => with_alt_shift_blocker(config.ron),
        Some(BlockerMode::MaskOnly) => with_alt_shift_mask_only_blocker(config.ron),
        None => crate::config::from_ron_str(config.ron)
            .unwrap_or_else(|e| panic!("scenario: config does not load: {e}")),
    }
}

/// The marker action of the deferred binding at index `n` of a list.
fn marker_action(n: usize) -> BindAction {
    BindAction::Text(Arc::from(format!("ks-gesture-{n}")))
}

/// What the marker rewrite did to one deferred binding.
struct Marker {
    /// The action the binding fires now.
    action: BindAction,
    /// The keys of the binding, which a fire of its marker must name.
    keys: Vec<KeySpec>,
    /// The action the binding fired before.
    original: BindAction,
}

/// Whether the binding's trigger defers its action to a gesture.
fn is_deferred(binding: &Binding) -> bool {
    matches!(
        binding.trigger,
        Trigger::Tap(_) | Trigger::Hold(_) | Trigger::DoubleTap(_)
    )
}

/// Gives every deferred binding an action of its own, so that a fire names
/// the binding that made it, and turns its auto-repeat off. Auto-blockers,
/// `Immediate` bindings, sequences and chords are untouched.
fn with_markers(bindings: Vec<Binding>) -> (Vec<Binding>, Vec<Marker>) {
    let mut markers = Vec::new();
    let bindings = bindings
        .into_iter()
        .enumerate()
        .map(|(n, mut binding)| {
            if is_deferred(&binding) {
                let original = std::mem::replace(&mut binding.action, marker_action(n));
                binding.repeat = false;
                markers.push(Marker {
                    action: marker_action(n),
                    keys: binding
                        .combination()
                        .expect("invariant: a deferred trigger is a combo binding")
                        .keys
                        .clone(),
                    original,
                });
            }
            binding
        })
        .collect();
    (bindings, markers)
}

/// What [`Scenario::check_one_gesture_per_press`] takes: the marker action
/// of every deferred binding and the keys of that binding.
fn marker_keys(markers: &[Marker]) -> Vec<(BindAction, Vec<KeySpec>)> {
    markers
        .iter()
        .map(|marker| (marker.action.clone(), marker.keys.clone()))
        .collect()
}

/// The action `action` fired before the marker rewrite, if it is a marker.
fn unmark(action: &BindAction, markers: &[Marker]) -> BindAction {
    markers
        .iter()
        .find(|marker| marker.action == *action)
        .map_or_else(|| action.clone(), |marker| marker.original.clone())
}

/// A token's `(slot, seq)`, which is what the neutrality test compares.
fn slot_seq(token: super::TimerToken) -> (TimerSlot, u64) {
    (token.slot, token.seq)
}

/// What a run adds to the plain bindings: the gesture markers, and the
/// KS-25 check that reads them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Oracle {
    /// Plain bindings, no check.
    None,
    /// Markers, without the check: the neutrality test compares the steps.
    Marked,
    /// Markers and the check.
    Checked,
}

/// A random key of [`KEYS`] that the script holds (`held == true`) or has
/// up, if there is one.
fn pick(rng: &mut SplitMix64, held: &[bool; KEYS.len()], want_held: bool) -> Option<usize> {
    let candidates: Vec<usize> = (0..KEYS.len()).filter(|&i| held[i] == want_held).collect();
    (!candidates.is_empty()).then(|| candidates[rng.below(candidates.len())])
}

/// A key-down of the up key `index`. In Unnoticed mode one in ten goes
/// through a hook after the daemon's that swallows the press's events the
/// daemon passes (`later`, roadmap item 2.5); the other modes draw nothing
/// for it, so their seeds keep their scripts.
fn press(
    scenario: Scenario,
    rng: &mut SplitMix64,
    held: &mut [bool; KEYS.len()],
    later: &mut [bool; KEYS.len()],
    index: usize,
    mode: Mode,
) -> Scenario {
    held[index] = true;
    if mode.unnoticed() && rng.below(10) == 0 {
        later[index] = true;
        scenario.down_swallowed_later(KEYS[index])
    } else {
        scenario.down(KEYS[index])
    }
}

/// An auto-repeat of the held key `index`.
fn repeat(scenario: Scenario, later: &[bool; KEYS.len()], index: usize) -> Scenario {
    if later[index] {
        scenario.repeat_swallowed_later(KEYS[index])
    } else {
        scenario.repeat(KEYS[index])
    }
}

/// Appends one generated step to the script.
fn step(
    scenario: Scenario,
    rng: &mut SplitMix64,
    held: &mut [bool; KEYS.len()],
    later: &mut [bool; KEYS.len()],
    mode: Mode,
) -> Scenario {
    let delay = |rng: &mut SplitMix64| DELAYS_MS[rng.below(DELAYS_MS.len())];
    match rng.below(100) {
        0..35 => match pick(rng, held, false) {
            Some(index) if mode.presses_unseen() && rng.below(10) == 0 => {
                held[index] = true;
                if mode.unnoticed() {
                    scenario.down_unnoticed(KEYS[index])
                } else {
                    scenario.down_unseen(KEYS[index])
                }
            }
            Some(index) => press(scenario, rng, held, later, index, mode),
            None => {
                let index = pick(rng, held, true).expect("invariant: some key is held");
                repeat(scenario, later, index)
            }
        },
        35..60 => match pick(rng, held, true) {
            Some(index) => repeat(scenario, later, index),
            None => {
                let index = pick(rng, held, false).expect("invariant: some key is up");
                press(scenario, rng, held, later, index, mode)
            }
        },
        60..85 => match pick(rng, held, true) {
            Some(index) => {
                held[index] = false;
                let swallowed_later = std::mem::replace(&mut later[index], false);
                if mode.loses_key_ups() && rng.below(10) == 0 {
                    if mode.unnoticed() {
                        scenario.up_unnoticed(KEYS[index])
                    } else {
                        scenario.up_unseen(KEYS[index])
                    }
                } else if swallowed_later {
                    scenario.up_swallowed_later(KEYS[index])
                } else {
                    scenario.up(KEYS[index])
                }
            }
            None => {
                let index = pick(rng, held, false).expect("invariant: some key is up");
                press(scenario, rng, held, later, index, mode)
            }
        },
        85..95 => scenario.advance_ms(delay(rng)),
        95..97 if mode.signals_input() => match rng.below(5) {
            0 => scenario.foreground_changed(),
            1 => scenario.session_locked(),
            2 => scenario.session_unlocked(),
            3 => scenario.desktop_switched_away(),
            _ => scenario.desktop_switched_back(),
        },
        95..97 if mode.changes_focus() => scenario.foreground_changed(),
        95..97 => scenario.advance_ms(delay(rng)),
        _ => scenario.advance_ms_stalled(delay(rng)),
    }
}

/// Runs one generated script: `STEPS` steps, then every held key released
/// and every timer run, with the checks of `mode` on throughout, the
/// auto-repeat check too with `repeat_check`, and the markers and the KS-25
/// check of `oracle`. Returns the scenario, so that a test can read its
/// steps.
fn run(
    index: usize,
    config: &Config,
    seed: u64,
    mode: Mode,
    repeat_check: bool,
    oracle: Oracle,
) -> Scenario {
    let mut rng = SplitMix64(seed.wrapping_mul(0x100) + index as u64);
    let (bindings, markers) = match oracle {
        Oracle::None => (bindings_of(config), Vec::new()),
        Oracle::Marked | Oracle::Checked => with_markers(bindings_of(config)),
    };
    let context = match oracle {
        Oracle::None => format!("config {}, seed {seed}, {mode:?} mode", config.name),
        oracle => format!(
            "config {}, seed {seed}, {mode:?} mode, {oracle:?} oracle",
            config.name
        ),
    };
    let mut scenario = Scenario::with_bindings(bindings)
        .with_context(context)
        .check_nothing_stuck();
    // A `MaskOnly` blocker masks events it lets through, which the rule
    // does not cover. An Alt or Win pressed again where the hook cannot see
    // it, after its swallowed key-down, does not count for the mask
    // (known issue 78), so the rule is not checked with unseen presses.
    if config.blocker != Some(BlockerMode::MaskOnly) && !mode.presses_unseen() {
        scenario = scenario.check_mask_rule();
    }
    if matches!(mode, Mode::Strict | Mode::FocusWhole) {
        scenario = scenario.check_press_symmetry();
    }
    if mode.signals_input() {
        scenario = scenario.check_no_lone_key_up();
    }
    if repeat_check {
        scenario = scenario.check_repeats_fire_only(&[BindAction::PressKey(VK_LEFT)]);
    }
    if oracle == Oracle::Checked {
        scenario = scenario.check_one_gesture_per_press(marker_keys(&markers));
    }

    let mut held = [false; KEYS.len()];
    let mut later = [false; KEYS.len()];
    for _ in 0..STEPS {
        scenario = step(scenario, &mut rng, &mut held, &mut later, mode);
    }
    for (index, key) in KEYS.iter().enumerate() {
        if held[index] {
            scenario = if later[index] {
                scenario.up_swallowed_later(key)
            } else {
                scenario.up(key)
            };
        }
    }
    scenario.advance_ms(2000).expect_nothing_stuck()
}

/// How many seeds a property runs.
fn seeds_of(mode: Mode) -> u64 {
    match mode {
        Mode::Strict | Mode::FocusWhole => SYMMETRY_SEEDS,
        _ => SEEDS,
    }
}

fn run_all(mode: Mode, repeat_check: bool, oracle: Oracle) {
    for (index, config) in CONFIGS.iter().enumerate() {
        for seed in 0..seeds_of(mode) {
            run(index, config, seed, mode, repeat_check, oracle);
        }
    }
}

#[test]
fn every_press_is_suppressed_or_passed_as_a_whole() {
    run_all(Mode::Strict, false, Oracle::Checked);
}

#[test]
fn nothing_is_left_down_in_windows_across_focus_changes_and_lost_key_ups() {
    run_all(Mode::Focus, false, Oracle::None);
}

#[test]
fn auto_repeats_fire_only_actions_that_repeat() {
    run_all(Mode::Focus, true, Oracle::None);
}

#[test]
fn nothing_is_left_down_in_windows_when_the_hook_misses_key_downs() {
    run_all(Mode::Unseen, false, Oracle::None);
}

#[test]
fn every_press_is_suppressed_or_passed_as_a_whole_across_focus_changes() {
    run_all(Mode::FocusWhole, false, Oracle::Checked);
}

#[test]
fn no_key_up_reaches_windows_alone_across_focus_changes_unseen_presses_and_desktop_switches() {
    run_all(Mode::Unlock, false, Oracle::None);
}

#[test]
fn no_key_sticks_and_no_key_up_reaches_windows_alone_when_hidden_modifier_events_go_unnoticed() {
    // Roadmap item 2.5, cut D11: with the main thread's read not due after
    // a hidden event, the engine's modifier flags can be stale, and no key
    // is left down in Windows nor gets a key-up there without its key-down.
    run_all(Mode::Unnoticed, false, Oracle::None);
}

#[test]
fn each_press_fires_at_most_one_of_its_gestures() {
    // KS-25: the nine configs x 64 seeds, Strict mode, markers on, the check
    // on. The rule does not depend on focus changes or hidden events.
    for (index, config) in CONFIGS.iter().enumerate() {
        for seed in 0..SEEDS {
            run(index, config, seed, Mode::Strict, false, Oracle::Checked);
        }
    }
}

#[test]
fn two_keys_released_inside_their_windows_fire_once_each() {
    // The shape critique C2 traced: two presses with a Tap and a DoubleTap
    // each, both released inside their windows, whose window timers are due
    // at the same instant. The engine removes the timer-own record first,
    // fires the closed windows and pushes its own action last, so the order
    // of the removals and the order of the fires disagree; each fire still
    // names the press of its own key.
    let config = CONFIGS
        .iter()
        .find(|config| config.name == "tap_double_tap")
        .expect("invariant: the config is in the list");
    let (bindings, markers) = with_markers(bindings_of(config));
    let scenario = Scenario::with_bindings(bindings)
        .with_context("config tap_double_tap, two keys released inside their windows")
        .check_one_gesture_per_press(marker_keys(&markers))
        .down("CapsLock")
        .down("LShift")
        .advance_ms(50)
        .up("LShift")
        .advance_ms(50)
        .up("CapsLock")
        .advance_ms(200);
    let last = scenario.steps().last().expect("invariant: the script ran");
    assert_eq!(
        last.fired,
        vec![marker_action(0), marker_action(3)],
        "the CapsLock Tap fires first, then the LShift Tap"
    );
    assert_eq!(
        last.consumed,
        vec![(0x0014, 4), (0x00A0, 3)],
        "each fire consumed the record of its own key"
    );
}

#[test]
fn a_due_hold_and_a_waiting_tap_of_one_key_fire_in_one_step_with_their_own_tokens() {
    // FU-O1 (D8): one `advance_ms` call can run two timers of one key and
    // record them in one step, the Hold's timer of the first press and the
    // window timer of the Tap that waits for its DoubleTap window in the
    // second. The oracle pairs each fire with the unclaimed identity of the
    // step that its binding's keys accept and whose press number is
    // smallest, so a swap of the two identities is invisible to it. This
    // script knows which token each record was armed with and pins the
    // pairing.
    let config = CONFIGS
        .iter()
        .find(|config| config.name == "shared_key_groups")
        .expect("invariant: the config is in the list");
    let (bindings, markers) = with_markers(bindings_of(config));
    let scenario = Scenario::with_bindings(bindings)
        .with_context(
            "config shared_key_groups, a due Hold and a waiting Tap of one key in one step",
        )
        .check_one_gesture_per_press(marker_keys(&markers))
        .down("LCtrl")
        .down("CapsLock")
        .advance_ms_stalled(250)
        .up("CapsLock")
        .up("LCtrl")
        .down("CapsLock")
        .up("CapsLock")
        .advance_ms_stalled(400)
        .advance_ms(0);
    let steps = scenario.steps();

    // 1. The oracle's invariant, restated over the whole script: no identity
    //    is consumed twice, and every step consumes as many identities as it
    //    fires markers.
    let mut seen: Vec<(u16, u64)> = Vec::new();
    for step in steps {
        let marker_fires = step
            .fired
            .iter()
            .filter(|action| markers.iter().any(|marker| marker.action == **action))
            .count();
        assert_eq!(
            step.consumed.len(),
            marker_fires,
            "{}: consumed {:?} for {marker_fires} marker fires",
            step.label,
            step.consumed
        );
        for identity in &step.consumed {
            assert!(
                !seen.contains(identity),
                "{}: {identity:?} was consumed twice",
                step.label
            );
            seen.push(*identity);
        }
    }

    // 2. The shape was reached: exactly one step fires two markers, the
    //    Hold's action and the deferred Tap's, in that order.
    let two_fires: Vec<&Step> = steps
        .iter()
        .filter(|step| {
            step.fired
                .iter()
                .filter(|action| markers.iter().any(|marker| marker.action == **action))
                .count()
                == 2
        })
        .collect();
    assert_eq!(two_fires.len(), 1, "exactly one step fires two markers");
    let shape = two_fires[0];
    let unmapped: Vec<BindAction> = shape
        .fired
        .iter()
        .map(|action| unmark(action, &markers))
        .collect();
    assert_eq!(
        unmapped,
        vec![BindAction::SwitchLanguage, BindAction::ToggleCapsLock],
        "the Hold's timer fires first, the window timer of the waiting Tap second"
    );
    assert_eq!(shape.consumed.len(), 2, "two identities, one per fire");
    assert!(
        shape
            .consumed
            .iter()
            .all(|identity| identity.0 == VK_CAPITAL.0),
        "both identities name CapsLock: {:?}",
        shape.consumed
    );
    assert_ne!(
        shape.consumed[0].1, shape.consumed[1].1,
        "the two identities carry two different numbers"
    );

    // 3. The pairing: the first identity is the Hold's token, armed by the
    //    key-down of the first press; the second is the window's token,
    //    armed by the key-up of the second press.
    let gesture_seqs = |step: &Step| -> Vec<u64> {
        step.armed
            .iter()
            .copied()
            .map(slot_seq)
            .filter(|(slot, _)| *slot == TimerSlot::Gesture(VK_CAPITAL.0))
            .map(|(_, seq)| seq)
            .collect()
    };
    let s1 = *gesture_seqs(&steps[1])
        .first()
        .expect("invariant: the first press arms the Hold's timer");
    let s2 = *gesture_seqs(&steps[6])
        .first()
        .expect("invariant: the second press's key-up arms the window timer");
    assert_eq!(
        shape.consumed,
        vec![(VK_CAPITAL.0, s1), (VK_CAPITAL.0, s2)],
        "a swap of the two identities fails here, and the oracle does not see it"
    );
}

#[test]
fn every_deferred_binding_gets_a_marker_of_its_own() {
    for config in &CONFIGS {
        let bindings = bindings_of(config);
        let deferred = bindings
            .iter()
            .filter(|binding| is_deferred(binding))
            .count();
        let (marked, markers) = with_markers(bindings);
        assert_eq!(
            markers.len(),
            deferred,
            "config {}: one marker per deferred binding",
            config.name
        );
        for (n, marker) in markers.iter().enumerate() {
            for other in &markers[n + 1..] {
                assert_ne!(
                    marker.action, other.action,
                    "config {}: two markers are the same action",
                    config.name
                );
            }
            for binding in &marked {
                if !is_deferred(binding) {
                    assert_ne!(
                        binding.action, marker.action,
                        "config {}: a marker equals another binding's action",
                        config.name
                    );
                }
            }
        }
        for binding in &marked {
            if is_deferred(binding) {
                assert!(
                    markers.iter().any(|marker| marker.action == binding.action),
                    "config {}: a deferred binding fires no marker",
                    config.name
                );
            }
        }
    }
}

#[test]
fn the_marker_rewrite_changes_only_the_fired_actions() {
    // The oracle's soundness in both symmetry modes: the same generated
    // script, once with the plain bindings and once with the markers, takes
    // the same decisions and asks for the same timers.
    for (index, config) in CONFIGS.iter().enumerate() {
        let (_, markers) = with_markers(bindings_of(config));
        for seed in 0..8u64 {
            for mode in [Mode::Strict, Mode::FocusWhole] {
                let plain = run(index, config, seed, mode, false, Oracle::None);
                let marked = run(index, config, seed, mode, false, Oracle::Marked);
                let context = format!("config {}, seed {seed}, {mode:?} mode", config.name);
                assert_eq!(
                    plain.steps().len(),
                    marked.steps().len(),
                    "{context}: the two runs have different steps"
                );
                for (plain, marked) in plain.steps().iter().zip(marked.steps()) {
                    assert_eq!(plain.label, marked.label, "{context}");
                    assert_eq!(plain.suppressed, marked.suppressed, "{context}");
                    assert_eq!(plain.masked, marked.masked, "{context}");
                    assert_eq!(plain.fired.len(), marked.fired.len(), "{context}");
                    let unmapped: Vec<BindAction> = marked
                        .fired
                        .iter()
                        .map(|action| unmark(action, &markers))
                        .collect();
                    assert_eq!(plain.fired, unmapped, "{context}");
                    let plain_armed: Vec<_> = plain.armed.iter().copied().map(slot_seq).collect();
                    let marked_armed: Vec<_> = marked.armed.iter().copied().map(slot_seq).collect();
                    assert_eq!(plain_armed, marked_armed, "{context}");
                    let plain_fired: Vec<_> =
                        plain.fired_tokens.iter().copied().map(slot_seq).collect();
                    let marked_fired: Vec<_> =
                        marked.fired_tokens.iter().copied().map(slot_seq).collect();
                    assert_eq!(plain_fired, marked_fired, "{context}");
                }
            }
        }
    }
}

#[test]
fn a_step_after_a_repeat_reports_no_armed_tokens() {
    // `push_step` moves the per-step vectors into the step, so a step whose
    // decision armed nothing reports none and the next step reports only its
    // own tokens.
    let config = CONFIGS
        .iter()
        .find(|config| config.name == "tap_double_tap")
        .expect("invariant: the config is in the list");
    let scenario = Scenario::with_bindings(bindings_of(config))
        .down("CapsLock")
        .repeat("CapsLock")
        .up("CapsLock");
    let steps = scenario.steps();
    assert_eq!(
        steps[0].armed.len(),
        1,
        "the key-down asks for the Hold's timer"
    );
    assert!(
        steps[1].armed.is_empty(),
        "a repeat arms nothing, and reports nothing"
    );
    assert_eq!(
        steps[2].armed.len(),
        1,
        "the key-up asks for the window's timer only"
    );
    assert_ne!(
        steps[0].armed, steps[2].armed,
        "each step reports its own tokens"
    );
    assert!(
        steps.iter().all(|step| step.fired_tokens.is_empty()),
        "no timer ran"
    );
}

/// The filler keys of the D10 script: a decided event of another key.
const D10_FILLERS: [&str; 9] = [
    "J", "K", "Space", "A", "F13", "F14", "F15", "F16", "CapsLock",
];

/// The delays of the D10 script, in milliseconds.
const D10_DELAYS_MS: [u64; 5] = [0, 1, 20, 33, 49];

#[test]
fn a_swallowed_repeat_with_no_record_keeps_its_key_up_from_windows() {
    // D10 (roadmap item 2.5): a modifier the main thread took from the OS
    // and then never saw go up leaves the engine believing it is held with
    // no record, so the next key-down of that key reads as an auto-repeat.
    // The `Alt+Shift` blocker swallows it, and its key-up must not reach
    // Windows, which has no key-down of it. The random modes never take
    // this path, so the script pins it: the order of steps 3 to 5 is
    // load-bearing, because a decided key event after `up_unnoticed` clears
    // the stale flag.
    for config in &CONFIGS {
        for seed in 0..16u64 {
            let mut rng = SplitMix64(seed);
            let filler = D10_FILLERS[rng.below(D10_FILLERS.len())];
            let delay = D10_DELAYS_MS[rng.below(D10_DELAYS_MS.len())];
            Scenario::with_bindings(with_alt_shift_blocker(config.ron))
                .with_context(format!("config {}, seed {seed}, D10 script", config.name))
                .check_nothing_stuck()
                .check_no_lone_key_up()
                .down("LAlt")
                .down_unseen("LShift")
                .down(filler)
                .up(filler)
                .advance_ms(delay)
                .up_unnoticed("LShift")
                .down("LShift")
                .expect_suppressed()
                .up("LShift")
                .expect_suppressed()
                .up("LAlt")
                .advance_ms(2000)
                .expect_nothing_stuck();
        }
    }
}

#[test]
fn the_press_symmetry_properties_run_at_least_ten_thousand_scripts() {
    assert_eq!(seeds_of(Mode::Strict), seeds_of(Mode::FocusWhole));
    let scripts = 2 * CONFIGS.len() as u64 * seeds_of(Mode::Strict);
    assert!(
        scripts >= 10_000,
        "the press-symmetry properties run {scripts} scripts; roadmap item 3.4 asks for at least 10000"
    );
}
