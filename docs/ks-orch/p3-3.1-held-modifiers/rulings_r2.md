# Rulings round 2: p3-3.1-held-modifiers

Orchestrator decisions on `critique_r2.md` (Critical 0 / Important 2 / Minor 6). All eight findings are
accepted as requirements; the twenty round-1 findings stay closed. This file is binding for Revision 3.
Where a mechanism is left open, the architect chooses it and states it in the cut.

## N-1 (Important) - the I-2 fix must be scheduled

1. **The confirm read gets its own fix commit, and its test its own `Tests:` commit, both after C4 and
   before C5.** C3 stays what it is: mechanical, no rule, `held` and `release` EMPTY on every decision.
   `on_timer`'s `env` parameter moves out of C3 into the fix commit (no C3 test needs it: the I-2 scenario
   fails through `expect_held`, which reads no env). Order: C4 (the held/release rule) -> `Tests:` commit
   (the I-2 scenario, red) -> fix commit (`on_timer(token, env)`, `confirm_sided_modifiers`, the call sites,
   green). The fix commit precedes C7, so that C7's end-to-end pin
   `a_missed_key_up_before_a_hold_timer_leaves_nothing_down` is green at C7 as the cut promises.
2. **Ids.** Keep C1..C25 stable and give the two new commits unambiguous ids and an explicit position in the
   ordered list (for example `C4a` and `C4b`); renumbering is allowed only if every cross-reference in the cut
   is updated. Section 6's pointer, section 5's pointer, every touch-set row and every "Changes" line name the
   new commits.
3. **The gate exists at the first commit that calls it.** `releases_held_modifiers` moves out of C16 to the
   earliest commit that needs it: the engine's "fill `held` only when a wrapped action fires" (D1) in C4 and
   the confirm read both call it, so expect it at C3 or C4. C16 keeps only what the combination form adds
   (the `PressCombo` variant and its arm, `keys()`, the loader branch, `combo_strokes_into`, `push_combo`, the
   pins that need the new type). The cut lists every call site of the gate with the commit that introduces it.
4. **Every file the signature change breaks is scheduled.** The fix commit's file list and the touch set name
   `src/hook/main_thread.rs`, `src/bench.rs` and `src/hook/keyboard_hook.rs`; `src/hook/keyboard_hook.rs` gets
   its own touch-set row (it is in none today). Section 5's pointer and I-2's "Sections touched" also name
   `src/engine/keys.rs`, `src/bench.rs`, `src/hook/keyboard_hook.rs` and `src/core/windows_actions.rs`.

## N-2 (Important) - the I-2 red must exist

The I-2 scenario is added by the new `Tests:` commit after C4 and is red there, not at C3:

```text
scenario: advance 300 ms to +300 ms: expected the held set [], got [VIRTUAL_KEY(162)]
```

The cut states which assertion fails first in declaration order and confirms that the text is producible by
that commit's tree: at C4's rule `held` is `{LCtrl}` from the stale record and `release` is `{LCtrl}`, so
`expect_held` fails first. C3's predicted reds are the literal held lines of the acceptance scenarios and of
the I-3 scenario only. I-7's three-line block loses its middle line, and C3's row, I-7's text and I-2's
"New test" paragraph are updated together.

## N-3 (Minor) - placement of the release oracle, and every predicted red

1. **Placement.** The oracle runs after the step's own literal assertions, so that a held-set or release-set
   literal mismatch is reported with its own text and the predicted C3 lines stay the held lines. If the
   harness has no place for a deferred check, put it in `push_step` and rewrite every predicted red of C3, C4,
   the two new commits and C7 to match. The placement is stated either way.
2. **Opt-in.** `check_release_rule` is off by default; the cut lists which of the lane's scenarios turn it on.
3. **Texts.** Every red that C3, C4, the two new commits, C7 and C23 can produce is predicted with its exact
   text, and every predicted line is producible by a test the commit leaves behind. C23's second red (M-6's
   adapter test, `input::recorded()` empty) gets its text. The oracle's own texts are listed for the mutations
   it exists to catch, so the tester can match them.

## N-4 (Minor) - the oracle must use the binding that fired

The oracle computes the expected release set of the binding that actually fired; no union over the bindings
that carry the action. Clause (a) of `check_output_isolation` states how the fired binding is identified when
several bindings carry the same action. The mechanism is the architect's; if it adds a field to `Fired` or
changes `Decision`'s layout, the size pins are updated and D16 states the per-event cost. A scenario with two
bindings sharing one action is not required; the oracle must simply be right for one.

## N-5 (Minor) - the `keyboard_hook.rs` call site

The fix commit's text for `src/hook/keyboard_hook.rs:528` names an env that compiles inside the `timer`
closure and answers `os_key_down` for the codes that module's timer tests hold; or the cut names those tests
and states that none of them fires an action for which `releases_held_modifiers()` is true. `QuietEnv`
answering "every key up" is not an acceptable env for a test that reaches the read.

## N-6 (Minor) - anchors

Every anchor in the Revision 3 text, and every Revision 2 anchor the cut keeps, points at the line it names.
Each one is read in the tree at `a3eea5a` before it is written; where the cut's section-1 table already gives
an anchor, the revision uses the table's value. The `Reloaded` arm and `FakeEnv::os_down` anchors are
corrected to the lines the critic names (`:785`; `:140-142`).

## N-7 (Minor) - commit rows and revision entries must agree

C3's row shows the harness-shape red of I-7 (no `assert_eq` shape, no I-2 line); C5's row shows `left: 4` and
`right: 8`; C11's row shows the two lines M-10 attributes (`up Q at +500 ms` and `repeat Q at +1000 ms`) and
no `repeat Q at +500 ms`. Each row's pointer and its predicted block say the same thing.

## N-8 (Minor) - D9's 13.11 anchors

D9's sentence cites `book/src/config/actions.md:318` (step 3, the wait) and `:323` (step 8, the check), the
same lines as section 9's row.

## Items the critic could not verify - settle them in Revision 3

1. **Timing of the confirm read.** Read the smallest term `src/config/loader.rs` accepts for `Hold`, `Tap` and
   `DoubleTap`, and state whether a timer can fire before Windows has applied a key-down decided in the same
   drain pass. If it can, state the residual: the read can only clear a flag, so the outcome is a lost release,
   never a stuck key, which the owner's rule allows.
2. **`FakeDesk::modifier_down`.** Read `Desk` in `src/core/executor/paste.rs` and `FakeDesk::modifier_down`. If
   D9 removes the wait and with it the method, the two assertions at `src/core/executor/testing.rs:469-470`
   and the method's removal are scheduled in the commit that removes them, with the touch-set row and the file
   list updated.
3. **Generic `VK_MENU` under `check_mask_rule`.** Search `src/engine/scenarios.rs` for `VK_MENU`, `down("Menu")`
   and `down("Alt")`. If a scenario in the lane injects a generic Alt while the mask oracle is on, the cut says
   how the oracle treats it; if none does, the cut says so.

## Readiness

The checklist's items 15 and 19 are re-justified after N-1, N-2 and N-3 are closed, and the closing line keeps
**CUT READY** only if nothing is open. Round 3 of the critique follows, delta-scoped on Revision 3: N-1 to
N-8 and the three items above.
