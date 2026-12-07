GREEN: lib 1069 passed / 0 failed / 12 ignored; ipc_roundtrip 7 passed / 0 failed / 0 ignored; swch 0 passed / 0 failed / 0 ignored; doc tests 0 passed / 0 failed / 0 ignored. All nine mutations are caught, each by the test named for it.

# Tester: p3-3.2-seq-chord-matching, round 2 (delta-scoped) - HEAD 21b4d63 vs 9a75363

Tree under test: `C:\projects\switch-rs`, branch `fix/sequence-chord-matching`, HEAD
`21b4d631f9092b9cb579be203bfd71c986baf35c` (six commits over the round-1 HEAD `9a75363`). The shared checkout was read
only and is still clean at `21b4d63` (`git status --short` empty).

Scope of the round: the two gaps of my round-1 report (F1: the exact-modifier rule at a later step; F2: the Hold and
DoubleTap repeat leaks) and the reviewer's four documentation findings (R1-I1, R1-I2, R1-M1, R1-M2, R1-M4).

| sha | subject | files |
|---|---|---|
| `6fe2b90` | Docs: the flag's load check and duplicate rule (R1-I1, R1-I2) | `book/src/config/README.md`, `book/src/config/errors.md` |
| `5915470` | Docs: three sentences C7 and C9 made false (R1-M4) | `book/src/glossary.md`, `book/src/overview.md`, `book/src/roadmap.md` |
| `da3ff0f` | Bench: describe the key-down gate of R19w (R1-M1) | `src/bench.rs` (comment only) |
| `0518996` | Docs: two sequences with one step list and different flags (R1-M2) | `book/src/config/errors.md`, `book/src/config/kinds.md` |
| `425e3bf` | Tests: pin the exact-modifier rule at a later step (tester O2) | `src/engine/scenarios.rs` (+26, -0) |
| `21b4d63` | Tests: pin the Hold and DoubleTap repeat leaks (tester F2) | `src/engine/scenarios.rs` (+48, -0) |

`git diff --stat 9a75363..21b4d63` touches eight files: six book pages, `src/bench.rs` and `src/engine/scenarios.rs`.
No production code of the engine, the loader, the hook or the gestures changed; the only source files in the delta are
the bench comment and the test file.

## 1. The gate on 21b4d63 (worktree `wt-r2`, detached at 21b4d63)

| Command | Exit | Numbers |
|---|---|---|
| `cargo fmt --check` | 0 | no output |
| `cargo clippy --all-targets --locked -- -D warnings` | 0 | `Finished dev profile [unoptimized + debuginfo] target(s) in 18.73s`, no warning |
| `cargo test --locked --no-fail-fast` | 0 | lib 1069 passed / 0 failed / 12 ignored; ipc 7 passed; swch 0; doc tests 0 |

Quoted from `logs-gate-r2.txt`:

```text
FMT_EXIT=0
CLIPPY_EXIT=0
running 1081 tests
test result: ok. 1069 passed; 0 failed; 12 ignored; 0 measured; 0 filtered out; finished in 9.32s
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
running 7 tests
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.01s
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
TEST_EXIT=0
```

The lib count grew by exactly the three new scenarios (1066 -> 1069) and the ignored count is unchanged at 12. The two
`running 0 tests` lines are the `swch` binary's unit-test target and the doc-test target, which have no tests; the lib
target ran 1081 tests and the integration target 7.

These numbers match the developer's record.

## 2. The mutation sweep on 21b4d63

All nine mutations of my round 1 were re-applied, one at a time, in the worktree `wt-mut` (detached at `21b4d63`, own
`CARGO_TARGET_DIR` = `target-wt/r2-mut`). The edits are the ones in `mutate.ps1` from round 1, unchanged; the script is
`mutate2.ps1` in the lane folder. After each mutation the touched files were restored with `git checkout -- <files>`, the
SHA-256 of every touched file was compared with its value before the mutation, and `git diff --exit-code` was run:

```text
RESTORED_HASH_EQUAL=True GIT_DIFF_EXIT=0        (after each of the nine mutations)
git status --short -> empty
```

The log is `logs-mutations-r2.txt`.

