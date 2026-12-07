# Architecture critique, round 3 - lane p3-3.2-seq-chord-matching

- **Examined:** `<orch>/p3-3.2-seq-chord-matching/cut.md`, revision 3 (760 lines, last line `CUT READY`); tree `ad578082cf0479dab67212c5b1b358ce0ed35e9f`, clean.
- **Scope:** the delta from revision 2 to revision 3 (`cut.md:31`; `rulings.md:49-56`), every line the revision moved, and every rule it restated. The eleven round-1 findings stay closed (`rulings.md:37-39`).
- **Earlier reports:** `critique.md` (Critical 0, Important 5, Minor 6); `critique_r2.md` (Critical 0, Important 2, Minor 3).

## Verdict

**CHANGES_REQUESTED (Critical 0, Important 1, Minor 1)**

Two edits turn this into APPROVED: one sentence in C3 and in its checklist line (R3-I1), and one sentence in C6's coverage note (R3-M1). Nothing else in the revision is asked to change.

## Round-2 findings

| ID | Ruling | Status | Why |
|---|---|---|---|
| I1 - one token per key-down breaks `expire` | `rulings.md:43` | **RESOLVED**, with a deviation whose proof is still unrecorded (R3-I1) | `KeyDown` loses `seq`; the token is taken per arm where `master` takes it (`src/engine/mod.rs:878`, `:910`) and stored by the engine through `set_token(entry, seq)` (`cut.md:170-185`, `:517`); `Advanced` and `Started` carry `entry` (`cut.md:177-178`, `:211`); C3 and C5 no longer claim the token is untouched (`cut.md:520`, `:539`). The mechanism traces correctly (Walked, below). What is missing is the record of the scratch edit that replaces the red. |
| I2 - D8's ruling contradicted the code | `rulings.md:44` | **RESOLVED** | The ruling text now matches the code (`cut.md:339`); the script reaches the shape of two identities in one step (`cut.md:353-361`); three assertions pin it (`cut.md:363-367`): the oracle invariant, the shape-reached assertion (exactly one step with two marker fires mapped through `unmark`, `consumed.len() == 2`, both `VK_CAPITAL`, two different `seq`), which cannot pass vacuously, and the pairing `consumed == [(VK_CAPITAL, s1), (VK_CAPITAL, s2)]`, which fails on a swap. C14's branch asks which of the three failed and on which step (`cut.md:621`). |
| M1 - the parameter count | `rulings.md:45` | **RESOLVED** | Seven parameters including `self`, clippy's default threshold, the lint firing above it, zero margin, no `#[allow]` (`cut.md:144-155`, `:520`). |
| M2 - the sided wait lost its pin | `rulings.md:46` | **RESOLVED** | C5 gains `a_sided_wait_does_not_survive_the_other_side_of_the_family` (`cut.md:538`), and it is red under a widened wait: LShift stays held through the script, so at F14 `keys_down(LShift+F14, {LShift, F14})` holds (`src/engine/matching.rs:52-54`) and `held.modifiers()` equals the step's (`matching.rs:44-49`), so a surviving entry completes and fires. The note that lists what else pins it is wrong about two of its three names (R3-M1). |
| M3 - the latency table under-counted | `rulings.md:47` | **RESOLVED** | The rows count the pending lookup on an unrelated key, the fed-once rules twice for a consulted `sequence` and once for a `chord`, and the per-arm token plus `set_token`; D6's cost paragraph and the justification agree (`cut.md:296`, `:454-456`, `:465`). |

## Findings

### R3-I1 (Important) - the scratch edit that replaces I1's red leaves no record

**Where.** `cut.md:41` (the deviation note), `cut.md:518-519` (C3's two pins and the scratch edit), `cut.md:742` (the checklist's red-first exception); `rulings.md:43`; `spec.md:32-33`; `docs/WORKFLOW.md:21`, `:131`.

**Problem.** The deviation replaces the ruled red with two pins plus a scratch edit that is never committed. The cut states the pins, states that the edit is reverted, and stops there: `impl.md` appears nowhere in the cut, and no line asks the developer to record the scratch diff or the text of the two failures. The lane spec already sets the standard for this kind of proof - `spec.md:32-33` requires `impl.md` to show a mutation run for F1 - and the cut does not apply it at the one place where a fix lands without a committed red.

