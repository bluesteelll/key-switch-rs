# Pack r1: lane p3-3.2-seq-chord-matching (roadmap item 3.2)

Read-only context pack for the reviewer, the tester and the results analyst of lane 3 of Phase 3.
Every line number below is a line in the tree at HEAD `9a75363` of `C:\projects\switch-rs` (branch
`fix/sequence-chord-matching`), unless the text says "master's anchor" or names a pinned sha.
Facts and anchors, no opinions; where a cut anchor has moved, the current one is given.

## 0. The tree this pack describes

| What | Value |
|---|---|
| Repository | `C:\projects\switch-rs` |
| Branch | `fix/sequence-chord-matching` |
| HEAD | `9a75363` "Docs: re-pin the moved permalinks and the facts lines" |
| Base | `master` = `origin/master` = `ad578082cf0479dab67212c5b1b358ce0ed35e9f` |
| Commits over master | 16 (`git log --oneline master..HEAD` lists C1..C16) |
| Working tree | clean (`git status --short` empty) |
| Diff vs master | 20 files, +1682 / -392 (`git diff --stat master...HEAD`) |
| Merged / pushed | no merge commit, no tag, no push |

Files the lane touches: `CHANGELOG.md`, `README.md`, `book/src/config/errors.md`,
`book/src/config/kinds.md`, `book/src/config/known-issues.md`, `book/src/config/matching.md`,
`book/src/config/structure.md`, `book/src/config/triggers-conditions.md`, `src/bench.rs`,
`src/config/default_config.ron`, `src/config/loader.rs`, `src/config/schema.rs`,
`src/data/binding.rs`, `src/engine/chords.rs`, `src/engine/keys.rs`, `src/engine/matching.rs`,
`src/engine/mod.rs`, `src/engine/properties.rs`, `src/engine/scenarios.rs`, `src/engine/sequences.rs`.

