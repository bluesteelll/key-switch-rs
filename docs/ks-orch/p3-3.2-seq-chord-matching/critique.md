# Architecture critique: p3-3.2-seq-chord-matching (round 1)

Verdict: CHANGES_REQUESTED (Critical 0, Important 5, Minor 6)
Plan: `<orch>/p3-3.2-seq-chord-matching/cut.md` (613 lines, sixteen commits, `CUT READY`)
Code read at: `ad578082cf0479dab67212c5b1b358ce0ed35e9f` (`master`, working tree clean)
Spec: `<orch>/p3-3.2-seq-chord-matching/spec.md`; binding answers: `answers.md` (Q1-Q7, all accepted as recommended)

## Summary

The lane's shape is right: every change is plain data inside `Engine::on_key`, the trigger-key
rule reuses `matching::combo_matches`, the wait is a fourth outcome that moves no deadline and asks
for no timer, chords keep their documented "any modifiers" behaviour, and the fed-once rule is
expressed with a per-key-down number instead of an allocation. The latency direction is honest:
unrelated key-downs lose the live title read, the two `to_lowercase` `String`s and the whole feed.
No hook, timer, install, IPC path, executor path or `SendInput` path is touched, and nothing in the
design can make a key stick, eat a key that fired, panic in a callback or cost the hook its
`LowLevelHooksTimeout`.

Five defects must be fixed before the developer starts. Two are in the design (a fed-once record that
holds one shape per table, and signatures that break gate 2), one is a red that cannot be red, one
is a test assertion that is not an engine invariant, and one is a commit map that does not carry the
documentation the Breaking change requires.

## The orchestrator's eleven checks