| # | Mutation | Expected failing test | Catching test(s) | Failure reason | Caught |
|---|---|---|---|---|---|
| L1 | Tap arm: the group guard leaks the repeat flag (`src/engine/mod.rs:815`) | `engine::scenarios::deferred_sequence_and_chord_bindings_never_fire_on_auto_repeat` | `engine::scenarios::deferred_sequence_and_chord_bindings_never_fire_on_auto_repeat` and `engine::scenarios::tap_held_past_its_term_with_auto_repeat_fires_nothing_on_release` | `scenario: up F13 at +599 ms: expected to fire [], fired [PressKey(VIRTUAL_KEY(8))]` and `scenario: up CapsLock at +310 ms: expected to fire [], fired [PressKey(VIRTUAL_KEY(160))]` | yes |
| L2 | Hold arm: the group guard leaks the repeat flag | `engine::scenarios::held_hold_binding_with_repeating_action_fires_once_when_one_repeat_is_followed_by_quiet` | that test only | `scenario: expected the scenario to fire [PressKey(VIRTUAL_KEY(8))] in total, it fired [PressKey(VIRTUAL_KEY(8)), PressKey(VIRTUAL_KEY(8))]` | yes (new pin) |
| L3 | DoubleTap arm: the group guard leaks the repeat flag | `engine::scenarios::a_repeat_inside_the_double_tap_window_does_not_restart_it` | that test only | `scenario: down F13 at +700 ms: expected to fire [], fired [PressKey(VIRTUAL_KEY(8))]` | yes (new pin) |
| L4 | Sequence arm: `if was_repeat \|\| ...` -> `if (was_repeat && !binding.repeat) \|\| ...` (`src/engine/mod.rs:899`) | `engine::scenarios::a_repeat_of_a_sequence_step_does_not_count_as_the_next_step` | that test only | `scenario: repeat F13 at +500 ms: expected to fire [], fired [PressKey(VIRTUAL_KEY(8))]` | yes |
| L5 | Chord arm: the same leak in the chord arm (`src/engine/mod.rs:935`) | `engine::scenarios::repeats_of_both_chord_keys_do_not_complete_the_chord_again` | that test only | `scenario: repeat F14 at +15 ms: expected to fire [], fired [PressKey(VIRTUAL_KEY(8))]` | yes |
| O1 | the modifier wait never happens (KS-16 undone) (`src/engine/sequences.rs:172`) | `engine::sequences::tests::sequence_modifier_press_aborts_pending` | that test, `engine::sequences::tests::a_key_of_a_modifier_only_step_waits`, `engine::scenarios::a_modifier_press_on_a_later_step_waits`, `engine::scenarios::ctrl_released_and_pressed_again_between_steps_completes`, `engine::scenarios::sided_shift_in_a_sequence_step_matches_only_its_side`, `engine::scenarios::win_in_the_last_sequence_step_does_not_swallow_its_key_up` | `scenario: down S at +0 ms: expected the event to be suppressed, it was passed` and `scenario: down F14 at +0 ms: expected the event to be suppressed, it was passed` | yes |
| O2 | a later step drops the exact-modifier rule: the next-step call passes `true` (`src/engine/sequences.rs:146`) | `engine::scenarios::a_later_step_does_not_match_with_a_modifier_only_step_0_names` | that test only | `scenario: down S at +0 ms: expected the event to be passed, it was suppressed` | yes (new pin) |
| O3 | the fed-once rule 2 is dropped (`src/engine/sequences.rs:97`) | `engine::sequences::tests::two_bindings_with_the_same_steps_complete_once` | that test and 22 more (the same set as in round 1) | `scenario: down F14 at +0 ms: expected the event to be suppressed, it was passed`, `assertion failed: matches!(outcome, SequenceOutcome::Completed { .. })`, `left: NotMatching` | yes |
| O4 | the `when:` of a sequence is asked before the shape can change (C13 undone) (`src/engine/mod.rs:899`) | `engine::tests::a_sequence_and_a_chord_ask_nothing_of_the_foreground_for_an_unrelated_key` | that test only | `the foreground was asked for although no binding with a when: matches this key` | yes |