Not touched (the cut's "Not touched" list): `src/hook/*`, `src/core/*`, `src/platform/*`,
`src/logging/*`, `src/ipc.rs`, `src/system/*`, `src/data/sequence.rs`, `src/engine/gestures.rs`,
`src/engine/winner.rs`, `src/engine/resync.rs`, `src/engine/modifiers.rs`, `src/scan.rs`.

### 0.1 What I ran, and what I did not

Ran on HEAD (no hook, no daemon, no injected input, no registry write):
- `cargo fmt --check` -> exit 0.
- `cargo clippy --all-targets --locked -- -D warnings` -> exit 0.
- `cargo test --locked` -> lib `1066 passed; 0 failed; 12 ignored`; `tests/ipc_roundtrip.rs` `7 passed`;
  doc tests `0`; exit 0. Same numbers as the brief and as `impl.md`.

Not run, and not to be run by any agent: `cargo test --release` (the bench), the daemon, `swch`, any
hook installer, `SendInput`, any registry write, and the three ignored manual stubs.

Read: the whole lane folder (`spec.md`, `answers.md`, `cut.md` 760 lines, `rulings.md`, `critique.md`,
`critique_r2.md`, `critique_r3.md`, `notes-from-lane-1.md`, `notes-from-lane-2.md`, `impl.md`),
`phase-3/follow-ups.md`, `CLAUDE.md`, the archived item 1.1 report
`docs/ks-orch/p1-1.1-repeat/results.md`, and the tree at HEAD.

## 1. Scope in one screen

### 1.1 What roadmap item 3.2 asks for

`book/src/roadmap.md:721` is the heading "### 3.2 Sequence and Chord matching"; the item's table row
is `roadmap.md:704`. The lane does not touch `roadmap.md`, so the lines below are the ones in the tree:
What `:723`, Why `:725`, Files `:727`, Acceptance `:729`, Status after Phase 0 `:731`.
Item 3.5 "Hot-path budget" is `roadmap.md:762` (the `when:`-after-match line `:764`).
The F1 row of item 2.3 is `roadmap.md:1029`. The audit entries: KS-15 `book/src/audit.md:421`,
KS-16 `book/src/audit.md:436`.

What the item asks, in the words of `roadmap.md:723`: a sequence step counts only if the key just
pressed belongs to it; a strict subset of the next step, usually its modifier, does not abort the wait;
on completion, only keys whose key-down was suppressed are blocked; a chord does not mark keys that
were already released. Acceptance (`roadmap.md:729`): the three repro tests
`sequence_completes_on_rollover_of_unrelated_key`, `sequence_modifier_press_aborts_pending` and
`chord_with_unsided_modifier_never_matches_raw_sided_vk` are ported, inverted and pass, and
`["F13", "Ctrl+S"]` fires with Ctrl's key-up reaching the OS.

The lane spec (`spec.md`) adds three things to the item: F1 of item 2.3 (the completion mark),
known issue 19 (one key-down feeds one shape once), and the `when:`-after-match rule for `sequence`
and `chord`, carried here from item 3.5.

### 1.2 The owner's binding decisions that constrain this lane

1. Exact modifier matching, with a per-binding `allow_extra_modifiers` (CLAUDE.md, owner decision
   2026-10-25). The lane applies it to sequence steps, which makes C7 a **Breaking** change.
2. The lowest possible latency on the key-to-action path (CLAUDE.md). Every cut decision states its
   cost on that path; the bench gate (D10) is what measures it.
3. One binding wins each key press (roadmap item 1.6). The fed-once rule (D7) is its expression for
   `sequence` and `chord`.
4. No key may ever stick: a key-up is suppressed if and only if its key-down was, unless Windows has
   the key down (the witness). The lane adds suppressions (D2) and removes marks (D5). The lane's safety
   argument is the per-key record plus press symmetry, not monotonicity (cut, "Monotonicity" in Risks).
5. RON stays, `log` plus the in-house sink stays, no new dependency, no async runtime, licence
   MIT OR Apache-2.0.

### 1.3 Non-goals of this lane

- Chords keep matching whatever modifiers are held (`book/src/config/kinds.md:145`, §9.2 item 6).
- No replay of suppressed keys.
- `src/data/sequence.rs` (the `Sequence([...])` macro action of lanes 3.1/3.3) is out of the touch set.
- No change to the hook adapter, the main loop, the timers, the watchdog, the IPC or the executor.
- No change to `Tap`/`Hold`/`DoubleTap` matching.
- The non-config book pages (`architecture.md`, the roadmap/audit status lines, `gaps.md`) go to the
  phase book sync (cut, D9, "Not this lane").

## 2. The cut's requirements D1-D9 and D10, with anchors at HEAD

Anchor drift: several anchors in `cut.md` are master's line numbers, and the lane's own edits moved
them. The current line is given; the master's anchor is named where it matters.

### D1. One step predicate: the `keys` rule, applied to steps (KS-15)

What: a sequence step matches like a `keys` binding on its own key. Both tests of a step (the next
step of a pending entry, and step 0 of a fresh start) become one call to
`matching::combo_matches(&steps[n], key_down.vk, held, allow_extra_modifiers)`. The per-arm timer token
is allocated by the engine and stored with `set_token(entry, seq)`.

Anchors at HEAD:
- `src/engine/matching.rs:92-101` `combo_matches`; its helpers `keys_down` `:54-56`,
  `is_trigger_key` `:63-68`.
- `src/engine/sequences.rs:118-127` `Sequences::on_key_down` (7 parameters including `self`),
  the next-step test at `:143-148` (`combo_matches` at `:146`), the step-0 test at `:182-184`
  (`combo_matches` at `:183`).
- `src/engine/chords.rs:87-93` `Chords::on_key_down` (5 parameters including `self`).
- `src/engine/mod.rs:385-392` `struct KeyDown { vk, now, event }`; built once per key-down in
  `on_key_down` (`src/engine/mod.rs:794-806`).
- Per-arm token: `src/engine/mod.rs:908` (sequence arm) and `:941` (chord arm); the stores at `:920`
  and `:949`; `set_token` at `src/engine/sequences.rs:211-213` and `src/engine/chords.rs:164-166`.
- Parameter counts, read from the signatures: `Sequences::on_key_down` 7 (incl. `self`),
  `Chords::on_key_down` 5, `set_token` 3, `would_consult` 3, `already_fed` 3, `combo_matches` 4,
  `names_modifier` 2, `chord_contains` 2. Clippy's default threshold is 7, so the margin is zero.
- Verified: no `#[allow(clippy::too_many_arguments)]` anywhere under `src/` (grep: 0 hits), no
  `clippy.toml`, no `[lints]` table in `Cargo.toml`.

### D2. The modifier wait (KS-16)

What: a new outcome `SequenceOutcome::Waiting`. While an entry waits for step N, a key-down of a
modifier that step N names (or of any modifier when the binding sets `allow_extra_modifiers`) neither
aborts nor advances the entry and passes. The deadline does not move, no timer is asked for, nothing
is suppressed.

Anchors at HEAD:
- `src/engine/sequences.rs:64-75` the outcome enum, `Waiting` at `:70`.
- `src/engine/sequences.rs:167-176` the wait branch: `ModifierSet::ALL.contains(key_down.vk)` at `:171`,
  `names_modifier(...) || allow_extra_modifiers` at `:172`, the `fed_event` store at `:174`,
  `return SequenceOutcome::Waiting;` at `:175`.
- `src/engine/matching.rs:80-85` `names_modifier`, sided: `"LCtrl+S"` does not name `RCtrl`.
- `src/engine/sequences.rs:33-35` the import of `super::modifiers::ModifierSet` with the comment
  saying it is the engine's eleven-code set and not `data::key_spec::ModifierSet`.
- `src/engine/mod.rs:918` `SequenceOutcome::Waiting => {}`: nothing suppressed, no timer, no token.

The asymmetry (cut D2, "the wait is narrower than the match"): the wait is sided, the match is not.
For `["F13","LShift+F14"]` LShift waits, RShift aborts the entry, and F14 then passes, although
holding both Shifts would have completed the step. The book states this at `kinds.md:79` (§8.2 item 6).

### D3. `allow_extra_modifiers` loads on `sequence`, stays a load error on `chord` (Breaking)

What: the loader rejects the flag for `BindingKind::Chord` only; the message names `keys` and
`sequence`; the unit test is renamed and asserts three things (loads on `keys`, loads on `sequence`,
error on `chord`). Two rustdoc comments change with it.

Anchors at HEAD:
- `src/config/loader.rs:499` the check (`matches!(kind, BindingKind::Chord { .. })`), the message at
  `:501`, the flag carried into the binding at `:525`.
- `src/config/loader.rs:2361-2378` the renamed test `allow_extra_modifiers_is_only_for_keys_and_sequence_bindings`.
- `src/config/schema.rs:79` the field; the rustdoc above it now says `keys` or `sequence`.
- `src/data/binding.rs:115-120` the rustdoc; `src/data/binding.rs:207-214` `Binding::duplicates`,
  which compares the flag for **every** kind (see section 5).

### D4. Chords keep matching whatever modifiers are held

What: `Chords::on_key_down` keeps its membership test and gains no modifier rule, no flag and no wait;
`chord` keeps rejecting the flag.

Anchors at HEAD: `src/engine/chords.rs:94` (`chord_contains` as the first guard), `src/engine/chords.rs:87-93`
(no flag parameter), `src/config/loader.rs:499` (the flag stays an error on `chord`),
`book/src/config/kinds.md:145` (§9.2 item 6, "Ctrl+F13+F14 also fires").

### D5. F1 of item 2.3: delete the completion mark and the two outcome key lists

What: `KeyState::mark_completed` and its unit test are deleted; `last_step_keys` of
`SequenceOutcome::Completed` and `keys` of `ChordOutcome::Completed` are gone; the two marking loops
in `mod.rs` are gone; nothing replaces them.

Anchors at HEAD:
- `src/engine/keys.rs`: `mark_completed` does not exist (grep: 0 hits). What remains: `mark_blocked`
  `:235`, `mark_repeat_suppressed` `:244`, `mark_passed` `:251`, `is_blocked` `:259`,
  `take_blocked` `:270`, `alt_or_win_down_in_windows` `:291`.
- `src/engine/sequences.rs:64-75` (`Completed { action }`), `src/engine/chords.rs:61-70`
  (`Completed { action }`); the loops at `src/engine/mod.rs:900-902` and `:926-928` on master are gone.
- The observable change for a `RepeatSuppressed` record (cut D5, finding M1): its later repeats now
  follow the bindings and it keeps counting for the menu mask, where master swallowed both.

### D6. `when:` after the match, for `sequence` and `chord`

What: the chord arm becomes `if was_repeat || !matching::chord_contains(keys, key_down.vk) { continue; }`,
then the condition, then the feed. The sequence arm becomes
`if was_repeat || !self.sequences.would_consult(&key_down, steps) { continue; }`, then the condition, then
the feed. A false `when:` still changes nothing.

Anchors at HEAD:
- `src/engine/mod.rs:895-931` the sequence arm (`would_consult` gate at `:899`, the condition and the
  feed after it); `src/engine/mod.rs:932-960` the chord arm (`chord_contains` gate at `:935`).
  These are the ranges the book itself cites (`kinds.md:72` and `:138`).
- `src/engine/matching.rs:73-75` `chord_contains`; `src/engine/sequences.rs:106-116` `would_consult`
  (pure; short-circuits on `steps.is_empty()`, then `is_trigger_key(&steps[0], vk)` or a pending entry,
  then the fed-once rules).
- The false-`when:` rule stays as documented: `book/src/config/kinds.md:83` (§8.2 item 10).

### D7. One key-down feeds one shape once (known issue 19)

What: a per-key-down number and a fed-once record per table. `Ids` grows `last_event` and `next_event`;
`KeyDown` grows `event`; each pending entry grows `fed_event`; each table grows `done: Vec<PendingX>`,
cleared once per key-down by `begin_key_down`. The completed entry is **moved** into `done`, so no
allocation happens on completion.

Anchors at HEAD:
- `src/engine/mod.rs:353` `last_event`, `:364-367` `next_event`; `src/engine/mod.rs:389-391` the
  `event` field of `KeyDown`; `src/engine/mod.rs:805-806` the two `begin_key_down` calls, at the top of
  every key-down (repeats included).
- `src/engine/sequences.rs:51` `fed_event`, `:60` `done: Vec<PendingSequence>`, `:87-89`
  `begin_key_down`, `:93-99` `already_fed` (rule 1: shape in `done`; rule 2: pending entry with the
  same `fed_event`), `:157` the move into `done` on completion.
- `src/engine/chords.rs:47` `fed_event`, `:56` `done: Vec<PendingChord>`, `:82-84` `begin_key_down`,
  `:103-110` the same two rules, `:138` the move into `done`.
- The rules on start/advance/wait: `src/engine/sequences.rs:151`, `:174`, `:199`; on the chord side
  `src/engine/chords.rs:128`, `:155`.
- No reset is needed: `Engine::reset` rebuilds both tables (`src/engine/mod.rs:773-777`), and `done` is
  cleared at every key-down.

### D8. FU-O1: the oracle needs no binding identity in its claim

What: a tenth property config `shared_key_groups` (a multi-key group and a single-key binding on the
same key) and one deterministic scripted test that asserts the oracle's invariant, that the shape was
reached, and the pairing of the two identities.

Anchors at HEAD:
- `src/engine/properties.rs:139` `const CONFIGS: [Config; 10]`; `:233` the `shared_key_groups` config;
  `:111` `SYMMETRY_SEEDS = 556`; `:658` the scripted test
  `a_due_hold_and_a_waiting_tap_of_one_key_fire_in_one_step_with_their_own_tokens`; `:950-952` the
  script count assertion (2 x 10 x 556 = 11,120 scripts, assertion `>= 10_000`).
- `src/engine/properties.rs:16` the module-doc sentence naming the tenth config.
- The lane does not touch `src/engine/gestures.rs`, so lane 2's five collector append sites stand.

### D9. Bookkeeping and documentation

What: the prose that changes meaning goes in the commit that changes the meaning (C3, C5, C7, C9,
C11, C13); C16 re-pins every permalink the lane moved and the six "Facts describe commit" lines, and
carries the two `schema.rs` rustdoc examples.

Anchors at HEAD (the current line, with the cut's master anchor where it moved):
- `CHANGELOG.md`: the `when:`-after-match entry `:361-370`, the **Breaking** entry `:371-384`,
  the Fixed entries for KS-15 `:811`, KS-16 `:823`, F1 `:833`, known issue 19 `:842`.
- `README.md`: the `sequence` kind row `:401`, the exact-modifier note `:430`, the `allow_extra_modifiers`
  flag row `:657` ("A load error on `chord`"), the duplicate rule note `:748`, the summary `:982`.
- `src/config/default_config.ron`: `:42`, `:81`, `:222`, `:362`.
- `book/src/config/kinds.md`: §8.1 flag bullet `:66`; §8.2 items 2 `:75`, 5 `:78`, 6 `:79`, 10 `:83`
  (cut's master anchors :74, :77, :78, :82); §8.3 note `:91`; §8.4 KS-15 `:97`, KS-16 `:99` (cut: :100);
  §9.2 items 4 `:143`, 6 `:145`, 8 `:147` (cut: :142, :144, :146); §9.3 `:150` (cut: :149).
- `book/src/config/known-issues.md`: rows 17 `:49`, 18 `:50`, 19 `:51`, "as of" line `:6`.
- `book/src/config/triggers-conditions.md`: §12.4 heading `:218` (the cut names the lines :225-226).
- `book/src/config/matching.md`: §16.2 heading `:170` (the cut names the lines :174 and :181).
- `book/src/config/structure.md`: `:151` (the flag row) and `:185` (the per-kind table).
- `book/src/config/errors.md`: §18.6 `:186` with the duplicate warning row `:195`; §18.7 `:285`.
- `src/config/schema.rs:123` and `:134`: the two rustdoc examples (C16).

### D10. The bench gate this lane carries, and R20

What: the inherited gate ("H R19w p50 <= H R19 p50 + 0.1 us") is vacuous, because both rows' medians
land on the key-up half of the samples. The lane keeps the rows and adds a derived key-down statistic:
the gate becomes **H R19w key-down mean <= H R19 key-down mean + 0.1 us**. R20 is an evidence row.

Anchors at HEAD: `src/bench.rs:10` (the documented command), `:155` (the R20 row doc), `:223`
(`key_down: Option<Vec<Duration>>` on `Row`), `:867` (`key_down_samples`), `:872` (`r19_row`),
`:926` (`r19w_row`), `:967-972` (`r20_sequence`), `:1979-1981` (the R20 row).

## 3. The sixteen commits

| # | sha | Files | What it must achieve | The red that proves it |
|---|---|---|---|---|
| C1 | `e2ddae7` | `src/bench.rs` | Split the R19/R19w samples into key-down halves and add the R20 evidence row. No behaviour change. | none (it measures) |
| C2 | `e58e4bc` | `src/engine/sequences.rs` (tests), `src/engine/scenarios.rs` | Pin KS-15: an unrelated key completes nothing and re-arms nothing. | `engine::sequences::tests::sequence_completes_on_rollover_of_unrelated_key` (`sequences.rs:485`), `an_unrelated_key_does_not_rearm_a_pending_entry` (`:512`), `engine::scenarios::a_rollover_key_does_not_complete_a_sequence` (`scenarios.rs:1476`), `a_rollover_key_does_not_rearm_a_sequence` (`:1496`), `a_modifier_pressed_after_a_step_does_not_start_the_sequence` (`:1521`) |
| C3 | `1252626` | `src/engine/sequences.rs`, `src/engine/chords.rs`, `src/engine/mod.rs`, `src/engine/scenarios.rs`, `book/src/config/kinds.md`, `book/src/config/known-issues.md`, `CHANGELOG.md` | The step predicate becomes the trigger-key rule; the `KeyDown` context and the per-arm token arrive; the two deadline pins are added. | the five C2 tests turn green; the two deadline tests are **pins**, proved red once with a never-committed scratch edit (impl.md, "C3's scratch-edit proof") |
| C4 | `ad1b262` | `src/engine/sequences.rs` (tests), `src/engine/scenarios.rs` | Pin KS-16: a modifier the next step names waits. | `engine::sequences::tests::sequence_modifier_press_aborts_pending` (`sequences.rs:538`), `a_key_of_a_modifier_only_step_waits` (`:588`), `engine::scenarios::a_modifier_press_on_a_later_step_waits` (`scenarios.rs:1591`), `ctrl_released_and_pressed_again_between_steps_completes` (`:1618`) |
| C5 | `be347e2` | `src/engine/sequences.rs`, `src/engine/matching.rs`, `src/engine/mod.rs`, `src/engine/scenarios.rs`, `book/src/config/kinds.md`, `book/src/config/known-issues.md`, `README.md`, `CHANGELOG.md` | `SequenceOutcome::Waiting` and `matching::names_modifier`; the wait is sided and moves no deadline. | the four C4 tests turn green; `a_sided_wait_does_not_survive_the_other_side_of_the_family` (`scenarios.rs:1647`) is the pin of the sided wait |
| C6 | `f9b975a` | `src/engine/sequences.rs` (test), `src/config/loader.rs` (test), `src/engine/scenarios.rs` | Pin the exact-modifier clause and the flag on `sequence`. | `engine::sequences::tests::a_step_does_not_match_with_an_unnamed_modifier_held` (`sequences.rs:637`), `config::loader::tests::allow_extra_modifiers_is_only_for_keys_and_sequence_bindings` (`src/config/loader.rs:2361`), `engine::scenarios::an_unnamed_modifier_held_before_step_0_stops_the_sequence` (`scenarios.rs:1679`), `allow_extra_modifiers_lets_a_later_step_match` (`:1704`) |
| C7 | `4a15fe6` | `src/engine/sequences.rs`, `src/engine/mod.rs`, `src/config/loader.rs`, `src/config/schema.rs`, `src/data/binding.rs`, `src/engine/scenarios.rs`, `src/config/default_config.ron`, `README.md`, `CHANGELOG.md`, `book/src/config/kinds.md`, `book/src/config/structure.md`, `book/src/config/errors.md` | **Breaking**: the step predicate becomes `combo_matches` with the flag; the loader accepts the flag on `sequence` and keeps the error on `chord`. | the four C6 tests turn green |
| C8 | `33502cb` | `src/engine/scenarios.rs` | Pin F1: a completion swallows neither the repeat of a key with no record nor the repeat of a swallowed repeat. | `engine::scenarios::a_completed_chord_leaves_a_key_with_no_record_alone` (`scenarios.rs:3976`), `a_completed_chord_does_not_swallow_the_repeat_of_a_swallowed_repeat` (`:4006`) |
| C9 | `49c0203` | `src/engine/keys.rs`, `src/engine/sequences.rs`, `src/engine/chords.rs`, `src/engine/mod.rs`, `book/src/config/kinds.md`, `CHANGELOG.md` | Delete `mark_completed`, the two outcome key lists and the two marking loops. | the two C8 tests turn green |
| C10 | `6b079c8` | `src/engine/sequences.rs` (test), `src/engine/scenarios.rs` | Pin known issue 19: one key-down feeds one shape once, including two shapes of one table completing in one key-down. | `engine::sequences::tests::two_bindings_with_the_same_steps_complete_once` (`sequences.rs:655`), `engine::scenarios::two_sequence_bindings_with_the_same_steps_fire_the_first_once` (`scenarios.rs:4046`), `two_sequence_bindings_with_the_same_steps_fire_the_first_binding` (`:4071`), `a_chord_bound_twice_fires_once` (`:4128`), `three_chord_bindings_fire_once_when_two_shapes_complete_in_one_key_down` (`:4157`), `three_sequence_bindings_fire_once_when_two_shapes_complete_in_one_key_down` (`:4192`) |
| C11 | `548d6ef` | `src/engine/sequences.rs`, `src/engine/chords.rs`, `src/engine/mod.rs`, `book/src/config/kinds.md`, `book/src/config/known-issues.md`, `book/src/config/errors.md`, `CHANGELOG.md` | The event number, `fed_event`, `done` and `begin_key_down`; the six rules of D7. | the six C10 tests turn green |
| C12 | `fd01e9a` | `src/engine/mod.rs` (test) | Pin that a sequence and a chord ask nothing of the foreground for an unrelated key. | `engine::tests::a_sequence_and_a_chord_ask_nothing_of_the_foreground_for_an_unrelated_key` (`src/engine/mod.rs:1142`) |
| C13 | `a8d370f` | `src/engine/sequences.rs`, `src/engine/chords.rs`, `src/engine/matching.rs`, `src/engine/mod.rs`, `src/engine/scenarios.rs`, `book/src/config/kinds.md`, `book/src/config/triggers-conditions.md`, `book/src/config/matching.md`, `CHANGELOG.md` | The `when:` of a sequence or a chord is asked only after the shape can change. | the C12 test turns green; `a_false_when_neither_advances_nor_aborts_a_pending_sequence` (`scenarios.rs:4095`) is a **pin** (scratch-edit proof in impl.md) |
| C14 | `f60319a` | `src/engine/properties.rs` | The tenth config and the scripted test of D8. | none (coverage; the pairing assertion is load-bearing) |
| C15 | `00b68d9` | `src/engine/scenarios.rs` | The three manual checks as ignored stubs. | none (they never run) |
| C16 | `9a75363` | the six config pages, `src/config/schema.rs` | Re-pin the moved permalinks and the six "Facts describe commit" lines. | none (docs only) |

Notes on the table:
- Every test name in the last column was looked up in the tree at HEAD and exists at the line given.
- The red-first ledger of the developer (impl.md, "Red-first ledger") records the exact red message of
  every red above and the tree it ran on: C2 on C1, C4 on C3, C6 on C5, C8 on C7, C10 on C9, C12 on C11.
- Gate counts recorded by the developer: C2 `342 passed; 5 failed`, C3 `349 passed; 0 failed`,
  C4 `349 passed; 4 failed`, C6 `1039 passed; 4 failed`, C7 `1043 passed; 0 failed`,
  C8 `1043 passed; 2 failed`, C9 `1043 passed; 0 failed`, C10 `1043 passed; 6 failed`,
  C11 `1063 passed; 0 failed`, C12 `1049 passed; 1 failed`, C13 `1065 passed; 0 failed`,
  C14 `1066 passed; 0 failed`, C15 and C16 `1066 passed; 0 failed; 12 ignored`.

## 4. Hot-path facts a reviewer must check

### 4.1 The entry points

- `Engine::on_key` (`src/engine/mod.rs:558`): takes the mask owed, notes the event in the resync, and for
  a key-down calls `clear_released_modifiers` and then `on_key_down`; for a key-up it calls `on_key_up`.
  The lane does not change `on_key`.
- `Engine::on_key_down` (`src/engine/mod.rs:794-806`): builds the `KeyDown` context once (`:798-802`,
  the `event` field is `:801`), then calls `begin_key_down` on both tables (`:805-806`), then elects the
  winner for `keys` bindings (`:812`), then walks the bindings.
- The sequence arm (`src/engine/mod.rs:895-931`) and the chord arm (`:932-960`) are the only places the
  lane touches the key path.

### 4.2 What the sequence arm does per key-down, in order

1. `was_repeat || !self.sequences.would_consult(&key_down, steps)` -> `continue` (`:899`).
2. `binding.condition.evaluate(&foreground)` -> `continue` if false (`:903`).
3. `let seq = self.ids.next_seq();` (`:908`) - one number per consulted arm, as on master.
4. `self.sequences.on_key_down(&key_down, &self.keys, &binding.action, steps, *max_gap,
   binding.allow_extra_modifiers)` (`:909-915`).
5. On `Advanced { due, entry }`: `self.sequences.set_token(entry, seq)` (`:920`), `decision.suppress = true`,
   `self.ids.request(TimerSlot::Sequence, seq, due)`.
6. On `Completed { action }`: suppress and fire. On `Waiting` (`:918`) and `NotMatching` (`:917`): nothing.

### 4.3 What the chord arm does per key-down, in order

1. `was_repeat || !matching::chord_contains(keys, key_down.vk)` -> `continue` (`:935`).
2. `binding.condition.evaluate(&foreground)` -> `continue` if false (`:939`).
3. `let seq = self.ids.next_seq();` (`:941`); `self.chords.on_key_down(&key_down, &binding.action, keys,
   *window)` (`:942-944`).
4. On `Started { due, entry }`: `set_token` (`:949`), suppress, request the chord timer.
5. On `Pending`: suppress only. On `Completed { action }`: suppress and fire.

### 4.4 The fed-once record and the expiry token

- The `done` vectors: `src/engine/sequences.rs:60` and `src/engine/chords.rs:56`. They are cleared once
  per key-down by `begin_key_down` (`src/engine/sequences.rs:87-89`, `src/engine/chords.rs:82-84`), called
  from `src/engine/mod.rs:805-806` for every key-down, repeats included.
- A completed entry is **moved** into `done` (`src/engine/sequences.rs:157`,
  `src/engine/chords.rs:138`): the entry is removed from `pending`, its action is moved out with
  `std::mem::replace`, and the entry itself is pushed. No allocation happens here; `done` keeps its
  capacity across key-downs, so the first completion of a run is the only allocation.
- The expiry token is issued **per arm**, not per key-down: `src/engine/mod.rs:908` (sequence) and `:941`
  (chord). The shape module no longer stores it; the engine stores it with `set_token`
  (`src/engine/sequences.rs:211-213`, `src/engine/chords.rs:164-166`). A freshly pushed entry carries the
  placeholder `seq: 0` (`src/engine/sequences.rs:198`, `src/engine/chords.rs:154`) until `set_token` runs.
  `expire` deletes by number (`src/engine/sequences.rs:217-219`, `src/engine/chords.rs:169-171`), so the
  number issued for an entry removes that entry and no other.
- The number is consumed per consulted arm whether or not the arm arms anything, so the numbering is
  unchanged from master.

### 4.5 Every place `when:` is consulted now

- `keys` bindings and the auto-blocker: unchanged (`src/engine/mod.rs:846-870` for the blocker,
  `:882-894` for the winner's immediate trigger).
- `sequence`: **after** `would_consult` (`src/engine/mod.rs:899-904`).
- `chord`: **after** `chord_contains` (`src/engine/mod.rs:935-940`).
- A `sequence` consults the fed-once rules twice per key-down that feeds it: once in `would_consult`
  (`:106-116`) and once in `on_key_down` (`:93-99`). The condition itself is evaluated once.

### 4.6 What was added to the key-to-action path

Plainly, from the diff:
- **No allocation** is added on any path. The lane removes one `Vec` per completion (the outcome key
  lists) and adds none; `done` allocates once per run and keeps its capacity.
- **No lock**, no `Mutex`, no `RwLock`, no atomic, no `static mut`: the new fields (`event`,
  `fed_event`, `done`) are engine-local plain data.
- **No Win32 call** and no process query is added; the lane *removes* the live title read of a title
  condition from unrelated key-downs (`GetWindowTextW` through `src/platform/foreground.rs`).
- **No timer, no wake-up**: a `Waiting` asks for no timer and moves no deadline.
- **Extra passes**: one `is_trigger_key` scan and one pending lookup per `sequence` binding on an
  unrelated key-down, one `chord_contains` scan per `chord` binding; on a consulted `sequence` the
  fed-once rules run twice, for a `chord` once.
- The per-key-down cost that is new: one `Ids::next_event` (a `wrapping_add`), two `done.clear()` calls
  (two length stores), one `u64` compare per consulted shape.
- The parameter count of every changed function is at or below 7 including `self` (section 2, D1).

### 4.7 The suppression invariant (the one to read twice)

A key-up is suppressed if and only if its key-down was, unless Windows has the key down (the witness).
The lane touches this in three places:
- `src/engine/mod.rs:963-1000`: the repeat tail reads `is_blocked` / `is_passed` and records
  `RepeatSuppressed` or `Passed`; the comment names the completed-chord case that F1 removed.
- `src/engine/mod.rs:1005-1032` (`on_key_up`): `take_blocked` reports true for `RepeatSuppressed`, so
  that key-up is swallowed unless the witness says Windows has the key down.
- `src/engine/mod.rs:1059` (`mask_if_swallowed_under_alt_or_win`, called at `:1001` and `:1051`): the menu mask asks
  `alt_or_win_down_in_windows` (`src/engine/keys.rs:291`), which counts a held key whose record is not
  `Suppressed`. After F1 a `RepeatSuppressed` key counts here, where master did not.

## 5. The developer's recorded deviations and observations, each with a "verify" anchor

From `impl.md`, "Deviations from the cut" and "Observations outside the cut". Every item is a claim
of the developer; the anchor says where a reviewer should look.

| # | Claim (impl.md) | Verify at |
|---|---|---|
| 1 | C7 also updated `book/src/config/kinds.md` §7 (the flag bullet) and §8.2 item 2, `README.md:743-744` (the duplicate rule now counts the flag for `sequence` too), the module docs of `src/engine/sequences.rs` and `src/engine/matching.rs`, and the kinds header and the commented sequence example of `src/config/default_config.ron`. | `book/src/config/kinds.md:18` (§7 rule 3) and `:66` (§8.1 bullet) and `:75` (§8.2 item 2); `README.md:744-753` (the duplicate-rule bullet; the flag is named at `:748`); `src/engine/sequences.rs:1-25`; `src/engine/matching.rs:1-20`; `src/config/default_config.ron:42` and `:362` |
| 2 | C9 also updated the suppression paragraph of the `src/engine/chords.rs` module doc, which named the deleted completion mark. | `src/engine/chords.rs:11-16` (the "**Suppression**" paragraph) |
| 3 | C11 left the degenerate length-1 sequence completion as it was: it has no entry to move into `done`, and the loader requires at least two steps, so it is unreachable in production. | `src/engine/sequences.rs:184-190` (the `steps.len() == 1` branch returns `Completed` without touching `done`); the loader rule at `book/src/config/kinds.md:58` |
| 4 | C11 rewrote the `book/src/config/kinds.md` §8.3 warning into a note that states the new rule and kept its permalink. | `book/src/config/kinds.md:91` |
| 5 | C13 added one sentence to the candidates bullet of `book/src/config/matching.md` §16.2 (`:174`), a line the cut lists as touched without saying what to write there. | `book/src/config/matching.md:170-185` |
| 6 | C14 added one module-doc sentence to `src/engine/properties.rs` naming the tenth config. | `src/engine/properties.rs:16-18` |
| 7 | C16 set the visible `file:line` label of each of the 42 re-pinned links to its anchor. | Checked here: the six pages under `book/src/config/` hold 42 links pinned to `00b68d9`, and **0** of them has a label that disagrees with its `#L` anchor (a scan over the six files). |
| 8 | C16 corrected one anchor (`matching.md`, `src/data/binding.rs`) that a mechanical mapping had moved although the region did not move. | `book/src/config/matching.md` (the `src/data/binding.rs` link) |
| 9 | C16 left the anchored links the lane did not move at `f4c1fb6`, twelve of which point at a region that changed between `f4c1fb6` and `ad57808` and were therefore already stale on `master`. | the twelve are listed in section 6.1 |
| 10 | C16 widened the header link of `triggers-conditions.md` §12.4 to `mod.rs#L895-L960`, both arms, instead of one arm. | `book/src/config/triggers-conditions.md:218` |

### 5.1 The observation the brief asks about: the duplicate rule and the flag

impl.md's observation: "Two `sequence` bindings with identical steps and different
`allow_extra_modifiers` load without a duplicate warning and still share one pending entry keyed by
steps; the entry does not record the flag, so on each key-down the first binding in check order whose
step matches under its own flag feeds it and its action fires. The loader's duplicate rule compares the
flag for every kind (`Binding::duplicates`, `src/data/binding.rs:207-214`): with equal flags it warns,
with different flags it does not."

Verified in the tree at HEAD:
- `src/data/binding.rs:207-214` `duplicates` compares, for any kind, `kind.same_keys`, the trigger kind,
  the `when:` as written and `allow_extra_modifiers`. The flag is compared **for every kind**, not only
  for `keys` - the check is on the `Binding`, not on the kind.
- The loader's warning uses that function: `src/config/loader.rs:311-327` `duplicate_warnings` calls
  `binding.duplicates(other)` for every later binding.
- So two `sequence` bindings with the same steps and **different** flags are not duplicates (no warning),
  while the pending entry is keyed by steps alone (`src/engine/sequences.rs:143`,
  `position(|p| p.steps == steps)`), so they share one entry. The entry stores no flag.
- The README states the rule as it now is: `README.md:744-753` ("the same `allow_extra_modifiers`
  (only `keys` and `sequence` bindings can set it)").
- The cut does not cover this shared entry (impl.md, "Observations outside the cut"). A reviewer should
  decide whether it is a defect or an accepted consequence of the one-winner rule.

### 5.2 The line-ending observation

impl.md: `src/engine/chords.rs` had LF endings in the working copy while the rest of the tree is CRLF;
the committed blob is the same either way (`core.autocrlf=true`); the working copy was converted back to
CRLF and the index restaged. Verified here: `git ls-files --eol` reports `i/lf w/crlf` for every changed
file, including `src/engine/chords.rs`; no changed file has a mixed or LF-only working copy.

## 6. What is out of scope for this lane

### 6.1 The twelve already-stale permalinks on master

Not this lane's, and the lane leaves them as master has them (impl.md). They point at a region that
changed between `f4c1fb6` and `ad57808`, so they were already stale before this lane:
- `book/src/config/errors.md`: `src/config/loader.rs:466-649`, `:667-774`, `:466-526`.
- `book/src/config/known-issues.md`: `src/hook/keyboard_hook_callback.rs:425-430` (twice), `:322-334`,
  `:438-449`, `src/data/sequence.rs:200-202`, `:163-227`, `src/engine/gestures.rs:268-287`, `:291-349`.
- `book/src/config/structure.md`: `src/config/schema.rs:30-85`.

### 6.2 The non-config book pages (the phase book sync)

- `book/src/architecture.md`: the anchors the cut lists, now `:246-248`, `:381`, `:462-468`, `:473-479`,
  `:490`, `:657`, `:667` (impl.md). The prose there still says that a `Completed` outcome returns the
  last step's keys, that any other key-down removes the entry, that rollover completes a step and that
  a modifier aborts it.
- `book/src/roadmap.md`: the status lines of item 3.2 (`:731`), item 3.5 (`:772`) and the F1 row
  (`:1029`).
- `book/src/audit.md`: the status lines of KS-15 (`:424`) and KS-16 (`:439`); the page is pinned to
  `7cb3521`, so only the status lines may change.
- `book/src/gaps.md:165`: the row "No longest match for overlapping gestures", which cites a file that
  no longer exists.
- impl.md states that the spec's `roadmap.md:894-895` and `:991` do not point at 3.2/3.5 content at this
  head (`:894` is a code-signing row, `:991` a question about the main thread's priority). The F1 row
  is at `roadmap.md:1029`, which I confirmed.

### 6.3 The open follow-ups

`phase-3/follow-ups.md` holds FU-W1, FU-S1, FU-O1, FU-E1 (closed in lane 2), FU-T1, FU-B1, FU-B2 and
FU-G1. Of these:
- **FU-O1 is closed by this lane** (C14: the tenth config and the scripted test). The shared file still
  lists it as open with the owner "lane 3"; the orchestrator has to mark it closed. impl.md records
  that the pre-declared branch resolved in favour of keeping the config: with the new config all 15
  property tests pass on the parent tree, so **FU-O2 is not filed**.
- **FU-G1 is answered by this lane** (D10 replaces the vacuous p50 gate with the key-down mean gate).
  The shared file still lists it as open with the owner "lane 3".
- **FU-O3 is new and is not yet in the shared file**: the roadmap's wider rule ("a strict subset of the
  next step") and KS-16's suggested fix are not implemented; the lane waits for a modifier the step
  names, or any modifier with `allow_extra_modifiers`. The cut's own follow-ups table names FU-O3 with
  the example `["F13","F14+F15"]`; `phase-3/follow-ups.md` has no FU-O3 row, so the orchestrator
  must add it (owner: the phase book sync).
- Not touched here: FU-W1 (the counters rule in `src/logging/writer.rs:228-230`), FU-S1 (three scans),
  FU-B1 (`architecture.md:370` says "twelve counts"), FU-B2 (the tester's 100,000-binding test), and
  known issue 15 (AltGr's fake left Ctrl, `book/src/config/known-issues.md:39`).

## 7. Tester section

### 7.1 The gate

```
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
```

I ran these three on HEAD `9a75363`: fmt exit 0, clippy exit 0, tests exit 0 with lib
`1066 passed; 0 failed; 12 ignored`, ipc `7 passed`, doc tests `0`. The book is built outside the
repository: `mdbook build book -d <orch>/p3-3.2-seq-chord-matching/book` (the developer reports it
succeeds; the `cfgcheck` harness lives under the lane folder, not in the repository).

The property net must stay green: `src/engine/properties.rs:950-952` runs 2 x 10 x 556 = 11,120 scripts
and asserts `>= 10_000`.

### 7.2 The item 1.1 mutation re-run

`docs/ks-orch/p1-1.1-repeat/results.md:103` asks: "Re-run the five leak-form mutations above
(Tap/Hold/DoubleTap/Sequence/Chord) after the refactor." The mutation is
`if was_repeat {` -> `if was_repeat && !binding.repeat {` in the deferred/sequence/chord arms
(`results.md:33-45`). Each arm must turn its named test red; all five tests exist at HEAD:
- Tap and DoubleTap: `engine::scenarios::deferred_sequence_and_chord_bindings_never_fire_on_auto_repeat`
  (`src/engine/scenarios.rs:3453`), and
  `tap_held_past_its_term_with_auto_repeat_fires_nothing_on_release` (`:361`).
- Hold: `deferred_key_held_across_a_focus_change_keeps_its_repeats_suppressed` (`:3855`) - this is the
  arm item 1.1 found not covered (`results.md:82-93`).
- Sequence: `a_repeat_of_a_sequence_step_does_not_count_as_the_next_step` (`:3559`).
- Chord: `repeats_of_both_chord_keys_do_not_complete_the_chord_again` (`:3582`).

Run each mutation in a scratch worktree, never in the lane tree, and revert it afterwards.

### 7.3 The bench

The command is the one documented at `src/bench.rs:10`:

```text
KS_BENCH_OUT=<file> KS_BENCH_LABEL=<label> cargo test --release --locked --lib bench::latency_bench -- --ignored --exact --test-threads=1
```

The rules (D10 and impl.md, "The bench, for the tester"):
- P is the branch at C1 (`e2ddae7`), H is `9a75363`. Both sides run in one session, three runs each.
- A diagnostic probe on P comes first: R19w's key-down mean must exceed R19's there, otherwise the gate
  is reported `NOT MEASURED`, never as passed.
- The gate on H: R19w key-down mean <= R19 key-down mean + 0.1 us.
- Each row's value is the median of its three run means; a row's spread is max - min of those three.
  A difference inside the larger spread is a rerun or `NOT MEASURED`, never a pass.
- R19w may be `NOT MEASURED` when the foreground window has no title (`src/bench.rs:895-907`); the tester
  reports that status explicitly, and such a row is excluded from the gate.
- The R19 family still gates on p99 <= 100 us; R1 may move down; R2-R18 stay inside the CLAUDE.md rules
  (the D10/D14/D13 rules archived in `docs/ks-orch/p2-2.2-timers/cut.md`, `p2-2.3-control-window/cut.md`,
  `p2-2.5-latency-trim/cut.md`); R20 is evidence only and gates nothing.
- The bench is counted apart and is never counted as a pass.

### 7.4 The parent worktree for P

The parent tree (P) is checked out in a worktree **under the lane folder** with
`git worktree add <lane-folder>/wt-parent e2ddae7`, and removed afterwards with
`git worktree remove <path>` (plus `git worktree prune`); `git worktree list` must show only the lane
tree again. Every worktree needs **its own `CARGO_TARGET_DIR`**: lane 2 found that a target directory
shared by two worktrees of the same package is not safe (cargo reuses the other worktree's test binary
and reports `running 0 tests`; `p3-3.4-groundwork/test_r1.md:350-352`, finding F4).

### 7.5 The three manual checks (never run, never passes)

`src/engine/scenarios.rs:6616-6648`, a `#[cfg(test)] mod manual_checks` with three `#[test]` functions,
each `#[ignore = "manual: ..."]`, each body only loading its config through `config::from_ron_str`:
- `m1_scrolllock_then_ctrl_s_switches_the_layout` (`:6633`): in Notepad, ScrollLock then Ctrl+S within
  500 ms switches the layout, opens no Save dialog, and typing `a` afterwards gives `a`.
- `m2_holding_scrolllock_and_typing_x_types_x` (`:6639`): holding ScrollLock and typing `x` types `x`
  and fires nothing.
- `m3_scrolllock_then_ctrl_shift_s_opens_save_as` (`:6645`): ScrollLock then Ctrl+Shift+S
  opens Notepad's Save As dialog.
These are reported as manual checks for the owner. No agent runs them, with or without `--ignored`, and
they are never counted as passes.

## 8. Reviewer focus list, ordered by risk

1. **The suppression invariant.** A key-up is suppressed if and only if its key-down was, unless
   Windows has the key down. Read `src/engine/mod.rs:963-1000` (repeat tail), `:1005-1032` (key-up and
   the witness) and `:1059` (the menu mask) against D5's deletion: `mark_completed` is gone, so a
   held key with no record and a `RepeatSuppressed` key now behave differently from master. The two C8
   scenarios pin the new behaviour (`scenarios.rs:3976`, `:4006`).
2. **The fed-once rule.** One key-down feeds one shape once. Read `already_fed`
   (`src/engine/sequences.rs:93-99`, `src/engine/chords.rs:100-110`), the two `done` vectors and their
   clearing (`src/engine/mod.rs:805-806`), and the move into `done` (`:157`, `:138`). The two
   three-binding scenarios (`:4157`, `:4192`) are the case a single slot could not hold.
3. **The expiry token per arming.** The token is allocated per arm (`src/engine/mod.rs:908`, `:941`) and
   stored by the engine with `set_token` (`src/engine/sequences.rs:211-213`,
   `src/engine/chords.rs:164-166`); `expire` deletes by number. The two deadline pins
   (`scenarios.rs:1541`, `:1567`) hold this; check that no entry is ever armed with the number of
   another entry, and that a `Waiting` allocates no number (`:918`).
4. **The `when:` ordering change of C13.** The condition is asked after the shape can change and
   before any mutation, so a false `when:` neither advances nor resets a pending entry
   (`src/engine/mod.rs:899-904`, `:935-940`; `book/src/config/kinds.md:83`).
5. **The Breaking change of C7 and whether every document says the same thing.** The flag is legal on
   `keys` and `sequence` and an error on `chord` (`src/config/loader.rs:499-502`); the four places that
   state it were checked in the tree and agree: `README.md:430` and `:657`, `src/config/default_config.ron:42`,
   `book/src/config/kinds.md:66`, `book/src/config/structure.md:151`, `book/src/config/errors.md` (the
   message row) and the **Breaking** CHANGELOG entry `:371-384`.
6. **The C16 permalink re-pin.** 42 links are pinned to `00b68d9` (C15's sha) with labels that match
   their anchors (checked). The six "Facts describe commit" lines name `00b68d9`: `kinds.md:3`,
   `known-issues.md:6`, `triggers-conditions.md:3`, `matching.md:3`, `structure.md:8`, `errors.md:3`.
   The permalinks in the same pages that still point at `f4c1fb6` are the ones this lane did not move.
7. **The 7-parameter limit.** `Sequences::on_key_down` has exactly seven parameters including `self`
   (`src/engine/sequences.rs:118-127`), clippy's default threshold; no `#[allow(clippy::too_many_arguments)]`
   exists under `src/`, no `clippy.toml`, no `[lints]` in `Cargo.toml`. Any eighth parameter breaks gate 2.
8. **ASCII-only source and CRLF.** Every changed file's working copy is CRLF (`git ls-files --eol` reports
   `i/lf w/crlf` for all of them). One added line in `src/` carries a non-ASCII character: an em dash in
   a comment of `src/config/default_config.ron` (the kinds header). The three touched `.rs` files that
   carry non-ASCII bytes (`src/config/loader.rs`, `src/config/schema.rs`, `src/data/binding.rs`) carry
   them in lines the lane did not add. Decide whether the em dash in the `.ron` comment is acceptable.

## 9. Not covered / could not be verified

- The bench: no run, no numbers. The gate, the probe and the aggregation rules are described from
  `cut.md` D10, `impl.md` and `notes-from-lane-1.md`; the row code was read, not executed.
- The manual checks M1-M3: not run (they need the daemon on the owner's machine).
- The red-first ledger of every commit was not replayed; the developer's recorded red messages were
  read, and the named tests were looked up in the tree (all 31 exist).
- The scratch-edit proofs of C3 and C13 were not reproduced; only the recorded text was read.
- The `cfgcheck` harness and the mdBook build were not run; the developer reports both succeed.
- `book/src/architecture.md`, `book/src/roadmap.md`, `book/src/audit.md` and `book/src/gaps.md` were not
  read in full; their anchors come from `impl.md` and from the cut's re-location table.
- The `p3-3.4-groundwork/cut.md` D10 and the `p3-3.5-budget-bench/cut.md` bench rules were read only as
  far as the bench comparison rows; the phase-level rules of the other lanes were not audited.
- Nothing was checked about the hook path, the executor, the watchdog or the IPC: the lane does not
  touch them, and I did not audit them.
- `git worktree list` was not inspected in this repo (the lane tree is the only checkout I saw; the
  worktree rule in section 7.4 comes from lane 2's tester report, not from my own run).
