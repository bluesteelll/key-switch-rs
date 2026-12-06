//! Pending `BindingKind::Sequence` gestures: a Vim/Emacs-style leader flow.
//! Steps are pressed in order, each step is itself a combo, and no more than
//! `max_gap` may pass between consecutive steps.
//!
//! The engine feeds every non-repeat key-down to [`Sequences::on_key_down`]
//! once per Sequence binding, together with the held keys. A step matches
//! like a `keys` binding on its own key: only on a key-down of one of its
//! own trigger keys, only when all of its keys are held, each on its side
//! (`"Shift"` either Shift key, `"LShift"` the left one), and only with
//! exactly its own modifier families held, unless the binding sets
//! `allow_extra_modifiers`. A pending sequence is identified by its
//! steps, so bindings with the same steps but different actions share one
//! slot, and one key-down feeds that slot once: the first binding in check
//! order that matches starts or advances it, and its action is the one that
//! fires (known issue 19).
//!
//! Every start and every advance asks for an expiry timer at the new
//! deadline, with a new number, so the previous step's timer goes stale;
//! the timer drops the entry on time (roadmap item 2.2), and the next
//! key-down also drops an expired one, so a late or missing timer changes
//! no outcome.
//!
//! **Suppression** mirrors chords: every key-down that starts or advances a
//! sequence is suppressed, and so are the auto-repeats and the key-up of
//! each of them. If a sequence times out or breaks, the suppressed key-downs
//! are lost; there is no replay. Don't bind sequences to keys used in normal
//! typing.

use std::time::{Duration, Instant};

use super::KeyDown;
use super::matching::{HeldKeys, combo_matches, is_trigger_key, names_modifier};
// The engine's eleven modifier codes (`engine::modifiers`), not the
// four families of `data::key_spec::ModifierSet`.
use super::modifiers::ModifierSet;
use crate::core::windows_actions::BindAction;
use crate::data::key_combination::KeyCombination;

struct PendingSequence {
    steps: Vec<KeyCombination>,
    next_step: usize,
    action: BindAction,
    expires_at: Instant,
    /// The engine's number of the latest start or advance, which its
    /// expiry timer carries; the engine stores it with
    /// [`Sequences::set_token`] once this module armed the entry.
    seq: u64,
    /// The engine's number of the key-down that last fed this entry: a
    /// second binding with the same steps must not feed it again in the
    /// same key-down.
    fed_event: u64,
}

#[derive(Default)]
pub(super) struct Sequences {
    pending: Vec<PendingSequence>,
    /// The entries this key-down completed, moved here so that a later
    /// binding with the same steps cannot start them again. Cleared at
    /// every key-down.
    done: Vec<PendingSequence>,
}

#[derive(Debug, PartialEq)]
pub(super) enum SequenceOutcome {
    /// This key-down does not match the binding's first (or current) step.
    NotMatching,
    /// A key-down of a modifier the next step names: the entry waits.
    /// Nothing is suppressed, nothing fires, no timer is asked for, the
    /// deadline does not move and no pending entry changes.
    Waiting,
    /// The sequence started or advanced: suppress the key-down, and start
    /// its expiry timer, due at the new deadline. `entry` is the index of
    /// the entry in `pending`, whose number the engine stores with
    /// [`Sequences::set_token`].
    Advanced { due: Instant, entry: usize },
    /// The sequence completed: suppress the key-down and fire `action`.
    Completed { action: BindAction },
}

impl Sequences {
    pub(super) fn new() -> Self {
        Self::default()
    }

    /// A new key-down starts: what the previous one completed is forgotten,
    /// so that no record outlives the key-down that filled it.
    pub(super) fn begin_key_down(&mut self) {
        self.done.clear();
    }

    /// Whether this key-down has already fed the shape `steps`: it completed
    /// it, or it fed the entry waiting for it (known issue 19, rules 1 and 2).
    fn already_fed(&self, key_down: &KeyDown, steps: &[KeyCombination]) -> bool {
        self.done.iter().any(|p| p.steps == steps)
            || self
                .pending
                .iter()
                .any(|p| p.steps == steps && p.fed_event == key_down.event)
    }

    /// Whether this key-down could change a binding with `steps`, so that
    /// the engine asks its `when:` only then: the key-down is a trigger key
    /// of step 0, which may start the sequence, or an entry for the shape
    /// waits, which it may advance, abort or leave waiting; and the shape
    /// was not already fed by this key-down. Pure: nothing is mutated.
    pub(super) fn would_consult(&self, key_down: &KeyDown, steps: &[KeyCombination]) -> bool {
        if steps.is_empty() {
            return false;
        }
        let may_change =
            is_trigger_key(&steps[0], key_down.vk) || self.pending.iter().any(|p| p.steps == steps);
        may_change && !self.already_fed(key_down, steps)
    }