**Nine of nine caught, none escaped.** The three that escaped in round 1 (L2, L3 and O2) are now caught, each by exactly
the new test written for it and by nothing else in the suite - a single failure per mutation, which is the tightest
possible result: the new pins fail for their own reason and do not disturb the rest of the suite.

Every failure reason is the one the test's name describes: the leak forms fire the action a second time or where the
book says nothing may fire, the exact-modifier mutation swallows the key-down the book says must pass, the wait
mutation passes the key-down the book says must be swallowed, and the `when:` mutation asks the foreground.

## 3. The three new pins, proved one by one

Each pin was run alone (`cargo test --locked --lib <exact name> -- --exact`) on the clean tree and under the mutation
the developer names, in `wt-mut`. The log is `logs-pins-r2.txt`.

### 3.1 `engine::scenarios::a_later_step_does_not_match_with_a_modifier_only_step_0_names` (`425e3bf`)

```text
--- clean tree:
running 1 test
test engine::scenarios::a_later_step_does_not_match_with_a_modifier_only_step_0_names ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1080 filtered out; finished in 0.00s
CLEAN_EXIT=0
--- under mutation O2 (src\engine\sequences.rs, occurrences=1):
running 1 test
test engine::scenarios::a_later_step_does_not_match_with_a_modifier_only_step_0_names ... FAILED
thread 'engine::scenarios::a_later_step_does_not_match_with_a_modifier_only_step_0_names' panicked at src\engine\scenarios.rs:1778:6:
scenario: down S at +0 ms: expected the event to be passed, it was suppressed
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1080 filtered out; finished in 0.00s
MUTATED_EXIT=101
RESTORED_HASH_EQUAL=True GIT_DIFF_EXIT=0
```

The pin is red under the mutation that drops the exact-modifier rule at the next step, and the failing assertion is the
one the name states: S must **pass** to the application, and under the mutation it is swallowed.

**Could it pass for the wrong reason?** The scenario is `steps: ["Ctrl+F13", "S"]`: Ctrl down (passed), F13 down
(suppressed - this asserts the sequence *started*, so the test cannot pass because nothing was pending), F13 up
(suppressed), S down (passed, nothing fired), S up (passed), Ctrl up (passed), total fired `[]`. The three ways it could
pass for the wrong reason are closed: the F13 key-down is asserted suppressed, so the entry exists; the pending entry
cannot expire, because S comes at +0 ms and `max_gap_ms` defaults to 500; and the S key-down is asserted *passed*,
which is the opposite of what a completed sequence would do. The mutation proof shows the rule is load-bearing: the
exact same script fails as soon as the rule is dropped.

### 3.2 `engine::scenarios::held_hold_binding_with_repeating_action_fires_once_when_one_repeat_is_followed_by_quiet` (`21b4d63`)

```text
--- clean tree:
running 1 test
test engine::scenarios::held_hold_binding_with_repeating_action_fires_once_when_one_repeat_is_followed_by_quiet ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1080 filtered out; finished in 0.00s
CLEAN_EXIT=0
--- under mutation L2 (src\engine\mod.rs + src\engine\winner.rs, occurrences=1 each):
running 1 test
test engine::scenarios::held_hold_binding_with_repeating_action_fires_once_when_one_repeat_is_followed_by_quiet ... FAILED
thread '...' panicked at src\engine\scenarios.rs:3604:10:
scenario: expected the scenario to fire [PressKey(VIRTUAL_KEY(8))] in total, it fired [PressKey(VIRTUAL_KEY(8)), PressKey(VIRTUAL_KEY(8))]
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1080 filtered out; finished in 0.00s
MUTATED_EXIT=101
RESTORED_HASH_EQUAL=True GIT_DIFF_EXIT=0
```

**Could it pass for the wrong reason?** The scenario asserts the first Backspace *did* fire at +500 ms
(`expect_fired([PressKey(VK_BACK)])` before the repeat), so it cannot pass because the Hold never fired. The total is
then asserted to be exactly one Backspace, which is the book's rule ("Auto-repeat does not re-arm the gesture, so
`Hold` fires once per press", `book/src/config/triggers-conditions.md:66`). One repeat at +500 ms followed by 400 ms of
quiet is what a slow auto-repeat rate looks like: the re-armed term would be free to elapse. The pin is therefore
tight in both directions - it fails when the Hold fires twice and when it does not fire at all.

