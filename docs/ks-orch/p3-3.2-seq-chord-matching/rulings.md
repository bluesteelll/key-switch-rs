# Rulings on the round-1 critique (p3-3.2-seq-chord-matching, 2026-12-06)

Critique: `critique.md`, verdict **CHANGES_REQUESTED (Critical 0, Important 5, Minor 6)**. Every finding is accepted
as a **binding requirement** for revision 2; the architect chooses the mechanism where options are given. Nothing here
re-opens `answers.md`.

## Important

| # | Finding | Ruling |
|---|---|---|
| I1 | D7's `completed` is one slot per table, so a key-down that completes two different shapes lets a later duplicate binding re-arm the first: chord `["J","K"]`, `["K","L"]`, `["J","K"]` still fires the second binding's action on a further `J` inside the window - known issue 19 survives | **Accepted, with the critic's reading: the fed-once record must hold for every shape a key-down feeds**, not one slot per table. The architect picks the mechanism (a per-key-down fed set across both tables, or a key-down generation stamp) and must show the three-binding case red on master. The three-binding reds belong in **C10**. Proving instead that a key-down cannot complete two shapes of one table is ruled out - the three-binding cases contradict it. |
| I2 | The fixed signatures break gate 2: `clippy::too_many_arguments` (threshold 7, `self` counted, no allow and no `clippy.toml` in the tree) fires at C3 (8 params), C7 (9) and C11 (10, plus `Chords` at 8) | **Accepted: restructure the two signatures before C3.** No `#[allow(clippy::too_many_arguments)]` - the cut's own risk section forbids silencing lints, and the lint is avoidable by grouping the per-key-down context. The plan decides the shape before C3. |
| I3 | C6's `an_unnamed_modifier_breaks_a_later_step` is green on its own C5 tree and on master (the unnamed Shift aborts the entry there), so a declared red cannot fail and the exact-modifier clause is unpinned by it | **Accepted.** C6 must pin the exact-modifier clause with a red that can fail on master - the architect finds the case (a modifier pressed after step 0 that master lets the step complete with), states the real predicted red, and either replaces the test or stops claiming that it pins the clause. |
| I4 | D8's assertion "no step consumes two identities of the same key" is not an engine invariant: `advance_ms` runs every due timer in one step, so the shape FU-O1 asks for necessarily produces such a step; its red has no ruling (FU-O2 covers only a red property) | **Accepted, with the critic's branch: fix the assertion to the oracle's real invariant** - one identity per fire, none twice. FU-O2 stays for a red *property* only; a red scripted test must not file it. |
| I5 | The commit map omits most of D9: known-issues rows 17/18, `kinds.md` section 9.2 item 8 and section 9.3, `triggers-conditions.md` section 12.4, most of the README and `default_config.ron` lines, the two `schema.rs` examples, `sequences.rs:18-23` and `mod.rs:247-249` - the Breaking change would merge with the book saying the flag is a load error on `sequence` | **Accepted.** The commit map carries every documentation item D9 requires, each in the commit that changes the meaning. A Breaking change must never merge with the book or the README contradicting it. |

## Minor (all accepted)

