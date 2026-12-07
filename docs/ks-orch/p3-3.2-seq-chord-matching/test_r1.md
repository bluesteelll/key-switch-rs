RED: the lane's own exact-modifier rule at a *later* sequence step is not pinned by any test (mutation O2 makes ["Ctrl+F13","S"] complete instead of aborting and the whole 1066-test suite stays green), and two of the five item-1.1 leak forms (Hold, DoubleTap) are no longer caught by any test either. Counts on HEAD: lib 1066 passed / 0 failed / 12 ignored; ipc_roundtrip 7 passed / 0 failed / 0 ignored; swch 0 passed / 0 failed / 0 ignored; doc tests 0 passed / 0 failed / 0 ignored.

# Tester: p3-3.2-seq-chord-matching / roadmap item 3.2 (HEAD 9a75363 vs master ad57808)

Tree under test: `C:\projects\switch-rs`, branch `fix/sequence-chord-matching`, HEAD `9a753637b7448c158dad60f7078b65b5b610231b` (16 commits over `master` = `ad57808`).
The shared checkout was read only; it is still clean at `9a75363` (`git status --short` empty).
Every run happened in a worktree under `C:\projects\tmp\ks-orch\p3-3.2-seq-chord-matching\` with its own `CARGO_TARGET_DIR`.

Counts on HEAD:

| Target | passed | failed | ignored |
|---|---|---|---|
| lib (`key_switch_rs`) | 1066 | 0 | 12 |
| `tests/ipc_roundtrip.rs` | 7 | 0 | 0 |
| `src/bin/swch.rs` (unittests) | 0 | 0 | 0 |
| doc tests | 0 | 0 | 0 |
| **total** | **1073** | **0** | **12** |

The bench is counted apart from the pass count and is never a pass.

## 1. The gate on HEAD (worktree `wt-head`, `9a75363`)

| Command | Exit | Numbers |
|---|---|---|
| `cargo fmt --check` | 0 | no output |
| `cargo clippy --all-targets --locked -- -D warnings` | 0 | `Finished dev profile ... in 14.99s`, no warning |
| `cargo test --locked --no-fail-fast` | 0 | see below |
| `cargo build --release --locked` | 0 | release daemon and `swch` built, never run |

Quoted from `logs-gate-head.txt` (the full log is kept in the lane folder):

```text
FMT_EXIT=0
CLIPPY_EXIT=0
running 1066 tests
test result: ok. 1066 passed; 0 failed; 12 ignored; 0 measured; 0 filtered out; finished in 8.31s
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
running 7 tests
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.01s
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
TEST_EXIT=0
```

The two `running 0 tests` lines are the `swch` binary's unit-test target and the doc-test target, which have no tests;
the lib target and the integration target both ran their tests. No filter was used that could have matched nothing.

The numbers match the developer's record (`impl.md`, "Gate results, C14 to C16"): lib `1066 passed; 0 failed; 12 ignored`,
ipc `7 passed`, doc tests `0`.

### 1.1 The book build

Run from the HEAD worktree, output outside the repository:

```text
mdbook build book -d C:\projects\tmp\ks-orch\p3-3.2-seq-chord-matching\book-tester
MDBOOK_EXIT=0
INFO Book building has started
Warning: The mdbook-mermaid preprocessor was built against version 0.5.0 of mdbook, but we're being called from
version 0.5.4
INFO Running the html backend
INFO HTML book written to `C:\projects\tmp\ks-orch\p3-3.2-seq-chord-matching\book-tester`
```

Exit code 0. The only warning is the known mdbook-mermaid preprocessor version warning (0.5.0 against mdbook 0.5.4);
it is a toolchain version mismatch, not a book defect. The output went to `book-tester`, a separate folder, so the
developer's own `book` output in the lane folder stays untouched.

## 2. Red-first replay

Each implementation commit was replayed on its parent, in a detached worktree with its own `CARGO_TARGET_DIR`
(`target-wt/<commit>`), one `cargo test --locked --lib <exact name> -- --exact` per test. The log is `logs-replay.txt`.
Every test was red on its parent and green on HEAD (the HEAD gate above runs all 1066 lib tests, so every one of them is
green there).

| Implementation commit | Parent sha | Test | Expected failure | Observed failure |
|---|---|---|---|---|
| C3 `1252626` | `e58e4bc` | `engine::sequences::tests::sequence_completes_on_rollover_of_unrelated_key` | red by assertion | `left: Completed { action: SwitchLanguage, last_step_keys: [124] }` / `right: NotMatching` |
| C3 `1252626` | `e58e4bc` | `engine::sequences::tests::an_unrelated_key_does_not_rearm_a_pending_entry` | red by assertion | `left: Advanced { due: Instant { t: 4611889312.806083703s } }` / `right: NotMatching` |
| C3 `1252626` | `e58e4bc` | `engine::scenarios::a_rollover_key_does_not_complete_a_sequence` | red by scenario | `scenario: down A at +0 ms: expected the event to be passed, it was suppressed` |
| C3 `1252626` | `e58e4bc` | `engine::scenarios::a_rollover_key_does_not_rearm_a_sequence` | red by scenario | `scenario: down A at +0 ms: expected the event to be passed, it was suppressed` |
| C3 `1252626` | `e58e4bc` | `engine::scenarios::a_modifier_pressed_after_a_step_does_not_start_the_sequence` | red by scenario | `scenario: down LCtrl at +0 ms: expected the event to be passed, it was suppressed` |
| C5 `be347e2` | `ad1b262` | `engine::sequences::tests::sequence_modifier_press_aborts_pending` | red by assertion | `the entry waits for the modifier the next step names` |
| C5 `be347e2` | `ad1b262` | `engine::sequences::tests::a_key_of_a_modifier_only_step_waits` | red by assertion | `the entry waits for the other key of the step` |
| C5 `be347e2` | `ad1b262` | `engine::scenarios::a_modifier_press_on_a_later_step_waits` | red by scenario | `scenario: down S at +0 ms: expected the event to be suppressed, it was passed` |
| C5 `be347e2` | `ad1b262` | `engine::scenarios::ctrl_released_and_pressed_again_between_steps_completes` | red by scenario | `scenario: down S at +0 ms: expected the event to be suppressed, it was passed` |
| C7 `4a15fe6` | `f9b975a` | `engine::sequences::tests::a_step_does_not_match_with_an_unnamed_modifier_held` | red by assertion | `left: Advanced { due: Instant { t: 4611889360.874485903s }, entry: 0 }` / `right: NotMatching` |
| C7 `4a15fe6` | `f9b975a` | `config::loader::tests::allow_extra_modifiers_is_only_for_keys_and_sequence_bindings` | red by load error | ``allow_extra_modifiers must load on sequence: (steps: ["F13", "F14"]): ... `allow_extra_modifiers` applies only to `keys` bindings`` |
| C7 `4a15fe6` | `f9b975a` | `engine::scenarios::an_unnamed_modifier_held_before_step_0_stops_the_sequence` | red by scenario | `scenario: down F13 at +0 ms: expected the event to be passed, it was suppressed` |
| C7 `4a15fe6` | `f9b975a` | `engine::scenarios::allow_extra_modifiers_lets_a_later_step_match` | red by load error | ``scenario: config does not load: ... `allow_extra_modifiers` applies only to `keys` bindings`` |
| C9 `49c0203` | `33502cb` | `engine::scenarios::a_completed_chord_leaves_a_key_with_no_record_alone` | red by scenario | `scenario: repeat LShift at +0 ms: expected the event to be passed, it was suppressed` |
| C9 `49c0203` | `33502cb` | `engine::scenarios::a_completed_chord_does_not_swallow_the_repeat_of_a_swallowed_repeat` | red by scenario | `scenario: down Space at +0 ms: expected the menu mask, got none` |
| C11 `548d6ef` | `6b079c8` | `engine::sequences::tests::two_bindings_with_the_same_steps_complete_once` | red by assertion | `left: Completed { action: SwitchLanguage }` / `right: NotMatching` |
| C11 `548d6ef` | `6b079c8` | `engine::scenarios::two_sequence_bindings_with_the_same_steps_fire_the_first_once` | red by scenario | `scenario: down F13 at +0 ms: expected to fire [], fired [SwitchLanguage]` |
| C11 `548d6ef` | `6b079c8` | `engine::scenarios::two_sequence_bindings_with_the_same_steps_fire_the_first_binding` | red by scenario | `scenario: down F14 at +0 ms: expected to fire [SwitchLanguage], fired [ToggleCapsLock]` |
| C11 `548d6ef` | `6b079c8` | `engine::scenarios::a_chord_bound_twice_fires_once` | red by scenario | `scenario: down J at +0 ms: expected to fire [], fired [ToggleCapsLock]` |
| C11 `548d6ef` | `6b079c8` | `engine::scenarios::three_chord_bindings_fire_once_when_two_shapes_complete_in_one_key_down` | red by scenario | `scenario: down J at +0 ms: expected to fire [], fired [PressKey(VIRTUAL_KEY(126))]` |
| C11 `548d6ef` | `6b079c8` | `engine::scenarios::three_sequence_bindings_fire_once_when_two_shapes_complete_in_one_key_down` | red by scenario | `scenario: down F13 at +0 ms: expected to fire [], fired [SwitchLanguage]` |
| C13 `a8d370f` | `fd01e9a` | `engine::tests::a_sequence_and_a_chord_ask_nothing_of_the_foreground_for_an_unrelated_key` | red by assertion | `the foreground was asked for although no binding with a when: matches this key` |

22 tests, 22 red on their parent, every message the one the developer's ledger records. No test was compile-red:
each one compiled on its parent and failed by its assertion, so none has to be carried by a mutation.

Every replay worktree was removed with `git worktree remove` and `git worktree prune`; `git worktree list` now shows
only `C:/projects/switch-rs`.

## 3. Mutations

All mutations ran in `wt-mut` (detached at `9a75363`, own `CARGO_TARGET_DIR` = `target-wt/mut`). After each mutation the
mutated files were restored with `git checkout -- <files>`, `git diff --exit-code` returned 0 and the SHA-256 of every
touched file was compared with the same file in the untouched `wt-head`:

```text
src\engine\mod.rs            10265767C52211212AE75C4D0A55AE6086FD9B6AF4B405862B516BAFBED3A720  (equal)
src\engine\winner.rs         392C295320B304DEF28D94563A59CFD9CB7BDC59798B7E39E6D9B70DA5D76C85  (equal)
src\engine\sequences.rs      005D81CCE251D2B3059AF4B0107F36BF077514419222784C5B9848423F550FFF  (equal)
src\engine\scenarios.rs      178BA1C396642FF49FF818F784035A1F68C81AFA113DEA3637F8501B3CF21A61  (equal)
git diff --exit-code -> 0, git status --short -> empty
```

No mutation was committed; nothing was left in the tree.

### 3.1 The item-1.1 leak forms (the pack's section 7.2)

Item 1.1's leak form is the `repeat` flag reaching a deferred, sequence or chord arm. The groundwork refactor (roadmap
item 3.4) moved the deferred arms into one gesture group under the guard `if !was_repeat {` in `src/engine/mod.rs:815`,
so the old per-arm site no longer exists and the form had to be expressed at the new one: a repeat may arm the group
when the winner's binding repeats by default (`PressKey` does). Two scratch accessors (`Winner::repeats`,
`Winner::trigger`) were added to `src/engine/winner.rs` for the mutations only and removed with the restore.

| # | Mutation | Expected failing test | Observed | Restored |
|---|---|---|---|---|
| L1 | Tap arm: the guard leaks the repeat flag (`src/engine/mod.rs:815`) | `engine::scenarios::deferred_sequence_and_chord_bindings_never_fire_on_auto_repeat` | CAUGHT: that test and `engine::scenarios::tap_held_past_its_term_with_auto_repeat_fires_nothing_on_release` fail; `test result: FAILED. 1064 passed; 2 failed; 12 ignored` | yes, hash equal |
| L2 | Hold arm: the guard leaks the repeat flag | `engine::scenarios::held_hold_binding_with_repeating_action_fires_once_across_many_repeats` | **NOT CAUGHT**: `test result: ok. 1066 passed; 0 failed; 12 ignored` (see F2) | yes, hash equal |
| L3 | DoubleTap arm: the guard leaks the repeat flag | `engine::scenarios::deferred_sequence_and_chord_bindings_never_fire_on_auto_repeat` | **NOT CAUGHT**: `test result: ok. 1066 passed; 0 failed; 12 ignored` (see F2) | yes, hash equal |
| L4 | Sequence arm: `if was_repeat || ...` -> `if (was_repeat && !binding.repeat) || ...` (`src/engine/mod.rs:899`) | `engine::scenarios::a_repeat_of_a_sequence_step_does_not_count_as_the_next_step` | CAUGHT: that test fails; `test result: FAILED. 1065 passed; 1 failed; 12 ignored` | yes, hash equal |
| L5 | Chord arm: `if was_repeat || ...` -> `if (was_repeat && !binding.repeat) || ...` (`src/engine/mod.rs:935`) | `engine::scenarios::repeats_of_both_chord_keys_do_not_complete_the_chord_again` | CAUGHT: that test fails; `test result: FAILED. 1065 passed; 1 failed; 12 ignored` | yes, hash equal |

Three of the five forms are caught. The two that are not are caught by scratch probes (section 3.3): the mutations do
change behaviour, no test in the tree sees it.

### 3.2 The tester's own mutations (lane code)

| # | Mutation | Expected failing test | Observed | Restored |
|---|---|---|---|---|
| O1 | the modifier wait never happens: `&& (names_modifier(...) \|\| allow_extra_modifiers)` -> `&& (false \|\| allow_extra_modifiers)` (`src/engine/sequences.rs:172`) | `engine::sequences::tests::sequence_modifier_press_aborts_pending` | CAUGHT: that test and 5 more fail (`a_modifier_press_on_a_later_step_waits`, `ctrl_released_and_pressed_again_between_steps_completes`, `sided_shift_in_a_sequence_step_matches_only_its_side`, `win_in_the_last_sequence_step_does_not_swallow_its_key_up`, `engine::sequences::tests::a_key_of_a_modifier_only_step_waits`); `test result: FAILED. 1060 passed; 6 failed; 12 ignored` | yes, hash equal |
| O2 | a later step drops the exact-modifier rule: the next-step call passes `true` instead of the binding's `allow_extra_modifiers` (`src/engine/sequences.rs:146`) | `engine::sequences::tests::a_step_does_not_match_with_an_unnamed_modifier_held` | **NOT CAUGHT**: `test result: ok. 1066 passed; 0 failed; 12 ignored` (see F1) | yes, hash equal |
| O3 | the fed-once rule 2 is dropped: a pending entry fed by this key-down is no longer recognised (`src/engine/sequences.rs:97`) | `engine::sequences::tests::two_bindings_with_the_same_steps_complete_once` | CAUGHT: that test and 22 more fail; `test result: FAILED. 1043 passed; 23 failed; 12 ignored` | yes, hash equal |
| O4 | the `when:` of a sequence is asked before the shape can change (C13 undone): the `would_consult` gate is dropped (`src/engine/mod.rs:899`) | `engine::tests::a_sequence_and_a_chord_ask_nothing_of_the_foreground_for_an_unrelated_key` | CAUGHT: that test fails; `test result: FAILED. 1065 passed; 1 failed; 12 ignored` | yes, hash equal |

O2 is the reason for the RED verdict. The lane's D1 states that both tests of a step - the next step of a pending entry
and step 0 of a fresh start - use one predicate, `matching::combo_matches`. The step-0 half is pinned by four red-first
tests; the next-step half is pinned by nothing.

### 3.3 Scratch probes (the three uncaught mutations)

Three scratch scenarios were written into `wt-mut` only (never committed, removed afterwards with `git checkout --`,
the file hash is back to `178BA1C3...`). They are the gap-closing tests the two findings ask for.

```text
=== BASELINE: probes with no mutation
test engine::scenarios::scratch_double_tap_leak_probe ... ok
test engine::scenarios::scratch_later_step_exact_modifier_probe ... ok
test engine::scenarios::scratch_hold_leak_probe ... ok
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 1078 filtered out; finished in 0.00s
BASELINE_EXIT=0
=== PROBES WITH L2 Hold leak
test engine::scenarios::scratch_hold_leak_probe ... FAILED
scenario: expected the scenario to fire [PressKey(VIRTUAL_KEY(8))] in total, it fired [PressKey(VIRTUAL_KEY(8)), PressKey(VIRTUAL_KEY(8))]
test result: FAILED. 2 passed; 1 failed; 0 ignored; 0 measured; 1078 filtered out; finished in 0.00s
=== PROBES WITH L3 DoubleTap leak
test engine::scenarios::scratch_double_tap_leak_probe ... FAILED
scenario: down F13 at +700 ms: expected to fire [], fired [PressKey(VIRTUAL_KEY(8))]
test result: FAILED. 2 passed; 1 failed; 0 ignored; 0 measured; 1078 filtered out; finished in 0.00s
=== PROBES WITH O2 later step drops the exact-modifier rule
test engine::scenarios::scratch_later_step_exact_modifier_probe ... FAILED
scenario: down S at +0 ms: expected the event to be passed, it was suppressed
test result: FAILED. 2 passed; 1 failed; 0 ignored; 0 measured; 1078 filtered out; finished in 0.00s
FINAL_GIT_DIFF_EXIT=0
```

Each probe is green without its mutation and red with it, so the mutations are not behaviour-equivalent: the tree
simply has no test that sees them. The probe sources are in `probes.rs.txt` in the lane folder.

## 4. The bench

Command, exactly the one documented at `src/bench.rs:10`:

```text
KS_BENCH_OUT=<file> KS_BENCH_LABEL=<label> cargo test --release --locked --lib bench::latency_bench -- --ignored --exact --test-threads=1
```

P is the branch at the bench commit C1 (`e2ddae7`), H is `9a75363`. Both sides ran in one session, three runs each,
interleaved (P1, H1, P2, H2, P3, H3), each in its own worktree with its own `CARGO_TARGET_DIR`
(`target-wt/parent`, `target-wt/head`). The session was repeated once in full (runs 4-6) because of the noise rule of
D10, see the verdict below. Nothing else ran during the sessions. `KS_BENCH_LOAD=1` was not set: the lane touches no
main loop, no thread priority and no executor, so the opt-in row R8 is not required.

Every run: `running 1 test` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; <n> filtered out`, exit 0.
Raw tables: `bench-P-run1.md`, `bench-P-run2.md`, `bench-P-run3.md`, `bench-H-run1.md`, `bench-H-run2.md`,
`bench-H-run3.md`, `bench-P-run4.md`, `bench-P-run5.md`, `bench-P-run6.md`, `bench-H-run4.md`, `bench-H-run5.md`,
`bench-H-run6.md` in the lane folder; the console logs are `logs-bench.txt` and `logs-bench2.txt`.

### 4.1 The rows (median of the three run means of session 1; us)

| Row | P median | H median | P p99 max | H p99 max | Rule | Verdict |
|---|---|---|---|---|---|---|
| R1 | 0.048 | 0.047 | 0.1 | 0.1 | 2.2 D10: H p50 <= 1.25 x P p50 + 100 ns; R1 may move down | PASS (moved down) |
| R2 | 0.085 | 0.090 | 0.2 | 0.3 | H p50 <= 1.25 x P p50 + 100 ns | PASS |
| R3 | 0.064 | 0.062 | 0.1 | 0.1 | H p50 <= 1.25 x P p50 + 100 ns | PASS |
| R4 | 0.262 | 0.269 | 0.7 | 0.6 | H p50 <= 1.25 x P p50 + 0.5 us; p99 <= 1.5 x P p99 + 2 us | PASS |
| R5 | 0.220 | 0.240 | 0.5 | 0.4 | H p50 <= P p50 | PASS (p50 0.2 = 0.2) |
| R6/5 | 228.0 | 277.8 | 497.5 | 522.0 | H p50 <= 1 ms and <= P p50 + 0.5 ms | PASS |
| R6/20 | 284.2 | 368.2 | 490.4 | 798.0 | H p50 <= 1 ms and <= P p50 + 0.5 ms | PASS |
| R6/50 | 341.1 | 289.7 | 695.6 | 512.3 | H p50 <= 1 ms and <= P p50 + 0.5 ms | PASS |
| R6/200 | 327.9 | 400.0 | 582.1 | 574.4 | H p50 <= 1 ms and <= P p50 + 0.5 ms | PASS |
| R7 | 11.017 | 11.085 | 48.5 | 51.1 | H p50 <= P p50 + 20 us; p99 <= 1.5 x P p99 + 50 us | PASS |
| R8 | - | - | - | - | opt-in (`KS_BENCH_LOAD=1`); the lane touches no main loop, priority or executor | NOT MEASURED (not required) |
| R9 | 0.162 | 0.150 | 0.3 | 0.2 | 2.3 D14 rows, compared against P (that lane's C11 baseline is not in this tree) | PASS |
| R10 | 0.888 | 0.892 | 1.8 | 1.0 | 2.3 D14 | PASS |
| R11 (the witness) | 0.610 | 0.592 | 1.3 | 1.2 | CLAUDE.md: the witness row against 5.4 us | PASS (0.6 <= 5.4) |
| R12 | 0.140 | 0.142 | 0.2 | 0.2 | 2.3 D14 | PASS |
| R12m | 0.608 | 0.582 | 0.6 | 1.2 | 2.5 D13 | PASS |
| R12m2 | 1.171 | 1.013 | 3.5 | 2.0 | 2.5 D13 | PASS |
| R13 | 12.100 | 11.025 | 54.6 | 60.5 | 2.3 D14: H R13 p50 <= H R7 p50 + 20 us | PASS |
| R14 | 0.319 | 0.364 | 3.8 | 4.1 | 2.4: H R14 p50 <= H R14c p50 + 300 ns (p50 only) | PASS |
| R14c | 0.350 | 0.365 | 4.2 | 4.5 | the control row | PASS |
| R15 | 2.892 | 3.054 | 22.1 | 29.9 | evidence only | EVIDENCE |
| R16 | 1.618 | 1.603 | 5.1 | 5.6 | 2.5 L3: H R16 p50 <= H R12 p50 + 20 us | PASS |
| R17t | 0.001 | 0.001 | 0.001 | 0.002 | evidence only | EVIDENCE |
| R17a | 0.441 | 0.443 | 0.996 | 1.028 | evidence only | EVIDENCE |
| R18 | 3.633 | 3.867 | 12.4 | 12.3 | evidence only | EVIDENCE |
| R19 | 0.252 | 0.236 | 0.6 | 0.5 | the R19 family p99 <= 100 us | PASS |
| R19 (key-down samples) | 0.358 | 0.331 | 0.7 | 0.6 | the D10 gate statistic | see 4.2 |
| R19b | 0.462 | 0.432 | 0.9 | 0.7 | the R19 family p99 <= 100 us | PASS |
| R19c | 0.368 | 0.349 | 0.4 | 0.8 | the R19 family p99 <= 100 us | PASS |
| R19w | 1.330 | 0.231 | 4.1 | 0.4 | the R19 family p99 <= 100 us | PASS |
| R19w (key-down samples) | 2.518 | 0.318 | 4.2 | 0.4 | the D10 gate statistic | see 4.2 |
| R19e | 0.133 | 0.121 | 0.238 | 0.216 | evidence only | EVIDENCE |
| R20 | 0.076 | 0.073 | 0.135 | 0.131 | evidence only, gates nothing | EVIDENCE |

Every row is MEASURED except R8, which is not required for this lane. R19w was MEASURED in every run: the foreground
window had a title, so the `NOT MEASURED` branch of `src/bench.rs:895-907` never triggered.

### 4.2 The D10 verdict

```text
session 1:  P R19 key-down [0.390, 0.341, 0.358] med 0.358 spread 0.049
            P R19w key-down [2.469, 2.518, 2.543] med 2.518 spread 0.074
            H R19 key-down [0.328, 0.331, 0.341] med 0.331 spread 0.013
            H R19w key-down [0.308, 0.321, 0.318] med 0.318 spread 0.013
session 2:  P R19 key-down [0.393, 0.350, 0.366] med 0.366 spread 0.043
            P R19w key-down [2.504, 2.449, 2.486] med 2.486 spread 0.055
            H R19 key-down [0.322, 0.327, 0.452] med 0.327 spread 0.130
            H R19w key-down [0.320, 0.318, 0.323] med 0.320 spread 0.005
```

**Diagnostic probe on P: PASS.** R19w's key-down mean (2.518 us) exceeds R19's (0.358 us) by 2.160 us, far outside the
larger of the two spreads (0.074 us). The row does show the cost it is meant to show. Session 2 repeats it:
2.486 against 0.366, a difference of 2.120 us against a larger spread of 0.055 us.

**The gate on H: PASS (no breach).** H R19w key-down mean 0.318 us <= H R19 key-down mean 0.331 us + 0.1 us.
The difference is -0.013 us, that is, R19w is marginally *faster* than R19 on H, and its magnitude is inside the larger
spread (0.013 us). D10 says that a difference inside the larger spread is a rerun and not a breach, so the whole session
was run a second time (runs 4-6). Session 2 gives the same picture: H R19w 0.320 us against H R19 0.327 us, a
difference of -0.007 us, still inside the larger spread (0.130 us, which holds one outlier run of 0.452 us).

The verdict is therefore: the gate is met, with the difference in the favourable direction and below the noise floor.
The gate shows "no regression", not a measured improvement: on H the title condition of the fifty-binding config costs
nothing measurable on an unrelated key-down, which is what the lane claims (C13 asks the `when:` only after the shape
can change).

**The R19 family p99 <= 100 us: PASS.** The largest p99 of the three H runs: R19 0.5 us, R19b 0.7 us, R19c 0.8 us,
R19w 0.4 us, R19w key-down 0.4 us.

**R20: evidence only.** P 0.076 us, H 0.073 us (median of the three run means). It gates nothing.

The bench is counted apart from the pass count and is never a pass.

## 5. The 12 ignored tests (manual checks for the owner)

None of them was run, with or without `--ignored`. The only `--ignored` run in this round was the bench command, which
is `--lib` only and never links the daemon binary. The list is taken from the HEAD gate run (`logs-gate-head.txt`).

| # | Ignored test | What the owner checks by hand |
|---|---|---|
| 1 | `engine::scenarios::manual_checks::m1_scrolllock_then_ctrl_s_switches_the_layout` | In Notepad: ScrollLock, then Ctrl+S within 500 ms. The layout switches, no Save dialog opens, and typing `a` afterwards gives `a`. |
| 2 | `engine::scenarios::manual_checks::m2_holding_scrolllock_and_typing_x_types_x` | Holding ScrollLock and typing `x` types `x` and fires nothing. |
| 3 | `engine::scenarios::manual_checks::m3_scrolllock_then_ctrl_shift_s_opens_save_as` | ScrollLock, then Ctrl+Shift+S opens Notepad's Save As dialog. |
| 4 | `bench::latency_bench` | The bench, not a manual check: run with `KS_BENCH_OUT` and `KS_BENCH_LABEL` (section 4). Counted apart, never a pass. |
| 5 | `hook::keyboard_hook_callback::tests::the_menu_mask_key_is_inserted_into_the_input_stream` | Injects vk 0xE8 down and up into the live input stream; with Notepad focused, nothing is typed and no menu opens. |
| 6 | `hook::ipc_server::tests::hold_the_daemon_pipe_name_for_a_manual_start` | Holds the daemon's pipe for 60 s; with the release daemon started, it stops with `[FATAL] could not create the IPC pipe`, CapsLock is not remapped in Notepad, Enter ends the daemon's console. |
| 7 | `platform::desktop::tests::input_is_on_this_desktop_while_a_human_uses_it` | Run at the unlocked desktop (not over Remote Desktop with the session locked): the desktop receives keyboard input (`Ok(true)`). |
| 8 | `platform::focus::tests::a_save_as_dialog_reads_as_a_dialog_with_a_focused_control` | Start it, then click into the File name box of a Save As dialog within 5 s: the foreground window reads as a dialog and its thread's focus is a window other than the dialog. |
| 9 | `platform::foreground::tests::the_foreground_cache_names_the_focused_notepad` | Start it, focus a Notepad window within 5 s: the cache names `notepad.exe` in any case. |
| 10 | `system::registry::tests::live_registry_with_the_language_hotkey_not_assigned_has_no_combination` | Set Settings > Time & language > Typing > Advanced keyboard settings > Input language hot keys > Switch Input Language to (Not assigned) first, restore it afterwards: the combination is gone. Reads `HKCU\Keyboard Layout\Toggle` only. |
| 11 | `core::executor::tests::the_win32_runner_opens_a_url` | Opens `https://example.com` in the default browser through `Win32Runner` on a real executor thread: the page opens and the test passes. |
| 12 | `core::executor::tests::the_win32_runner_types_a_text` | Start it, focus an empty Notepad within 3 s: the whole phrase `key-switch-rs Text check` appears at once and the test passes. |

Items 1-3 are the lane's own manual checks M1-M3 (C15). Items 5-12 are pre-existing manual checks of the tree.

## 6. Acceptance

| Criterion | Evidence | Status |
|---|---|---|
| `sequence_completes_on_rollover_of_unrelated_key` ported, inverted, passes | `engine::sequences::tests::sequence_completes_on_rollover_of_unrelated_key` and `engine::scenarios::a_rollover_key_does_not_complete_a_sequence`; red on `e58e4bc`, green on HEAD | verified |
| `sequence_modifier_press_aborts_pending` ported, inverted, passes | `engine::sequences::tests::sequence_modifier_press_aborts_pending` (the name is kept, the assertion is inverted: the entry waits) and `engine::scenarios::a_modifier_press_on_a_later_step_waits`; red on `ad1b262` | verified |
| `chord_with_unsided_modifier_never_matches_raw_sided_vk` ported, inverted, passes | `engine::scenarios::sided_shift_in_a_chord_is_only_its_side` (`scenarios.rs:1401`) and `engine::chords::tests::unsided_shift_chord_completes_with_either_shift` (`chords.rs:352`); green on master already (roadmap status: KS-07 fixed in `82f542f`), so coverage, not a red of this lane | verified |
| `["F13", "Ctrl+S"]` fires and Ctrl's key-up reaches the OS | `engine::scenarios::a_modifier_press_on_a_later_step_waits`: Ctrl down `expect_passed`, S down `expect_suppressed` + `expect_fired([SwitchLanguage])`, Ctrl up `expect_passed`, with `check_press_symmetry` and `check_nothing_stuck` | verified |
| Lane spec: F1 of item 2.3, a completion blocks only the keys whose key-down was suppressed | `engine::scenarios::a_completed_chord_leaves_a_key_with_no_record_alone` and `..._does_not_swallow_the_repeat_of_a_swallowed_repeat`; red on `33502cb` | verified |
| Lane spec: known issue 19, one key-down feeds one shape once | the six C10 tests (`two_bindings_with_the_same_steps_complete_once`, `two_sequence_bindings_with_the_same_steps_fire_the_first_once`, `..._fire_the_first_binding`, `a_chord_bound_twice_fires_once`, `three_chord_bindings_fire_once_when_two_shapes_complete_in_one_key_down`, `three_sequence_bindings_...`); red on `6b079c8` | verified |
| Lane spec / item 3.5: the `when:` of a sequence or a chord is asked only after the shape can change | `engine::tests::a_sequence_and_a_chord_ask_nothing_of_the_foreground_for_an_unrelated_key`; red on `fd01e9a`; the pin `engine::scenarios::a_false_when_neither_advances_nor_aborts_a_pending_sequence` stays green | verified |
| Lane spec: `allow_extra_modifiers` loads on `sequence` and stays a load error on `chord` (Breaking) | `config::loader::tests::allow_extra_modifiers_is_only_for_keys_and_sequence_bindings`; red on `f9b975a` | verified |
| Lane spec: the step predicate is the `keys` rule for every step (exact modifiers, own key) | the step-0 half is pinned by four red-first tests; the next-step half is pinned by **nothing** - see F1 | **MISSING (F1)** |
| Lane spec: the deferred, sequence and chord arms ignore auto-repeats (item 1.1 carry-over) | L1, L4, L5 are caught; L2 (Hold) and L3 (DoubleTap) are caught by **nothing** - see F2 | **MISSING (F2)** |
| Bench: H R19w key-down mean <= H R19 key-down mean + 0.1 us, after the probe on P | section 4.2 | verified |
| Manual checks M1-M3 | the three ignored stubs | manual, not verified |
| The gate is green | section 1 | verified |

## 7. Findings

### F1 (RED, the lane's own code): the exact-modifier rule at a later step is not pinned

- **File**: `src/engine/sequences.rs:146`, the next-step call
  `combo_matches(&steps[next_step], key_down.vk, held, allow_extra_modifiers)`.
- **What D1 claims**: one step predicate for both tests of a step - the next step of a pending entry and step 0 of a fresh
  start - `matching::combo_matches` with the binding's `allow_extra_modifiers`. The book states the rule for every step
  (`book/src/config/kinds.md:75`, section 8.2 item 2): "the modifiers held are exactly the step's own, unless the
  binding sets `allow_extra_modifiers: true`", and item 6: a key-down "at which the held keys do not cover the next
  step" resets the entry.
- **Expected**: a mutation that makes the next step ignore the exact-modifier rule is caught by a named test.
- **Received**: the mutation O2 (the next-step call passes `true`) leaves the whole suite green:
  `test result: ok. 1066 passed; 0 failed; 12 ignored`.
- **It is not behaviour-equivalent**: the scratch probe `scratch_later_step_exact_modifier_probe` (steps
  `["Ctrl+F13", "S"]`, Ctrl held from step 0) is green on HEAD and red under O2:
  `scenario: down S at +0 ms: expected the event to be passed, it was suppressed`. With the rule, the step does not
  match, the entry is reset and S reaches the application; without it, the sequence completes and swallows S.
- **Why it is not caught**: the lane's C6/C7 red-first pins the *step-0* half (`a_step_does_not_match_with_an_unnamed_modifier_held`
  is a step-0 test). The scenario that reads as the later-step coverage, `engine::scenarios::an_unnamed_modifier_breaks_a_later_step`
  (`scenarios.rs:1734`), decides the case through the *reset* at the modifier press (an unnamed modifier resets the
  entry), so the exact-modifier rule at the step is never the deciding factor. The case that reaches the rule is a step 0
  that names a modifier a later step does not.
- **Impact**: the rule is implemented and correct today, but nothing would notice if a later change dropped it for later
  steps only: a sequence would then complete while an unnamed modifier is held. That is a user-visible behaviour of the
  Breaking change of C7.
- **Recommendation**: one `Tests:` commit adding the probe as a scenario test. The source is in `probes.rs.txt` in the
  lane folder; the test name would be `a_later_step_does_not_match_with_a_modifier_only_step_0_names`.
- **Note**: this round was told not to commit, so the gap-closing test is not in the tree.

### F2 (the tree, outside this lane's touch set): two of the five item-1.1 leak forms are no longer caught

- **What**: item 1.1's re-check condition (`docs/ks-orch/p1-1.1-repeat/results.md:103`) asks for the five leak forms
  (Tap/Hold/DoubleTap/Sequence/Chord) to be re-run after the trigger arms were restructured (roadmap item 3.4).
- **Expected**: each form turns its named test red.
- **Received**: the Tap (L1), Sequence (L4) and Chord (L5) forms are caught; the Hold (L2) and DoubleTap (L3) forms are
  not: `test result: ok. 1066 passed; 0 failed; 12 ignored` in both cases.
- **They are not behaviour-equivalent**: the scratch probes are green on HEAD and red under their mutation:
  - `scratch_hold_leak_probe` (Hold(200) with `PressKey("Backspace")`, one repeat at +500 ms, then quiet):
    `expected the scenario to fire [PressKey(VIRTUAL_KEY(8))] in total, it fired [PressKey(VIRTUAL_KEY(8)), PressKey(VIRTUAL_KEY(8))]`
    - `scratch_double_tap_leak_probe` (DoubleTap(600), a repeat inside the window restarts it):
    `down F13 at +700 ms: expected to fire [], fired [PressKey(VIRTUAL_KEY(8))]`
- **Why**: the groundwork refactor replaced the per-trigger arms by one gesture group under `if !was_repeat {`
  (`src/engine/mod.rs:815`). A leaked repeat now re-arms the gesture, but the next repeat replaces that re-arm, so the
  old pins no longer see it. The tree's Hold pin, `engine::scenarios::held_hold_binding_with_repeating_action_fires_once_across_many_repeats`
  (`scenarios.rs:3540`), sends ten repeats 33 ms apart, so every re-arm is replaced before it can fire; the pin therefore
  no longer bites. The pack's section 7.2 names `deferred_key_held_across_a_focus_change_keeps_its_repeats_suppressed`
  for the Hold arm; that test uses a non-repeating action and cannot see the flag leak either.
- **Impact**: a repeat of a held key with a slow auto-repeat rate (a repeat that is not followed by another repeat within
  the term) would fire the Hold's action twice. The production code is correct today (`if !was_repeat {` is there); the
  protection is a test that no longer fails when the guard is broken.
- **Recommendation**: a `Tests:` commit (on `master`, not on this lane) adding the two probes; item 1.1's P1 asked for
  exactly that, and the pin it produced has to be extended to the slow-repeat case.

### F3 (observation, no action needed): the item 1.1 note and the pack's line

The pack's section 7.2 names `deferred_key_held_across_a_focus_change_keeps_its_repeats_suppressed` (`scenarios.rs:3855`)
for the Hold arm and marks it as "the arm item 1.1 found not covered". The tree's test that was written for item 1.1's P1
is `held_hold_binding_with_repeating_action_fires_once_across_many_repeats` (`scenarios.rs:3540`). After the groundwork
refactor it catches the guard deletion but not the leak form (F2). The reviewer should know which of the two names to use.

### Observed, not a finding

The developer's observation about two `sequence` bindings with the same steps and different `allow_extra_modifiers`
(pack section 5.1) holds in the tree: the pending entry is keyed by steps only and stores no flag, the loader's duplicate
rule compares the flag for every kind. The cut does not cover it and it is not a test gap of this lane.

## 8. What I did not run, and why

- `cargo test --release` as a whole suite: forbidden. The release daemon carries a `requireAdministrator` manifest and
  would trigger UAC. The only release run was the bench command, `--lib` only, which never links the daemon binary.
- The 12 ignored tests: none of them was run, with or without `--ignored` and without `--include-ignored`. They are
  listed in section 5 as manual checks for the owner.
- `key-switch-rs.exe`, the daemon, `swch`, a hook installer, `SendInput`, any registry write: never. `cargo build
  --release --locked` built the manifested daemon and `swch`; neither was executed.
- `KS_BENCH_LOAD=1` (row R8): not set. The lane touches no main loop, no thread priority and no executor, so the opt-in
  row is not required by CLAUDE.md.
- The `cfgcheck` harness of `book/src/methodology.md`: not run. It is the developer's artefact under the lane folder and
  it links the shared checkout; the developer's record lists its ten RON examples and their results.
- The scratch-edit proofs of C3 and C13 (the developer's two pins): not reproduced. Both pins are green on HEAD, and the
  guards they pin are load-bearing under the mutations O1 and O4, which turn the matching tests red.
- `git push`, tags, releases, GitHub settings: not done. No commit of any kind was made: the brief forbids it.
- The shared checkout `C:\projects\switch-rs` was read only. It is still clean at `9a75363` (`git status --short` empty).

## 9. Worktrees

Created under `C:\projects\tmp\ks-orch\p3-3.2-seq-chord-matching\` and removed with `git worktree remove` plus
`git worktree prune`:

- `wt-head` (detached at `9a75363`): the gate, the release build, the bench on H, the book build.
- `wt-parent` (detached at `e2ddae7`): the bench on P.
- `wt-C3`, `wt-C5`, `wt-C7`, `wt-C9`, `wt-C11`, `wt-C13`: the red-first replay, one per implementation commit.
- `wt-mut` (detached at `9a75363`): the nine mutations and the three scratch probes.

`git worktree list` after the round:

```text
C:/projects/switch-rs 9a75363 [fix/sequence-chord-matching]
```

No target directory, no mutated file and no scratch file was left in the lane tree; the logs, the raw bench tables and
the probe source stay in the lane folder as the raw output of this report.

## 10. Tests added by the tester

None. This round was told not to commit. The three gap-closing scenarios (F1, F2) are in `probes.rs.txt` in the lane
folder, each shown green on HEAD and red under the mutation it catches.

TEST DONE