### 3.3 `engine::scenarios::a_repeat_inside_the_double_tap_window_does_not_restart_it` (`21b4d63`)

```text
--- clean tree:
running 1 test
test engine::scenarios::a_repeat_inside_the_double_tap_window_does_not_restart_it ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1080 filtered out; finished in 0.00s
CLEAN_EXIT=0
--- under mutation L3 (src\engine\mod.rs + src\engine\winner.rs, occurrences=1 each):
running 1 test
test engine::scenarios::a_repeat_inside_the_double_tap_window_does_not_restart_it ... FAILED
thread '...' panicked at src\engine\scenarios.rs:3626:6:
scenario: down F13 at +700 ms: expected to fire [], fired [PressKey(VIRTUAL_KEY(8))]
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1080 filtered out; finished in 0.00s
MUTATED_EXIT=101
RESTORED_HASH_EQUAL=True GIT_DIFF_EXIT=0
```

**Could it pass for the wrong reason?** The one risk here is a vacuous pass: if the first press had opened no window
at all, the press at +700 ms would fire nothing and the test would pass without saying anything about the window. The
mutation proof closes that risk: under L3 the window *is* open at +700 ms (the repeat restarted it) and the action
fires, so the test is sensitive to the window's end and cannot pass vacuously with respect to it. The clean-tree pass
is the documented behaviour: the first press at +0 ms stores the window's end at +600 ms, the key-up at +400 ms opens
it, and a press at +700 ms is not strictly before the window's end, so it arms afresh and fires nothing
(`book/src/config/triggers-conditions.md:80`, section 11.5, `DoubleTap(ms)`).

## 4. The test commits: the engine is unchanged and the tests encode the book

```text
$ git show --stat --format= 425e3bf
 src/engine/scenarios.rs | 26 ++++++++++++++++++++++++++
 1 file changed, 26 insertions(+)
$ git show --stat --format= 21b4d63
 src/engine/scenarios.rs | 48 ++++++++++++++++++++++++++++++++++++++++++++++++
 1 file changed, 48 insertions(+)
```

Both commits touch `src/engine/scenarios.rs` only, and both are pure insertions: no existing test was changed, weakened
or deleted, and no production line moved. The lib count grew by exactly three and the ignored count did not change, so
the three new tests run in the default suite and are not `#[ignore]`d.

Each new test encodes the documented behaviour, not a bug:

| Test | Documented rule | Where |
|---|---|---|
| `a_later_step_does_not_match_with_a_modifier_only_step_0_names` | a step counts "only when all keys of the step are held, each on its side, and the modifiers held are exactly the step's own, unless the binding sets `allow_extra_modifiers: true`"; a step with an unnamed modifier held does not match and its key-down passes; any other key-down resets the pending entry | `book/src/config/kinds.md:75` and `:79` (section 8.2 items 2 and 6) |
| `held_hold_binding_with_repeating_action_fires_once_when_one_repeat_is_followed_by_quiet` | "Auto-repeat does not re-arm the gesture, so `Hold` fires once per press." | `book/src/config/triggers-conditions.md:66` (section 11.4) |
| `a_repeat_inside_the_double_tap_window_does_not_restart_it` | "The first press stores the window's end, 'press time + ms'; nothing runs. If the key goes up before the window's end, the window opens, and if the same key is pressed again strictly before it ... the action fires on that key-down ... A later press arms afresh" | `book/src/config/triggers-conditions.md:80` (section 11.5, `DoubleTap(ms)`) |

None of the three pins asserts a behaviour the book does not describe, and none contradicts another page: the exact
modifier rule for every step, the "an auto-repeat does not re-arm the gesture" rule and the DoubleTap window are all
stated in the book at the cited lines, and the engine implements them today (the three tests are green).

## 5. The bench source

`da3ff0f` changes two lines of `src/bench.rs`, both inside the doc comment of `r19_unbound_key`:

```text
-$ git show --stat --format= da3ff0f
 src/bench.rs | 4 ++--
 1 file changed, 2 insertions(+), 2 deletions(-)
---
 /// of p3-3.2-seq-chord-matching (R19w's p50 against R19's) compares
 /// like with like.
+/// of p3-3.2-seq-chord-matching (R19w's key-down mean against R19's)
+/// compares like with like.
```

- The file keeps **2154** lines: `(git show 21b4d63:src/bench.rs | Measure-Object -Line).Lines` = 2154 and the same
  command at `9a75363` = 2154, so no permalink into `src/bench.rs` moves.
- Both changed lines start with `///`: no statement, no row, no threshold, no sample count and no constant changed.
- `git diff --stat 9a75363..21b4d63 -- src/bench.rs` is the only `src/` change besides the test file.

**Verdict: the bench source is unchanged in logic, so the round-1 D10 verdict stands and no bench run is needed.** For
the record, the round-1 verdict was: the probe on P passed (P R19w key-down mean 2.518 us against P R19 key-down mean
0.358 us, difference 2.160 us against a larger spread of 0.074 us), the gate on H was met (H R19w key-down mean 0.318 us
against H R19 key-down mean 0.331 us + 0.1 us, the difference -0.013 us being inside the larger spread, which called
for the one rerun that was done: H R19w 0.320 us against H R19 0.327 us), and the R19 family's p99 stayed far below
100 us (the largest 0.8 us).

## 6. The book build

From the `21b4d63` worktree, output outside the repository:

```text
mdbook build book -d C:\projects\tmp\ks-orch\p3-3.2-seq-chord-matching\book-tester2
MDBOOK_EXIT=0
INFO Book building has started
Warning: The mdbook-mermaid preprocessor was built against version 0.5.0 of mdbook, but we're being called from
version 0.5.4
INFO Running the html backend
INFO HTML book written to `C:\projects\tmp\ks-orch\p3-3.2-seq-chord-matching\book-tester2`
```

Exit code 0. The only warning is the known mdbook-mermaid preprocessor version mismatch (built against 0.5.0, called
from 0.5.4); it is a toolchain warning, not a book defect, and it is the same warning the round-1 build produced.

## 7. The ignored tests (manual checks for the owner)

The count is unchanged at 12. **None of them was run**, with or without `--ignored` and without `--include-ignored`.
The list is taken from the gate run on `21b4d63` (`logs-gate-r2.txt`).

| # | Ignored test | What the owner checks by hand |
|---|---|---|
| 1 | `engine::scenarios::manual_checks::m1_scrolllock_then_ctrl_s_switches_the_layout` | In Notepad: ScrollLock, then Ctrl+S within 500 ms. The layout switches, no Save dialog opens, and typing `a` afterwards gives `a`. |
| 2 | `engine::scenarios::manual_checks::m2_holding_scrolllock_and_typing_x_types_x` | Holding ScrollLock and typing `x` types `x` and fires nothing. |
| 3 | `engine::scenarios::manual_checks::m3_scrolllock_then_ctrl_shift_s_opens_save_as` | ScrollLock, then Ctrl+Shift+S opens Notepad's Save As dialog. |
| 4 | `bench::latency_bench` | The bench, not a manual check: run with `KS_BENCH_OUT` and `KS_BENCH_LABEL`. Counted apart, never a pass; not needed in this round. |
| 5 | `hook::keyboard_hook_callback::tests::the_menu_mask_key_is_inserted_into_the_input_stream` | Injects vk 0xE8 down and up into the live input stream; with Notepad focused, nothing is typed and no menu opens. |
| 6 | `hook::ipc_server::tests::hold_the_daemon_pipe_name_for_a_manual_start` | Holds the daemon's pipe for 60 s; with the release daemon started, it stops with `[FATAL] could not create the IPC pipe`, CapsLock is not remapped in Notepad, Enter ends the daemon's console. |
| 7 | `platform::desktop::tests::input_is_on_this_desktop_while_a_human_uses_it` | Run at the unlocked desktop (not over Remote Desktop with the session locked): the desktop receives keyboard input (`Ok(true)`). |
| 8 | `platform::focus::tests::a_save_as_dialog_reads_as_a_dialog_with_a_focused_control` | Start it, then click into the File name box of a Save As dialog within 5 s: the foreground window reads as a dialog and its thread's focus is a window other than the dialog. |
| 9 | `platform::foreground::tests::the_foreground_cache_names_the_focused_notepad` | Start it, focus a Notepad window within 5 s: the cache names `notepad.exe` in any case. |
| 10 | `system::registry::tests::live_registry_with_the_language_hotkey_not_assigned_has_no_combination` | Set Settings > Time & language > Typing > Advanced keyboard settings > Input language hot keys > Switch Input Language to (Not assigned) first, restore it afterwards: the combination is gone. Reads `HKCU\Keyboard Layout\Toggle` only. |
| 11 | `core::executor::tests::the_win32_runner_opens_a_url` | Opens `https://example.com` in the default browser through `Win32Runner` on a real executor thread: the page opens and the test passes. |
| 12 | `core::executor::tests::the_win32_runner_types_a_text` | Start it, focus an empty Notepad within 3 s: the whole phrase `key-switch-rs Text check` appears at once and the test passes. |