| # | Check | Verdict |
|---|---|---|
| 1 | Trigger-key rule for steps (KS-15) against the spec | Sound. D1 is `combo_matches`, which is already `is_trigger_key && keys_down && (allow_extra_modifiers \|\| modifiers equal)` (`src/engine/matching.rs:74-83`). An unrelated key now aborts the entry and fails the step-0 test, so it neither completes nor re-arms and passes. One unstated asymmetry: M3. |
| 2 | Modifier wait (KS-16): deadline, timer, `seq` discipline | Sound. `Waiting` touches neither `expires_at` nor `seq` and requests no timer, so the entry's own timer still drops it and a modifier held for ever cannot keep it alive. The `ModifierSet` disambiguation (`engine::modifiers`, not `data::key_spec`) is called out explicitly. |
| 3 | Exact modifiers on steps, the Breaking change, the two rewritten scenarios | Coherent. `sided_shift_in_a_sequence_step_matches_only_its_side` (`src/engine/scenarios.rs:1413-1442`) and `win_in_the_last_sequence_step_does_not_swallow_its_key_up` (`:1445-1463`) both press the modifier before step 0, so C7's exact rule would stop step 0 from matching; the rewrite presses it after step 0, which D2's wait makes possible. But the scenario that is supposed to pin the rule cannot fail: I3. |
| 4 | Deletion of `mark_completed` and both key lists (F1) | The deletion is right; the argument for it is partly wrong. `mark_completed` (`src/engine/keys.rs:254-261`) upgrades `Unknown` and `RepeatSuppressed` to `Suppressed`; `is_blocked` (`:272-275`) reads false for `RepeatSuppressed`, so the `Unknown` case is the defect, as the cut says. The claim that a guarded version for `RepeatSuppressed` "changes nothing observable" is false: M1. |
| 5 | `when:` after the match, the narrower `would_consult` | Sound and consistent with answers.md Q3. The condition is still asked before any mutation, so a false `when:` neither advances nor resets a pending entry (`book/src/config/kinds.md:82`). Skipping the feed for an unrelated key also skips the expired-entry `retain`, which changes no outcome: the entry's own timer drops it, and a later consult drops it before it matches. |
| 6 | Known issue 19 under the one-winner rule | The rule is right and allocation-free (the completion record reuses the removed entry's `Vec`), but the record holds one shape per table, so the guarantee fails when a key-down completes two shapes: I1. |
| 7 | FU-O1's synthetic config and lane 2's five collector append sites | The config does reach the shape, D8's ruling is sound (a `DueHold`'s due is always at or before the time the next press of its key can arm, so `fire_closed_windows` cannot reach a later press's `AwaitSecond`), and the five append sites in `src/engine/gestures.rs` (`press` `:203`/`:210`, `release` `:299`, `other_key_down` `:365`, `on_timer` `:409`, `fire_closed_windows` `:437`) are untouched. The scripted test's assertion is wrong: I4. |
| 8 | The bench gate: derived key-down statistic, probe on P, R20, `NOT MEASURED` | The construction checks out: `r19_unbound_key` cycles `[WM_KEYDOWN, WM_KEYUP]` from index 0 (`src/bench.rs:841-849`), so even indices are key-downs, and R19w's four title clauses sit on chords 1 and 3 and sequences 1 and 3 (`src/bench.rs:459-469`), the kinds whose `when:` is asked before the keys are compared. The statistic's robustness is not stated: M4. |
| 9 | The sixteen-commit map | One coherent item per commit, reds named with their tree, no overlap. Two defects: a red that is green on its tree (I3) and a map that omits most of D9's documentation (I5). |
| 10 | The latency statement | Honest in direction and in the paths it names. Two imprecisions: `AppEquals` allocates only for non-ASCII (`src/data/condition.rs:80-86`), and D2 adds a suppression the statement does not mention: M2, M6. |
| 11 | The docs list and `cfgcheck` | The list is right and the anchors exist (`README.md:316`, `:652`, `:976`; `src/config/default_config.ron:217-220`; `book/src/config/kinds.md:51`, `:74`, `:77`, `:78`, `:82`, `:91`, `:97`, `:100`, `:142`, `:144`, `:146`, `:149`; `book/src/config/known-issues.md:49-51`). The commits do not carry it: I5. |

## Critical (implementation must not start)

None. Nothing in the design puts work, a lock, an allocation, a Win32 call or a process query on the
hook thread; no path can end without `CallNextHookEx` or `LRESULT(1)`; no new `unsafe`, no new
shared state, no new `SendInput` path.

## Important (must be resolved; options may be discussed)

### I1. The fed-once record holds one shape per table, so a key-down that completes two shapes lets a later binding re-arm the first

Where: cut D7 (the `completed` field and rules 1-5), cut C11; `src/engine/mod.rs:820-933` (the
binding loop, which has no `break` after a completion), `src/engine/sequences.rs:84-131`,
`src/engine/chords.rs:86-124`.

Problem: D7 stores the completion mark as one slot per table,
`completed: Option<(u64, Vec<KeyCombination>)>` for `Sequences` and
`completed: Option<(u64, Vec<KeySpec>)>` for `Chords`, filled by moving the removed entry's keys
into it. Rule 2 protects a later binding only while that slot still names its shape. `Engine::on_key_down`
keeps iterating after a completion, so one key-down can complete two different shapes of the same
table; the second completion overwrites the first, and a third binding that repeats the first shape
finds no pending entry (rule 1) and a slot naming another shape (rule 2). It falls through and
re-arms the shape this very key-down already completed.

Consequence (chords, the simpler case): three bindings in file order, all two keys, so the stable
`sort_by_specificity` keeps the order: `chord ["J","K"]` action A1, `chord ["K","L"]` action A2,
`chord ["J","K"]` action A3. Press J (b1 arms `{J,K}`, b3 is stopped by rule 1), press L (b2 arms
`{K,L}`), press K: b1 completes and fires A1 and writes `(event,{J,K})`; b2 completes and fires A2
and overwrites the slot with `(event,{K,L})`; b3 sees neither rule, K is a member of `{J,K}`, so it
arms a fresh attempt with A3. The next J inside the window completes that attempt and fires A3. The
chord bound twice fires again for a further J inside the window, and the second binding's action
runs: exactly the symptom known issue 19 describes, in a config the lane claims to fix. With A3 an
`OpenUrl` or `Launch`, a program the owner did not ask for starts. The sequence case is the same
shape: `["F13","F13"]`, `["F13","F13+F14"]`, `["F13","F13"]` all complete on the second F13 press
with F14 held, and the third binding re-arms `["F13","F13"]` on that key-down.

Confidence: CONFIRMED (the plan's data structure and rules, and `src/engine/mod.rs:820-933`).

Breaks: known issue 19, roadmap item 3.2, the one-winner rule of item 1.6, the lane's goal 6.

What is needed: the fed-once guarantee must hold for every shape a key-down feeds, for the whole
key-down, whatever the order of the bindings and however many shapes complete. The plan must either
keep one mark per shape for the duration of a key-down, or prove with a test that a key-down cannot
complete two shapes of one table and that no later binding can re-arm a shape this key-down
completed. The three-binding cases above belong in C10 as reds.

### I2. The signatures the cut fixes break gate 2: `clippy::too_many_arguments` fires from C3 on

Where: cut D1 (the final `on_key_down` signature), cut C3, C7, C11; `src/engine/sequences.rs:71-79`,
`src/engine/chords.rs:72-79`.

Problem: `clippy::too_many_arguments` is on by default (`clippy::complexity`), its threshold is 7,
and it counts `self`. There is no `#[allow(clippy::too_many_arguments)]` anywhere in `src`, no
`clippy.toml` and no `[lints]` table in `Cargo.toml` (grep over `*.rs` and `*.toml` returns
nothing). Today `Sequences::on_key_down` has exactly seven inputs (`self`, `held`, `action`,
`steps`, `max_gap`, `now`, `seq`) and `Chords::on_key_down` has exactly seven (`self`, `vk`,
`action`, `chord_keys`, `window`, `now`, `seq`), which is why neither lints. C3 adds `vk`
(eight), C7 adds `allow_extra_modifiers` (nine), C11 adds `event` (ten), and C11 adds `event` to
`Chords::on_key_down` (eight). Every one of those commits fails
`cargo clippy --all-targets --locked -- -D warnings`.

Consequence: the cut's claim that every commit except the declared reds passes the three gates is
false at C3, C7 and C11. The developer reaches C3, sees a gate-2 failure on a lint the plan did not
anticipate, and must either restructure a signature the cut calls "the final shape" or add an
`#[allow]` the cut's own risk section forbids for lints it did not expect.

Confidence: CONFIRMED (no allow, no threshold override in the tree; the two current signatures sit
exactly at the threshold).

Breaks: the quality gate (CLAUDE.md gate 2), the cut's readiness checklist ("Every commit passes fmt,
`clippy -D warnings` and `test --locked`").

What is needed: the plan must state how the two signatures stay inside the lint's threshold, or
decide on a written `#[allow]` with its reason, and the decision must be made before C3, not at
C11. Nothing about the behaviour depends on the choice; the per-key-down context (`vk`, `event`,
`now`, `seq`, the flag) is the obvious thing to group, but the shape is the architect's call.

### I3. C6 declares four reds; one of them is green on the C5 tree and cannot fail on any tree

Where: cut C6 (the four declared reds and its "Gate: `cargo test` fails on exactly these four
tests"), cut acceptance mapping row "Spec: scenario (exact steps)"; `src/engine/sequences.rs:91`,
`:108-110`.

Problem: C6's scenario `an_unnamed_modifier_breaks_a_later_step` is described as
`["F13","Ctrl+S"]`: after F13, Ctrl waits, Shift passes and breaks the entry, S passes and fires
nothing, with the predicted red "in the first, S is suppressed and fires". On the C5 tree the wait
already exists (D2 is complete at C5), and Shift is a modifier `names_modifier(&steps[1], VK_LSHIFT)`
does not name, with `allow_extra_modifiers` false, so the Shift key-down takes D2's third branch:
the entry is removed at `src/engine/sequences.rs:108-110` and the key-down is checked as step 0,
where `is_trigger_key(F13, VK_LSHIFT)` is false. The subsequent S key-down finds no entry and is
not step 0's trigger, so it passes and nothing fires. The scenario is green at C5, and it is green
on `master` too, for the same reason: the entry is destroyed by the unnamed Shift, not by the
exact-modifier clause. It cannot fail on any tree in the lane, so it pins nothing.

Consequence: C6's stated gate is false (three tests fail, not four), the tester's red-first
verification of C6 trips over a test that does not fail for the stated reason, and the acceptance
line "Ctrl+Shift+S after F13 fires nothing and S passes" ends up covered by a test that also passes
before the lane. The exact-modifier clause itself is still pinned, by the unit test
`a_step_does_not_match_with_an_unnamed_modifier_held` and by
`allow_extra_modifiers_lets_a_later_step_match`, so no behaviour is left unproven; what is wrong is
the red list and the value of one scenario.

Confidence: CONFIRMED (D2's branch order in the cut and `src/engine/sequences.rs:91-131`).

Breaks: the red-first discipline (CLAUDE.md "Work is red-first"), the cut's commit-map gate claim,
the acceptance mapping's "C6 red".

What is needed: the plan must either drop that scenario from C6's red list and say what it pins
(it pins the abort of an unnamed modifier, which D2 already delivers at C5), or replace it with a
scenario that can fail for the exact-modifier reason. The most reachable one is step 0: with Ctrl
held before F13, `combo_matches(F13, F13, {Ctrl,F13}, false)` is false after C7, so F13 passes and
nothing arms, where `master` suppresses it and arms. That is also the shape the two rewritten
scenarios (`src/engine/scenarios.rs:1413`, `:1445`) already have, so the plan should say that
those two rewrites are C7's evidence for the Breaking change rather than carrying a red that is
green.

### I4. D8's scripted test asserts an invariant the engine does not have, and its failure mode has no ruling

Where: cut D8 (the deliverable and the pre-declared branch), cut C14;
`src/engine/testing.rs:677-719` (`advance_ms` runs every due timer in one step),
`:1087-1105` (`push_step` collects `consumed` for the whole step), `:1244-1245`
(`MAX_GESTURE_FIRES`).

Problem: D8 asks for a deterministic test that reaches "a `DueHold` and an `AwaitSecond` record
alive on the same key at once, through `advance_ms_stalled`" and "asserts over `steps()` that no
step consumes two identities of the same key". The shape is reachable with the proposed config
(`Ctrl+CapsLock` Hold(200) arms press 1 and leaves a `DueHold` whose timer was armed at the
press; `CapsLock` Tap(200) + DoubleTap(300) arm press 2 and leave an `AwaitSecond` whose timer
was armed at its key-up), and D8's ruling is sound. But `advance_ms` loops over every timer that
falls due up to its target and pushes **one** step at the end, so the `DueHold`'s timer and the
`AwaitSecond`'s timer both run inside a single step and `Step.consumed` holds two identities of
the key CapsLock. "No step consumes two identities of the same key" is therefore not an engine
invariant: the engine legitimately fires two gestures of two different presses of one key in one
step, one identity each. The invariant the oracle needs is per fire, not per step.

Consequence: the developer writes the test as specified, it is red on the parent for the very shape
it constructs, and the pre-declared branch does not cover it: FU-O2 is filed only "if any property
is red on the parent with the new config", and a red scripted test is not a property. The lane's
FU-O1 deliverable then either stalls on a red with no ruling or is quietly weakened, and the
claim-by-key rule of lane 2 stays unproven either way.

Confidence: CONFIRMED (`src/engine/testing.rs:685-702` and `:1094-1105`; the two timers are armed
by `Engine::on_key_down` at `src/engine/mod.rs:807-814` and `Engine::on_key_up` at `:990-994`).

Breaks: FU-O1 (`<orch>/phase-3/follow-ups.md`), notes-from-lane-2.md, the cut's C14 gate claim.

What is needed: the test must assert what the oracle relies on, that each gesture fire consumes
exactly one identity and that no identity is consumed twice, and the plan must say what happens if
that scripted test is red on the parent (it is not a property, so FU-O2's wording does not reach
it). Note that the shape `notes-from-lane-2.md` asks for is "a multi-key group and a single-key
binding on the same key" that "fires both in one timer step": a step that fires both necessarily
consumes two identities of that key, so the assertion as written contradicts the shape it is built
to exercise.

### I5. The commit map does not carry the documentation D9 requires, so the Breaking change would merge with the book and README contradicting it

Where: cut D9 against the touch lists of C3, C5, C7, C9, C11, C13, C16; `README.md:316`,
`README.md:652`, `book/src/config/known-issues.md:49-50`, `book/src/config/kinds.md:74`,
`book/src/config/kinds.md:146`, `src/config/schema.rs:123`, `src/config/schema.rs:134`,
`src/engine/sequences.rs:18-23`, `src/engine/mod.rs:247-249`.

Problem: D9 lists the documentation the lane must change, and the readiness checklist asserts "No
hidden behaviour change: every config-visible change lists its README, `default_config.ron` and
`CHANGELOG.md` edits". The commit map delivers only a part of it:

- `book/src/config/known-issues.md` rows 17 (`:49`, KS-15) and 18 (`:50`, KS-16) and the "as of"
  line (`:6`) are in D9; only C11 touches that file, and only for row 19 (`:51`).
- `book/src/config/kinds.md` section 9.2 item 8 (`:146`, the duplicate-chord defect) and section 9.3
  (`:149`) are in D9; no commit names them. C11 names only section 8.3 (`:91`).
- `book/src/config/triggers-conditions.md` section 12.4 (`:225-226`) is in D9; the only commit that
  touches the file is C16, which re-pins permalinks.
- `README.md`: C7 names only the flag row `:652`. D9 also requires `:309-317` and `:353-357`
  (the exact-modifier prose, including `:316` "a load error on `sequence` and `chord`"),
  `:390-431` (the two kind rows, the Emacs example, the suppression note) and `:976`.
- `src/config/default_config.ron`: C7 names only `:217-220`; D9 also requires the kinds header
  `:19-37` and the commented examples `:351-364`.
- `src/config/schema.rs`: D9 requires the two rustdoc examples (`:123` `["g","g"]`, `:134`
  `["j","k"]`) to become `["F13","F14"]`; C7 touches the file for the flag's rustdoc only.
- `src/engine/sequences.rs:18-23` (the module doc's key-up-suppression paragraph, which describes
  the mechanism C9 deletes) and `src/engine/mod.rs:247-249` (the known-defects line naming KS-15 and
  KS-16) are in D9; no commit names either. C9 names `mod.rs:215-217` and C13 `mod.rs:202-204`.

Consequence: implemented from the commit map, the lane merges with `README.md:316` and `:652`
still saying `allow_extra_modifiers` is "a load error on `sequence` and `chord`", with
`kinds.md:74` still saying "extra modifiers do not matter" for a step, with rows 17 and 18 of the
published known-issues table still **Open**, with `kinds.md:146` still describing the duplicate
chord defect the lane fixes, and with a source comment describing a completion mark that no longer
exists. The Breaking change is a config-visible change whose user-facing documentation the plan
promises and the map does not deliver.

Confidence: CONFIRMED (D9 against the sixteen touch lists; every anchor verified in the tree).

Breaks: the lane's own rule "no hidden behaviour change", CLAUDE.md's docs rule (a change that
alters config semantics updates `book/src/config/*.md`, `README.md` and `default_config.ron` in
the same lane), the cut's readiness checklist.

What is needed: every D9 item must name the commit that carries it, or the plan must add one
documentation commit that carries the remainder and say which items it takes. The two known-issues
rows and the README/default-config prose belong in the commit that changes the meaning (C3 for row
17, C5 for row 18, C7 for the flag and the exact-modifier prose), not in a re-pinning commit.

## Minor (improvements, not blockers)

### M1. F1's argument for deletion over a guarded function is right in its conclusion and wrong in one premise

Where: cut D5 ("Why delete and not guard" and "Rejected"); `src/engine/keys.rs:254-261`
(`mark_completed`), `:272-275` (`is_blocked`), `:283-291` (`take_blocked`), `:304-311`
(`alt_or_win_down_in_windows`), `src/engine/mod.rs:955-956` (the repeat's `is_blocked` read).

Problem: the cut says a guarded `mark_completed` kept for the `RepeatSuppressed` case "changes
nothing observable, because `is_blocked` already read false for it". The upgrade from
`RepeatSuppressed` to `Suppressed` is read in two other places: `is_blocked` becomes true, so
the key's later auto-repeats are swallowed at `src/engine/mod.rs:955-956`, and
`alt_or_win_down_in_windows` stops counting the key for the menu mask. The deletion therefore does
change behaviour for such a key: after a completion its repeats pass and it keeps counting for the
mask, where on `master` they were swallowed and it stopped counting. That is the right outcome
(F1: only keys whose key-down was suppressed are blocked), and the cut's "Consequences, stated"
paragraph does say the record is no longer upgraded, but it calls the change unobservable.

Consequence: a key whose key-down the engine never saw and whose auto-repeat it swallowed (a press
while remapping was off, a higher-integrity window) now emits its later repeats to Windows after a
chord or sequence completes, and counts for the mask. No key sticks: `take_blocked` still swallows
its key-up unless the witness reports the key down. Nobody looks for the change, because the cut
declares there is none, and no scenario pins it.

Confidence: CONFIRMED.

Breaks: nothing; the finding is about the plan's reasoning and its test coverage.

What is needed: state the actual behaviour change for a `RepeatSuppressed` record (repeats pass,
the mask still counts it) and either pin it with a scenario next to
`a_completed_chord_leaves_a_key_with_no_record_alone` or say why it needs none.

### M2. The lane-wide monotonicity claim is false: D2's wait adds suppressions

Where: cut Risks ("Monotonicity"), cut C7's invariant (correctly scoped to D1);
`src/engine/sequences.rs:108-131`, `src/engine/mod.rs:964-971`, `:1030`.

Problem: the risk section says "no key-down that passed before is suppressed now". That is true of
D1 and of C7, and false of the lane as a whole: D2 keeps an entry alive that `master` aborts, so
the key-down that completes the surviving step is suppressed where it passed before.

Consequence: `["F13","Ctrl+S"]`, F13 then Ctrl then S: on `master` the Ctrl press aborts the
entry, so S passes; after the lane S is suppressed and fires. Under a held Alt or Win
(`["F13","Alt+S"]`, RAlt then S) that new suppression also asks for the menu mask key
(`src/engine/mod.rs:1030`), a synthesized event that did not happen before. No key can stick: a
suppressed key-down marks the key blocked, so its repeats and its key-up are suppressed too, and
the property net's press-symmetry invariant is what actually covers it. The argument the cut gives
for that safety is the wrong one.

Confidence: CONFIRMED.

Breaks: nothing; the risk analysis must be corrected so the developer and the tester look at the
right invariant.

What is needed: state that D2 adds suppressions (the completing key-down of a step that `master`
aborted) and that the safety argument is the per-key record plus press symmetry, not monotonicity.

### M3. The wait is stricter than the match: the other side of a family the step names aborts the entry

Where: cut D2 (`names_modifier`), `src/data/key_spec.rs:131-145`, `src/engine/matching.rs:74-83`,
`src/engine/scenarios.rs:1413-1442`.

Problem: `names_modifier` is sided (`key.modifier().is_some() && key.accepts(vk)`), while
`combo_matches` accepts a step whose named side is held even when the other side of the family is
held too (`keys_down` wants the named key, and families compare once). So a key-down that would
not prevent the step from matching still destroys the pending entry.

Consequence: `["F13","LShift+F14"]`: F13 arms, LShift waits, RShift is a modifier the step does not
name on that side, so the entry is removed and F14 then passes with nothing fired, although
holding both Shifts would have completed the step. The rewritten second case of
`sided_shift_in_a_sequence_step_matches_only_its_side` passes for exactly this reason, so the
asymmetry is load-bearing.

Confidence: CONFIRMED.

Breaks: nothing; the spec's letter ("a modifier that step N names") supports the sided reading.

What is needed: either state the asymmetry in the cut and in `book/src/config/kinds.md` section
8.2, or make the wait follow the same sidedness rule as the match. The first is enough if the cut
says it.

### M4. The bench gate's statistic and margin are not stated against the noise of a mean

Where: cut D10 (the gate and the probe), `src/bench.rs:216-232` (`summary`), `:841-849`,
`:1871-1885`.

Problem: the gate is a 0.1 microsecond bound on a difference of means over 1000 key-down samples
per row. One 1 ms scheduling hiccup inside a key-down sample moves that row's mean by 1
microsecond, ten times the margin. The cut says the tester runs three runs on P and three on H in
one session, but not how the three are combined, and not what the tester does when the probe on P
fails for noise rather than for a missing cost.

Consequence: the gate can breach on H for a reason unrelated to the lane (a defect per CLAUDE.md's
comparison rules unless the cut justified the work), or the probe can fail on P for noise, in which
case the honest `NOT MEASURED` rule (answers.md Q2) leaves the lane's headline latency claim
unmeasured. Lane 1's analyst already warned that a skipped comparison reads as a pass; the cut
fixes the silence but not the noise.

Confidence: CONFIRMED for the mechanism, PLAUSIBLE for how often it bites on the owner's machine.

Breaks: nothing; the `NOT MEASURED` rule is right and must stay.

What is needed: state the aggregation over the three runs and the noise rule (for example the
median of the three means, and a rerun when the probe's difference is inside the row's own spread),
or pick the statistic the notes also offered.

### M5. FU-O3, which the orchestrator's Q4 answer requires, is not in the cut's follow-ups table

Where: `answers.md` Q4; cut "Questions for the orchestrator" 4; cut "Follow-ups (out of scope,
named)" (which lists FU-O2, known issue 15, FU-B1/FU-W1/FU-S1/FU-B2 and the KS-30/KS-32 rows, but
not FU-O3); cut readiness checklist (which names FU-O3).

Problem: the binding answer is "implement D2 as the spec states (modifier-only) and file the wider
rule as FU-O3" with the `["F13","F14+F15"]` example. The cut recommends it and the checklist
mentions it, but no table row, commit or owner files it.

Consequence: the wider "strict subset of the next step" rule, which `book/src/roadmap.md:723` and
KS-16's suggested fix both phrase, can be lost between lanes, and the roadmap wording stays
unreconciled until someone remembers it.

Confidence: CONFIRMED.

Breaks: nothing.

What is needed: a row in the follow-ups table with the example and an owner.

### M6. Citation drift and two imprecise claims in the cut

Where: cut C8 (`src/engine/mod.rs:940-941` for the repeat's `is_blocked` read: it is
`:955-956`); cut acceptance mapping (`roadmap.md:727` for item 3.2's **Acceptance** line: it is
`:729`; `roadmap.md:766` for item 3.5's "when: is evaluated after the keys match": it is
`:764`, inside **What**); cut D8 (`src/engine/properties.rs:486` for the seed formula: it is
`:492`; `:136-214` for `CONFIGS`: it is `:136-229`); cut "Win32 API choices"
(`src/engine/mod.rs:31-37` for `#![forbid(unsafe_code)]`: the attribute is at `:251`, `:31-37`
is the paragraph that names it); cut D6 and the latency table ("for `AppEquals` two more"
`String`s at `src/data/condition.rs:84`).

Problem: the anchors are close enough to find, and one claim is quantitatively wrong:
`AppEquals` goes through `equal_ignoring_case` (`src/data/condition.rs:80-86`), which compares
ASCII without allocating, so the two `String`s exist only for a non-ASCII title or executable name.

Consequence: a developer following `mod.rs:940-941` lands in a comment; the latency statement
overstates what an `AppEquals` condition costs on the common ASCII path.

Confidence: CONFIRMED.

Breaks: nothing.

What is needed: correct the anchors and the `AppEquals` clause.

## Previous findings

Round 1: none. This is the first critique of this cut.

## Strengths to keep

- The re-location table is the most careful I have seen in this phase: every spec anchor is re-pinned
  at `ad57808` with a status, and the ones I checked (`src/engine/mod.rs:872-905`, `:906-908`,
  `:900-902`, `:926-928`, `:780-783`, `:759-777`, `:352-375`; `src/engine/matching.rs:53-55`,
  `:62-67`, `:74-83`; `src/engine/keys.rs:254-261`, `:272-275`, `:283-291`;
  `src/engine/chords.rs:81-83`, `:141-143`, `:310-336`, `:338`; `src/engine/sequences.rs:57-60`,
  `:71-79`, `:156`; `src/config/loader.rs:496-504`, `:568`, `:2361`;
  `src/engine/scenarios.rs:1413`, `:1445`, `:3628`, `:3651`; `src/bench.rs:209-213`, `:841-849`,
  `:895-907`, `:914-931`, `:1957-1976`, `:1871-1885`) are exact.
- D2's explicit disambiguation of the two `ModifierSet`s, and its statement that a wait moves no
  deadline and asks for no timer, is the kind of thing that prevents a stuck entry.
- D1's red-first split (trigger key at C3, exact modifiers at C7) keeps one meaning per commit.
- The decision to delete `mark_completed` rather than guard it is right, and the scope report's
  mutation evidence is used rather than asserted.
- D8's ruling is sound and, unusually, holds for every config rather than only for the one it
  ships: a `DueHold`'s due time is never later than the time the next press of its key can arm,
  so `fire_closed_windows` cannot reach a later press's `AwaitSecond`.
- The lane names what it does not do (FU-O2, FU-O3, known issue 15) and keeps `src/data/sequence.rs`
  and `src/engine/gestures.rs` out of the touch set.

## Open questions for the architect

1. **The fed-once record (I1).** Per shape for the whole key-down, or a proof that a key-down cannot
   complete two shapes of one table? The second is contradicted by the three-binding cases in I1,
   so the first is the only consistent reading; the representation is the architect's call.
2. **The wait's sidedness (M3).** Keep `names_modifier`'s sided rule and document it, or widen the
   wait to what `combo_matches` would accept? Recommendation: keep it, because a wait wider than
   the match would keep an entry alive for a held set the match then rejects.
3. **R20's config.** `TYPING_CONFIG`'s `["F13","F16"]` (`src/bench.rs:303`) still starts and
   completes under the new rule, so the evidence row measures what it says; using the fifty-binding
   config instead would make it comparable with R19e. Evidence only, either way.
4. **`Waiting` and the harness.** `Step` records suppression, mask and fires, not outcomes, so a
   wait is invisible to the property net. No acceptance line needs it; a sentence in the cut would
   save the tester a question.

## Absent topics (walked, no consequence)

- **Hook installation, thread affinity, uninstall paths (KS-01, R3, R10).** The lane adds no hook, no
  timer, no install and no thread; the sequence and chord expiry timers keep going through
  `Ids::request` to the main thread.
- **Input synthesis and the injected-event sentinel (R2, KS-36).** No `SendInput` path is added or
  changed, so no new sentinel path exists.
- **Suppression lifetime of a key (KS-06, KS-10, KS-12, KS-19).** The lane only removes marks (F1)
  and only removes matches (D1); the per-key record still follows the event, so no key-up can reach
  Windows without its key-down or be swallowed after one. D2 adds a suppression, which M2 covers.
- **Shared state and atomics (R3, R4).** The new fields are engine-local plain data: no `static mut`,
  no lock, no new atomic, no ordering to state.
- **Config and hot reload (KS-17, KS-18, KS-21..KS-24).** No schema field is added; the only loader
  change narrows a rejection from "not `Combo`" to "`Chord`"; `Engine::reset` rebuilds both tables
  (`src/engine/mod.rs:761-762`), so no fed-once mark survives a reload, `swch off`/`on`, a
  foreground change, a desktop switch or a hook reinstall.
- **Process boundary, elevation, pipe DACL, token inheritance (KS-02, KS-09, KS-20, KS-26).** Nothing
  in the lane touches a process, a pipe or a token.
- **House style (R5, R6).** No new public variant and no new positional argument on
  `Binding::new`; `SequenceOutcome` and `ChordOutcome` are `pub(super)` and gain no `Display` arm.
- **`src/data/sequence.rs` versus `src/engine/sequences.rs`.** The cut keeps the macro action out of
  the touch set explicitly.

## What this critique did not verify

No build, no test run and no bench run: the predicted reds were checked by reading the code paths,
not by executing them, and the bench claims were checked against `src/bench.rs` rather than
measured. `phase-3/scope/3.2-seq-chord.md`, `phase-3/plan_draft.md`,
`phase-3/uiaccess/plan_revision.md`, `OWNER-DECISIONS.md` and lane 2's `results.md` and
`merge.md` were not read in full; `phase-3/follow-ups.md` (FU-O1, FU-G1) and lane 2's `cut.md`
section 8.3 were read for the FU-O1 claim and the five collector append sites. Every `file:line` in
this report was re-verified against the tree at `ad57808`.