| # | Requirement |
|---|---|
| M1 | State the actual behaviour change for a `RepeatSuppressed` record - its later repeats pass and it keeps counting for the menu mask, where on master they were swallowed - and either pin it with a scenario next to `a_completed_chord_leaves_a_key_with_no_record_alone` or say why none is needed. "Changes nothing observable" is wrong as a premise; the conclusion (delete) stands. |
| M2 | Correct the lane-wide monotonicity claim: D2 **adds** suppressions (the completing key-down of a step master aborted), and the safety argument is the per-key record plus press symmetry, not monotonicity. |
| M3 | Keep the **sided** wait (the spec's letter) and state the asymmetry - the wait is stricter than `combo_matches` - in the cut and in `book/src/config/kinds.md` section 8.2. |
| M4 | State the aggregation over the three runs (median of the three means) and the noise rule (rerun when the probe's difference sits inside the row's own spread). The `NOT MEASURED` rule stays. |
| M5 | Add a follow-ups row for **FU-O3** with the `["F13","F14+F15"]` example and an owner, as `answers.md` Q4 requires. |
| M6 | Correct the anchors (`mod.rs:955-956`, `roadmap.md:729`, `roadmap.md:764`, `properties.rs:492` and `:136-229`, the `forbid` attribute at `mod.rs:251`) and the `AppEquals` clause: `equal_ignoring_case` compares ASCII without allocating, so the two `String`s exist only for a non-ASCII title or executable name. |

## How revision 2 is delivered

- **Delta-scoped.** Patch `cut.md` in place with the edit tool; never `write` over the whole file. Check the line count after every batch.
- Add a **"Revision 2"** section near the top listing, per finding (`I1`-`I5`, `M1`-`M6`), what changed and where.
- The last line stays `CUT READY`. The sixteen-commit map keeps its shape unless a finding forces a change; if it does, say which commit moves and why (I1's three-binding reds go into C10, I2's restructuring before C3, I5's documentation into the commits that change the meaning).
- No repository file is touched.

## Rulings on the round-2 critique (2026-12-06)

Critique: `critique_r2.md`, verdict **CHANGES_REQUESTED (Critical 0, Important 2, Minor 3)**. All eleven round-1
findings are recorded as RESOLVED and must not be touched. The two new Important findings and the three Minors are
accepted as binding requirements for revision 3.

| # | Finding | Ruling |
|---|---|---|
| I1 (new) | D1's single `seq` per key-down breaks the expiry token: `expire(seq)` deletes **every** entry carrying it, so with `["J","K"]` window 50 and `["J","L"]` window 2000 the +50 ms timer drops both and the L press is swallowed with nothing fired, where master fires. C3 and C5 claim the token is "untouched"; no test or bench config in the plan reaches the shape | **Accepted, with the critic's ruling: per-entry token identity outranks D1's "build it once" wording.** The token must identify one entry, so it is allocated per arm. The round-1 lint constraint stays binding: at most 7 parameters including `self`, no `#[allow]`. The allocation mechanism is the architect's. A red is added for **two shapes of one table with different deadlines** (the `["J","K"]` 50 ms plus `["J","L"]` 2000 ms case), and C3 and C5 may no longer claim the token is untouched unless it is. |
| I2 (new) | D8's FU-O1 ruling text ("one step never consumes two identities of the same key", "the shape is unreachable") is contradicted by the code and by its own deliverable - a `DueHold` and an `AwaitSecond` of one key do fire in one step - and the scripted assertion passes on a swap, which is the mis-assignment FU-O1 names; nothing asserts the shape was reached | **Accepted.** D8's ruling text is corrected to what the code does. The scripted assertion must fail on a swap (the mis-assignment FU-O1 names), and the test must assert that the shape was actually reached, so a green test cannot come from an unreached shape. |
| M1 | The restructured signature has **seven** parameters including `self`, not six; the lint margin is zero | **Accepted.** The cut states the real count. The constraint is "at most 7 including `self`", so there is no spare parameter. |
| M2 | The coverage scenario no longer pins D2's sided wait after C7 | **Accepted.** Either a case that fails when the wait is widened is added, or the cut says why none is needed. |
| M3 | The latency table counts the fed-once lookup once, although rules 1-2 run in both `would_consult` and `on_key_down` | **Accepted.** The table states the real count, or explains why one lookup suffices. |

### Scope of revision 3

- Delta only: D1 and the `KeyDown` context (token allocation), D8 and its scripted test, the two commit bodies that
  claim the token is untouched, the latency table, the parameter count, the sided-wait coverage, and the Revision table.
  Nothing else moves.
- The Revision table gains a **"Revision 3"** entry per finding (`I1`, `I2`, `M1`, `M2`, `M3`).
- If per-entry token allocation cannot coexist with the 7-parameter limit without an `#[allow]`, say so and propose the
  grouping that satisfies both; do not silence the lint.

## Rulings on the round-3 critique (2026-12-06)

Critique: `critique_r3.md`, verdict **CHANGES_REQUESTED (Critical 0, Important 1, Minor 1)**. All five round-2 findings
are recorded as RESOLVED. The two remaining findings are one-sentence fixes that change no design, so no fourth critique
round is run: the orchestrator verifies them directly and the developer re-checks them before implementing C3 and C6.

| # | Finding | Ruling |
|---|---|---|
| R3-I1 | The deviation that replaces I1's red with a scratch edit requires the red text to be recorded, and the cut never says so: `impl.md` appears nowhere in it, while `spec.md:32-33` already makes `impl.md` the place where a mutation proof is shown | **Accepted.** One sentence in C3 and the checklist line at `cut.md:742` state that the developer records the scratch edit's real red text in `impl.md`, and that the two deadline tests are labelled **pins** in the ledger, not reds. |
| R3-M1 | C6's coverage note (`cut.md:550`) names three pins for the sided wait; two stay green under a widened wait (`a_key_of_a_modifier_only_step_waits`, and the second case of `sided_shift_in_a_sequence_step_matches_only_its_side`, which presses RShift before F13), so only the new C5 test pins it | **Accepted.** The note names only the C5 test as the sided-wait pin; the other two are coverage. |
| The I1 deviation | The critic recommends accepting the pins plus the scratch-edit proof | **Accepted.** No tree of this plan can be red: `master` already allocates the token per arm, and the only red tree would be revision 2's shape of C3, which revision 3 does not build. The critic owns the unsatisfiable round-2 wording. |

### Closing this round

After the two fixes the cut is **approved for implementation**.