Items 1-3 are the lane's own manual checks M1-M3; items 5-12 are the tree's pre-existing manual checks.

## 8. What I did not run, and why

- The bench: not rerun. `da3ff0f` changed comment lines only, so the round-1 D10 verdict stands (section 5).
- `cargo test --release` as a suite: forbidden. The release daemon carries a `requireAdministrator` manifest and would
  trigger UAC. No release build was made in this round at all.
- The 12 ignored tests: none was run, with or without `--ignored`.
- `key-switch-rs.exe`, the daemon, `swch`, a hook installer, `SendInput`, any registry write: never.
- The red-first replay of the round-1 commits (C3, C5, C7, C9, C11, C13) on their parents: not repeated. This round is
  delta-scoped, the six new commits are tests and documentation, and no production line of the lane moved, so the
  round-1 replay (22 tests red on their parents) still holds for the code they pin.
- The `cfgcheck` harness of `book/src/methodology.md`: not run. It is the developer's artefact under the lane folder and
  it links the shared checkout; the developer's record lists its RON examples. The four documentation commits change
  prose only, no RON example.
- `git push`, tags, releases, GitHub settings: not done. No commit of any kind was made: this round was told not to
  commit, so the three pins were left exactly as the developer wrote them.
- The shared checkout `C:\projects\switch-rs` was read only. It is still clean at `21b4d63`.

## 9. The round-1 findings

| Round-1 finding | State in this round |
|---|---|
| F1: the exact-modifier rule at a later step is not pinned by any test | CLOSED: `425e3bf` adds the pin, red under O2 and green on the clean tree (sections 2 and 3.1) |
| F2: the Hold and DoubleTap repeat leaks are not caught by any test | CLOSED: `21b4d63` adds both pins, red under L2 and L3 and green on the clean tree (sections 2 and 3.2, 3.3) |
| F3: which of the two test names is the Hold arm's | MOOT: the new pin `held_hold_binding_with_repeating_action_fires_once_when_one_repeat_is_followed_by_quiet` is the one that bites; the older `held_hold_binding_with_repeating_action_fires_once_across_many_repeats` stays as the fast-repeat pin |
| The bench gate D10 (H R19w key-down mean <= H R19 key-down mean + 0.1 us) | STANDS: no bench logic changed (section 5) |

## 10. Worktrees

Created under `C:\projects\tmp\ks-orch\p3-3.2-seq-chord-matching\` and removed with `git worktree remove` plus
`git worktree prune`:

- `wt-r2` (detached at `21b4d63`): the gate and the book build.
- `wt-mut` (detached at `21b4d63`): the nine mutations and the three pin proofs.

`git worktree list` after the round:

```text
C:/projects/switch-rs 21b4d63 [fix/sequence-chord-matching]
```

The shared checkout is clean at `21b4d63` (`git status --short` empty). No mutation, no scratch test and no mutated file
was left anywhere: after each mutation the touched files were restored (`RESTORED_HASH_EQUAL=True`, `git diff --exit-code`
= 0) and the worktrees are gone.

## 11. Tests added by the tester

None. This round was told not to fix and not to commit. The three pins in the tree are the developer's (`425e3bf`,
`21b4d63`), each proved by me independently under the mutation it names.

TEST DONE