    /// Feeds one key-down to one Sequence binding. `held` are the keys held
    /// after the key-down. A step matches like a `keys` binding on its own
    /// key, with `allow_extra_modifiers` relaxing the exact-modifier rule.
    pub(super) fn on_key_down<H: HeldKeys + ?Sized>(
        &mut self,
        key_down: &KeyDown,
        held: &H,
        action: &BindAction,
        steps: &[KeyCombination],
        max_gap: Duration,
        allow_extra_modifiers: bool,
    ) -> SequenceOutcome {
        if steps.is_empty() {
            return SequenceOutcome::NotMatching;
        }

        // One key-down feeds one shape once (known issue 19): a shape this
        // key-down has already completed or already fed is not fed again by
        // a second binding with the same steps.
        if self.already_fed(key_down, steps) {
            return SequenceOutcome::NotMatching;
        }

        // Drop expired entries first: keeps the list short and lets a fresh
        // start match cleanly even if a stale pending entry was hanging.
        self.pending.retain(|p| p.expires_at > key_down.now);

        // Look for an existing pending entry for this sequence shape.
        if let Some(index) = self.pending.iter().position(|p| p.steps == steps) {
            let next_step = self.pending[index].next_step;
            if next_step < steps.len()
                && combo_matches(&steps[next_step], key_down.vk, held, allow_extra_modifiers)
            {
                let entry = &mut self.pending[index];
                entry.next_step += 1;
                entry.expires_at = key_down.now + max_gap;
                entry.fed_event = key_down.event;

                if entry.next_step == steps.len() {
                    // The entry itself is kept, so that a later binding
                    // with the same steps is refused in this key-down; only
                    // its action leaves with the outcome.
                    let mut done = self.pending.remove(index);
                    let action = std::mem::replace(&mut done.action, BindAction::DoNothing);
                    self.done.push(done);
                    return SequenceOutcome::Completed { action };
                }
                return SequenceOutcome::Advanced {
                    due: entry.expires_at,
                    entry: index,
                };
            }
            // A key-down of a modifier the next step names: the entry waits
            // for it. Nothing is suppressed, no timer is asked for and the
            // deadline does not move.
            if next_step < steps.len()
                && ModifierSet::ALL.contains(key_down.vk)
                && (names_modifier(&steps[next_step], key_down.vk) || allow_extra_modifiers)
            {
                self.pending[index].fed_event = key_down.event;
                return SequenceOutcome::Waiting;
            }
            // Mismatch: abort this pending entry. The code below then checks
            // whether the same key-down starts the sequence afresh.
            self.pending.remove(index);
        }

        // Fresh start: does this key-down match step 0?
        if combo_matches(&steps[0], key_down.vk, held, allow_extra_modifiers) {
            // Length-1 sequence (degenerate; the loader requires at least 2
            // steps): fire immediately rather than leave a useless entry.
            if steps.len() == 1 {
                return SequenceOutcome::Completed {
                    action: action.clone(),
                };
            }

            let due = key_down.now + max_gap;
            self.pending.push(PendingSequence {
                steps: steps.to_vec(),
                next_step: 1,
                action: action.clone(),
                expires_at: due,
                seq: 0,
                fed_event: key_down.event,
            });
            let entry = self.pending.len() - 1;
            return SequenceOutcome::Advanced { due, entry };
        }

        SequenceOutcome::NotMatching
    }

    /// Stores the engine's number of the entry at `entry`, which this module
    /// armed: its expiry timer carries it, and `expire` removes that entry
    /// and no other.
    pub(super) fn set_token(&mut self, entry: usize, seq: u64) {
        self.pending[entry].seq = seq;
    }

    /// The expiry timer of the start or advance numbered `seq` is due: the
    /// entry goes.
    pub(super) fn expire(&mut self, seq: u64) {
        self.pending.retain(|p| p.seq != seq);
    }