**Consequence.** The two pins are green on `master`, on C3 and on every later tree of the plan (`cut.md:519`), so the scratch edit is the only moment in the lane at which the defect is observable, and it lives in the developer's working tree. Nothing separates a real red from an accidental one: if the scratch edit does not compile, the run fails before either test executes, and a developer following `cut.md:519` literally has still seen both fail; if the edit shares the number with one arm only, one pin fails and the other does not, and nothing says which of the two is the defect. With the predicted shape - chords `["J","K"]` window 50 ms and `["J","L"]` window 2000 ms, `down L` firing nothing because `expire` removed both entries at the earlier deadline - no artifact is left for the reviewer of C3, the tester or the results-analyst to check, and the evidence dies with the reverted edit.

**Confidence.** CONFIRMED. `impl.md` has no match in `cut.md`; the scratch edit is mentioned only at `cut.md:41`, `:519` and `:742`, none of which records anything; `docs/WORKFLOW.md:21` and `:131` make `impl.md` the developer's artifact, and `spec.md:32-33` is the lane's own precedent for a mutation proof.

**Breaks.** The acceptance condition of the round-3 brief for the I1 deviation (the scratch edit's real red text is recorded); the lane's red-first rule, whose substitute here is the only fix in the plan with neither a committed red nor a written proof; `rulings.md:43`, which asked for a red and is being met in substance only.

**What is needed.** One sentence in C3, repeated in the checklist line at `cut.md:742`: before C4 the developer records in `impl.md` the scratch diff, the two failure messages verbatim, that they are the predicted ones (`down L` and `down F15` fire nothing), and that the working tree is clean after the revert. The cut names the file; the content stays the developer's.

### R3-M1 (Minor) - C6's coverage note names two tests that do not pin the sided wait

**Where.** `cut.md:550`. The tests it names are defined at `cut.md:527` (`a_key_of_a_modifier_only_step_waits`, a new C4 unit test that has no match anywhere under `src/` yet) and at `src/engine/scenarios.rs:1413-1442` (`sided_shift_in_a_sequence_step_matches_only_its_side`).

**Problem.** The note says the sided wait is pinned from C5 on by three things. Only the first pins it. `a_key_of_a_modifier_only_step_waits` is `[F13, Alt+Shift]`: LAlt waits and LShift completes, which holds under the sided wait and under a family-wide one, so it pins the wait's existence. The second case of `sided_shift_in_a_sequence_step_matches_only_its_side` presses RShift before F13 (`src/engine/scenarios.rs:1431-1442`), so no entry is pending when RShift arrives, and its F14 is not a modifier, so the pending branch aborts under both readings; it pins the match's sidedness, which is what D2 uses it for (`cut.md:224`).

**Consequence.** After C7, a regression that widens the wait to the other side of the family turns exactly one test red - `a_sided_wait_does_not_survive_the_other_side_of_the_family` - while the two tests the note names stay green. A reader of the note counts three pins for the sided wait and has one, which is the belief that lets a later revision drop the C5 test or read a red in it as a single-test flake.

**Confidence.** CONFIRMED. Traced in the plan and in the code: `keys_down` requires every key on its side and `held.modifiers()` compares families (`src/engine/matching.rs:44-49`, `:52-54`), the pending branch runs match, wait, abort in that order (`cut.md:218`), and the scenario's script is as cited.

**Breaks.** Nothing binding. Round-2 M2 is met by the C5 test (`rulings.md:46`); what is wrong is the note's account of the coverage.

**What is needed.** C6's note names `a_sided_wait_does_not_survive_the_other_side_of_the_family` as the sided-wait pin and says in one clause what each of the other two pins instead: the wait's existence, and the match's sidedness.

## Recommendation on the I1 deviation

**Accept the pins plus the scratch-edit proof.** No tree of this plan can be red, and I am not asking for one.

1. `master` already allocates the token per arm: `let seq = self.ids.next_seq();` before the sequence call at `src/engine/mod.rs:878` and before the chord call at `:910`, each passed to its shape module as the last argument (`:885`, `:913`) and used for the timer request (`:892`, `:921`). No tree this revision builds shares one number between two entries, so no red exists on any of them.
2. My round-2 wording asked for a red that fails on `master` for behaviour `master` already has. That was unsatisfiable as written, and I own it.
3. The only red tree is revision 2's shape of C3, which this revision does not build. Landing it to earn a red-first pair would put a known config-breaking defect on the branch between two commits and give C5 two meanings, which D1 forbids (`cut.md:41`). That is worse than a pin.
4. The substitute is sound: the two pins test the invariant `expire` relies on (`self.pending.retain(|p| p.seq != seq)`, `src/engine/sequences.rs:140-142`, `src/engine/chords.rs:129-131`), they are green on every tree of the plan, and the scratch edit produces the predicted red (`cut.md:519`).
5. The one condition is R3-I1. With the proof recorded in `impl.md`, I will not re-open the deviation.

## Walked, no consequence

- **The token mechanism** (`cut.md:170-185`, `:517`): the number is taken per arm where `master` takes it, `set_token(entry, seq)` runs in the same arm immediately after the shape call and before anything else touches the table, the placeholder `seq: 0` is safe because `Ids::next_seq` increments before it returns (`src/engine/mod.rs:361-364`), and the `expire` invariant is stated. Traced on chords `["J","K"]` 50 ms plus `["J","L"]` 2000 ms: the +50 ms timer drops only `{J,K}` and the L press completes `{J,L}`.
- **The `entry` index**: for an advance it is the `position` index and nothing is removed before the arm returns (`src/engine/sequences.rs:89-111`); for a fresh start it is the pushed entry's index, and the `index` binding of `if let Some(index) = ...` is out of scope after the abort (`:110-133`), so a stale index is not expressible without a refactor. The cut states the index's validity and its panic class (`cut.md:181`), which is the class of today's `self.pending[index]` (`src/engine/sequences.rs:92`, `src/engine/chords.rs:96`). Chords never abort (`src/engine/chords.rs:91-125`).
- **The parameter counts**: `Sequences::on_key_down` has seven including `self` (`cut.md:144-155`), `Chords::on_key_down` five (`cut.md:157-166`), `set_token` three (`cut.md:174`); no later commit adds a parameter to either `on_key_down` - C9 removes `last_step_keys` from `Completed` (`cut.md:216`), C11 adds `event` as a field of `KeyDown` (`cut.md:155`), and `would_consult` takes three (`cut.md:290`). There is no `#[allow(clippy::too_many_arguments)]` under `src/`, no `clippy.toml` and no `[lints]` table in `Cargo.toml`.
- **The acceptance ledger** (`cut.md:641-666`): its stated scope is the roadmap item, the lane spec's acceptance list and the two carried 3.5 lines (`cut.md:643`). The two deadline pins cover a ruling rather than one of those, so no row is owed; they are declared as pins at `cut.md:41`, `:518-519` and `:742`.
- **C5's stated reason for releasing RShift before F14** (`cut.md:538`): exact matching compares families, so RShift held would not block the completing key-down either (`src/engine/matching.rs:44-49`). The script detects a widened wait with or without the release, so nothing is owed.
- **The consistency sweep**: no `seq` field is left in `KeyDown`, the only surviving token claim is the accurate one that the token's numbering is untouched (`cut.md:520`), there is no six-parameter count and no single fed-once lookup, and C7's body carries no stale token claim.
- **Untouched surfaces**: nothing in the revision moves the hook callback, the injected-event sentinel, the purity of `src/engine`, config or hot-reload semantics, or the IPC and elevation boundary; the touch set (`cut.md:467`) is unchanged in kind.

## Open questions

1. **The clippy threshold.** Clippy's sources are not installed on this machine (`rustc --print sysroot` resolves to the stable toolchain directory and none of the `clippy_lints` or `clippy_config` paths exists), so the seven-parameter threshold rests on the round-1 ruling and on the architect's citation at `cut.md:155`. The check that settles it is the gate's own `cargo clippy --all-targets --locked -- -D warnings` on C3's tree; if the threshold were lower, C3 fails gate 2 and the grouping question of `rulings.md:55-56` reopens. The cut conforms to the ruling as written, so this is not a finding.
2. **The source of the recording condition.** My round-3 brief makes the deviation conditional on the scratch edit's real red text being recorded. If the orchestrator intended only that the edit is never committed, the requirement in R3-I1 is unchanged, because `spec.md:32-33` already makes `impl.md` the place where a mutation proof is shown.
3. **The F1 mutation proof** (`spec.md:32-33` against `cut.md:278`): the spec asks `impl.md` to show a mutation run, while the cut attributes that run to the scope report. This lies outside the delta and is not a finding; the check is one line in the lane's `impl.md` naming the run that was actually made.