    /// Whether an entry still waits for the expiry timer numbered `seq`.
    pub(super) fn is_live(&self, seq: u64) -> bool {
        self.pending.iter().any(|p| p.seq == seq)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::keys::KeyState;
    use std::sync::atomic::{AtomicU64, Ordering};
    use windows::Win32::UI::Input::KeyboardAndMouse::*;

    const GAP: Duration = Duration::from_millis(500);

    fn combo(keys: &[VIRTUAL_KEY]) -> KeyCombination {
        KeyCombination::from_keys(keys.to_vec())
    }

    /// A `KeyState` with `keys` pressed: the engine's own held-key table.
    fn held(keys: &[VIRTUAL_KEY]) -> KeyState {
        let mut state = KeyState::new();
        for &key in keys {
            state.press(key);
        }
        state
    }

    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    /// The key-down of `vk` at `now`, with a number no other key-down of
    /// any test has.
    fn down(vk: VIRTUAL_KEY, now: Instant) -> KeyDown {
        static NEXT_EVENT: AtomicU64 = AtomicU64::new(1);
        KeyDown {
            vk,
            now,
            event: NEXT_EVENT.fetch_add(1, Ordering::Relaxed),
        }
    }

    #[test]
    fn first_step_match_advances() {
        let mut state = Sequences::new();
        let steps = vec![combo(&[VK_G]), combo(&[VK_G])];
        let outcome = state.on_key_down(
            &down(VK_G, Instant::now()),
            &held(&[VK_G]),
            &BindAction::DoNothing,
            &steps,
            GAP,
            false,
        );
        assert!(matches!(outcome, SequenceOutcome::Advanced { .. }));
    }

    #[test]
    fn second_step_completes_sequence() {
        let t0 = Instant::now();
        let mut state = Sequences::new();
        let steps = vec![combo(&[VK_G]), combo(&[VK_G])];
        state.on_key_down(
            &down(VK_G, t0),
            &held(&[VK_G]),
            &BindAction::SwitchLanguage,
            &steps,
            GAP,
            false,
        );
        // The key was released between presses; the second key-down holds
        // [G] again.
        let outcome = state.on_key_down(
            &down(VK_G, t0 + ms(100)),
            &held(&[VK_G]),
            &BindAction::DoNothing,
            &steps,
            GAP,
            false,
        );
        assert_eq!(
            outcome,
            SequenceOutcome::Completed {
                action: BindAction::SwitchLanguage,
            }
        );
    }

    #[test]
    fn step_after_max_gap_does_not_complete() {
        let t0 = Instant::now();
        let mut state = Sequences::new();
        let steps = vec![combo(&[VK_F13]), combo(&[VK_F14])];
        state.on_key_down(
            &down(VK_F13, t0),
            &held(&[VK_F13]),
            &BindAction::DoNothing,
            &steps,
            GAP,
            false,
        );
        let outcome = state.on_key_down(
            &down(VK_F14, t0 + GAP),
            &held(&[VK_F14]),
            &BindAction::DoNothing,
            &steps,
            GAP,
            false,
        );
        assert_eq!(outcome, SequenceOutcome::NotMatching);
    }

    #[test]
    fn each_step_restarts_the_gap() {
        let t0 = Instant::now();
        let mut state = Sequences::new();
        let steps = vec![combo(&[VK_F13]), combo(&[VK_F14]), combo(&[VK_F15])];
        state.on_key_down(
            &down(VK_F13, t0),
            &held(&[VK_F13]),
            &BindAction::DoNothing,
            &steps,
            GAP,
            false,
        );
        state.on_key_down(
            &down(VK_F14, t0 + ms(400)),
            &held(&[VK_F14]),
            &BindAction::DoNothing,
            &steps,
            GAP,
            false,
        );
        let outcome = state.on_key_down(
            &down(VK_F15, t0 + ms(800)),
            &held(&[VK_F15]),
            &BindAction::DoNothing,
            &steps,
            GAP,
            false,
        );
        assert!(matches!(outcome, SequenceOutcome::Completed { .. }));
    }

    #[test]
    fn mismatched_intermediate_aborts() {
        let t0 = Instant::now();
        let mut state = Sequences::new();
        let steps = vec![combo(&[VK_G]), combo(&[VK_H])];
        state.on_key_down(
            &down(VK_G, t0),
            &held(&[VK_G]),
            &BindAction::DoNothing,
            &steps,
            GAP,
            false,
        );
        // Wrong key: expecting H, got A.
        let outcome = state.on_key_down(
            &down(VK_A, t0),
            &held(&[VK_A]),
            &BindAction::DoNothing,
            &steps,
            GAP,
            false,
        );
        // No match against this sequence; pending dropped.
        assert_eq!(outcome, SequenceOutcome::NotMatching);
        let outcome = state.on_key_down(
            &down(VK_H, t0),
            &held(&[VK_H]),
            &BindAction::DoNothing,
            &steps,
            GAP,
            false,
        );
        assert_eq!(outcome, SequenceOutcome::NotMatching);
    }

    #[test]
    fn ctrl_x_ctrl_s_sequence() {
        // Emacs-style "Ctrl+X Ctrl+S" save. Both steps use the modifier,
        // which stays held across the gap.
        let t0 = Instant::now();
        let mut state = Sequences::new();
        let steps = vec![combo(&[VK_CONTROL, VK_X]), combo(&[VK_CONTROL, VK_S])];

        let first = state.on_key_down(
            &down(VK_X, t0),
            &held(&[VK_LCONTROL, VK_X]),
            &BindAction::DoNothing,
            &steps,
            GAP,
            false,
        );
        assert!(matches!(first, SequenceOutcome::Advanced { .. }));

        let second = state.on_key_down(
            &down(VK_S, t0 + ms(100)),
            &held(&[VK_LCONTROL, VK_S]),
            &BindAction::DoNothing,
            &steps,
            GAP,
            false,
        );
        match second {
            SequenceOutcome::Completed { action } => {
                assert_eq!(action, BindAction::DoNothing);
            }
            other => panic!("expected completion, got {other:?}"),
        }
    }

    #[test]
    fn sided_step_needs_its_side() {
        let t0 = Instant::now();
        let steps = vec![combo(&[VK_F13]), combo(&[VK_LSHIFT, VK_F14])];

        let mut state = Sequences::new();
        state.on_key_down(
            &down(VK_F13, t0),
            &held(&[VK_F13]),
            &BindAction::DoNothing,
            &steps,
            GAP,
            false,
        );
        let outcome = state.on_key_down(
            &down(VK_F14, t0),
            &held(&[VK_RSHIFT, VK_F14]),
            &BindAction::DoNothing,
            &steps,
            GAP,
            false,
        );
        assert_eq!(outcome, SequenceOutcome::NotMatching);

        let mut state = Sequences::new();
        state.on_key_down(
            &down(VK_F13, t0),
            &held(&[VK_F13]),
            &BindAction::DoNothing,
            &steps,
            GAP,
            false,
        );
        let outcome = state.on_key_down(
            &down(VK_F14, t0),
            &held(&[VK_LSHIFT, VK_F14]),
            &BindAction::DoNothing,
            &steps,
            GAP,
            false,
        );
        assert_eq!(
            outcome,
            SequenceOutcome::Completed {
                action: BindAction::DoNothing,
            }
        );
    }

    #[test]
    fn sequence_completes_on_rollover_of_unrelated_key() {
        // KS-15: a step was checked against the keys held, not against
        // the key just pressed, so with F13 held any key-down completed
        // ["F13", "F13"].
        let t0 = Instant::now();
        let mut state = Sequences::new();
        let steps = vec![combo(&[VK_F13]), combo(&[VK_F13])];
        state.on_key_down(
            &down(VK_F13, t0),
            &held(&[VK_F13]),
            &BindAction::SwitchLanguage,
            &steps,
            GAP,
            false,
        );
        let outcome = state.on_key_down(
            &down(VK_A, t0 + ms(100)),
            &held(&[VK_F13, VK_A]),
            &BindAction::DoNothing,
            &steps,
            GAP,
            false,
        );
        assert_eq!(outcome, SequenceOutcome::NotMatching);
    }

    #[test]
    fn an_unrelated_key_does_not_rearm_a_pending_entry() {
        // KS-15 again: the abort fell through to the step-0 test, which
        // the held F13 satisfied, so an unrelated key re-armed the entry.
        let t0 = Instant::now();
        let mut state = Sequences::new();
        let steps = vec![combo(&[VK_F13]), combo(&[VK_F14])];
        state.on_key_down(
            &down(VK_F13, t0),
            &held(&[VK_F13]),
            &BindAction::SwitchLanguage,
            &steps,
            GAP,
            false,
        );
        let outcome = state.on_key_down(
            &down(VK_A, t0 + ms(100)),
            &held(&[VK_F13, VK_A]),
            &BindAction::DoNothing,
            &steps,
            GAP,
            false,
        );
        assert_eq!(outcome, SequenceOutcome::NotMatching);
    }

    #[test]
    fn sequence_modifier_press_aborts_pending() {
        // KS-16: after F13, pressing Ctrl for ["F13", "Ctrl+S"] threw the
        // pending entry away.
        let t0 = Instant::now();
        let mut state = Sequences::new();
        let steps = vec![combo(&[VK_F13]), combo(&[VK_CONTROL, VK_S])];
        let first = state.on_key_down(
            &down(VK_F13, t0),
            &held(&[VK_F13]),
            &BindAction::SwitchLanguage,
            &steps,
            GAP,
            false,
        );
        let entry = match first {
            SequenceOutcome::Advanced { entry, .. } => entry,
            other => panic!("expected a start, got {other:?}"),
        };
        // The engine stores the number of the entry it armed.
        state.set_token(entry, 7);

        let outcome = state.on_key_down(
            &down(VK_LCONTROL, t0 + ms(100)),
            &held(&[VK_LCONTROL]),
            &BindAction::SwitchLanguage,
            &steps,
            GAP,
            false,
        );
        assert!(
            matches!(outcome, SequenceOutcome::Waiting),
            "the modifier press waits: {outcome:?}"
        );
        assert!(
            state.is_live(7),
            "the entry waits for the modifier the next step names"
        );

        let outcome = state.on_key_down(
            &down(VK_S, t0 + ms(200)),
            &held(&[VK_LCONTROL, VK_S]),
            &BindAction::SwitchLanguage,
            &steps,
            GAP,
            false,
        );
        assert!(matches!(outcome, SequenceOutcome::Completed { .. }));
    }

    #[test]
    fn a_key_of_a_modifier_only_step_waits() {
        // The wait also covers a key of a modifier-only step that does not
        // complete it: ["F13", "Alt+Shift"].
        let t0 = Instant::now();
        let mut state = Sequences::new();
        let steps = vec![combo(&[VK_F13]), combo(&[VK_MENU, VK_SHIFT])];
        let first = state.on_key_down(
            &down(VK_F13, t0),
            &held(&[VK_F13]),
            &BindAction::SwitchLanguage,
            &steps,
            GAP,
            false,
        );
        let entry = match first {
            SequenceOutcome::Advanced { entry, .. } => entry,
            other => panic!("expected a start, got {other:?}"),
        };
        state.set_token(entry, 8);

        let outcome = state.on_key_down(
            &down(VK_LMENU, t0 + ms(100)),
            &held(&[VK_LMENU]),
            &BindAction::SwitchLanguage,
            &steps,
            GAP,
            false,
        );
        assert!(
            matches!(outcome, SequenceOutcome::Waiting),
            "the first key of the step waits: {outcome:?}"
        );
        assert!(
            state.is_live(8),
            "the entry waits for the other key of the step"
        );

        let outcome = state.on_key_down(
            &down(VK_LSHIFT, t0 + ms(200)),
            &held(&[VK_LMENU, VK_LSHIFT]),
            &BindAction::SwitchLanguage,
            &steps,
            GAP,
            false,
        );
        assert!(matches!(outcome, SequenceOutcome::Completed { .. }));
    }

    #[test]
    fn a_step_does_not_match_with_an_unnamed_modifier_held() {
        // The exact-modifier rule at step 0: ["F13", "S"] does not start
        // while Shift is held.
        let t0 = Instant::now();
        let mut state = Sequences::new();
        let steps = vec![combo(&[VK_F13]), combo(&[VK_S])];
        let outcome = state.on_key_down(
            &down(VK_F13, t0),
            &held(&[VK_LSHIFT, VK_F13]),
            &BindAction::SwitchLanguage,
            &steps,
            GAP,
            false,
        );
        assert_eq!(outcome, SequenceOutcome::NotMatching);
    }

    #[test]
    fn two_bindings_with_the_same_steps_complete_once() {
        // Known issue 19: two bindings with the same steps share one pending
        // entry, and the second binding's feed of the same key-down must not
        // advance it. The sequence completes on the second press, with the
        // action of the binding that started it.
        let t0 = Instant::now();
        let mut state = Sequences::new();
        let steps = vec![combo(&[VK_F13]), combo(&[VK_F13])];

        let first_down = down(VK_F13, t0);
        let first = state.on_key_down(
            &first_down,
            &held(&[VK_F13]),
            &BindAction::SwitchLanguage,
            &steps,
            GAP,
            false,
        );
        assert!(matches!(first, SequenceOutcome::Advanced { .. }));
        // The second binding's feed of the same key-down.
        let second = state.on_key_down(
            &first_down,
            &held(&[VK_F13]),
            &BindAction::DoNothing,
            &steps,
            GAP,
            false,
        );
        assert_eq!(second, SequenceOutcome::NotMatching);

        state.begin_key_down();
        let third = state.on_key_down(
            &down(VK_F13, t0 + ms(100)),
            &held(&[VK_F13]),
            &BindAction::DoNothing,
            &steps,
            GAP,
            false,
        );
        assert_eq!(
            third,
            SequenceOutcome::Completed {
                action: BindAction::SwitchLanguage,
            }
        );
    }
}
