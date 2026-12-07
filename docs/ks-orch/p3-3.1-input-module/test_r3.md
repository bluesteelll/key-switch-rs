GREEN - the gate is green on HEAD 5c67875 (fmt 0, check 0, clippy 0, lib 1102 passed / 0 failed / 12 ignored, ipc 7 passed / 0 failed / 0 ignored, release build 0), the fix round 2 changes no production statement, 9 of 10 mutations are caught (the tenth is the accepted equivalence R2-F3) and the R2-M1 substitution passes for all four keys at HEAD and fails for all four at the parent dfaf7b5.

# Tester round 3: p3-3.1-input-module - the fix round 2 (C14, C15)

HEAD `5c67875` (`5c678757a257d0984843c6b2328b3c6cfb4353b8`, branch `fix/input-module`) vs parent
`dfaf7b5` (`dfaf7b5178827b2dcc3a79928ac3614e13b53526`). Round 2 (`test_r2.md`) was RED; the fix
round 2 landed C14 `0a2819a` and C15 `5c67875`. All work was done in git worktrees under
`<lane>/wt/`, each with its own `CARGO_TARGET_DIR` under `<lane>/target-t3/`; the shared
checkout was never written to and nothing was committed.

## 1. The gate on HEAD (5c67875)

Run in `wt/head` (detached at 5c67875), `CARGO_TARGET_DIR=<lane>/target-t3/head`. Log:
`<lane>/logs/r3-gate.log`.

| Command | Exit | Evidence |
|---|---|---|
| `cargo fmt --check` | 0 (1 s) | no diff |
| `cargo check --all-targets --locked` | 0 (14 s) | `Compiling key-switch-rs v0.1.0`; `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 14.30s` |
| `cargo clippy --all-targets --locked -- -D warnings` | 0 (4 s) | `Compiling key-switch-rs v0.1.0` (the clippy driver ran on the crate); `Finished \`dev\` profile ... in 3.65s`; no warning line |
| `cargo test --locked --no-fail-fast` | 0 (33 s) | see the four targets below |
| `cargo build --release --locked` | 0 (15 s) | `Finished \`release\` profile [optimized] target(s) in 14.78s` |

`cargo test --locked --no-fail-fast`, per target:

```
Running unittests src\lib.rs          running 1114 tests
test result: ok. 1102 passed; 0 failed; 12 ignored; 0 measured; 0 filtered out; finished in 8.20s
Running unittests src\bin\swch.rs     running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
Running tests\ipc_roundtrip.rs        running 7 tests
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.01s
Doc-tests key_switch_rs                 running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

Totals: **1109 passed, 0 failed, 12 ignored** (1114 lib tests + 7 integration tests; the two
"running 0 tests" targets are `swch.rs`, which carries no unit test, and the doctest target,
which carries no doctest - not a vacuous pass). Round 2 had 1101 lib passes; the difference is
the one new test of C14.

## 2. The scope check of `git diff dfaf7b5..5c67875` (done by the tester)

58 insertions, 13 deletions in two files. `git diff --name-only dfaf7b5..5c67875` lists
`src/hook/watchdog/mod.rs` and `src/platform/input.rs` and **no** book file, **no**
`CHANGELOG.md` and **no** `src/bench.rs` - so the round-2 bench stands for this HEAD and no
book page needed a re-pin.

Every hunk of `git diff -U0 dfaf7b5..5c67875`, classified. The hunk header's own context
marker (`mod tests {` or the enclosing function) is quoted, because it is the proof of the class.

| # | File | Hunk | Content | Class |
|---|---|---|---|---|
| 1 | `src/platform/input.rs` | `@@ -168 +168,6 @@` (context: `pub(crate) fn table()`) | 6 `///` lines: the Power clause of the doc comment of `EXTENDED_KEYS` | (b) doc comment |
| 2 | `src/platform/input.rs` | `@@ -861,5 +866,6 @@ mod tests {` | the doc comment of the table test, rewritten | (b) doc comment |
| 3 | `src/platform/input.rs` | `@@ -892 +898,7 @@ mod tests {` | `if extended != expected_extended` -> `if expected_extended && extended != expected_extended`, plus 6 comment lines | (a) test code |
| 4 | `src/platform/input.rs` | `@@ -913,0 +926,21 @@ mod tests {` | the new test `the_os_prefix_sets_the_flag_for_a_key_that_is_not_on_the_list` | (a) test code |
| 5 | `src/hook/watchdog/mod.rs` | `@@ -2844,0 +2845,4 @@ mod tests {` | 4 `///` lines: the doc comment of the pin (the counting rule and the raw-line ban) | (b) doc comment |
| 6 | `src/hook/watchdog/mod.rs` | `@@ -2850 +2854 @@ mod tests {` | `for (name, signature) in [` -> `for (name, signature, expected) in [` | (a) test code |
| 7 | `src/hook/watchdog/mod.rs` | `@@ -2853,0 +2858 @@ mod tests {` | `1,` (the expected count of the injection scan) | (a) test code |
| 8 | `src/hook/watchdog/mod.rs` | `@@ -2857,0 +2863 @@ mod tests {` | `3,` (the expected count of the raw-input scan) | (a) test code |
| 9 | `src/hook/watchdog/mod.rs` | `@@ -2864,0 +2871 @@ mod tests {` | `1,` (the expected count of the buffered read) | (a) test code |
| 10 | `src/hook/watchdog/mod.rs` | `@@ -2868 +2875 @@ mod tests {` | `let reads_code = ...` -> `let calls = ...` | (a) test code |
| 11 | `src/hook/watchdog/mod.rs` | `@@ -2870,4 +2877,5 @@ mod tests {` | the presence assertion -> `assert_eq!(calls, expected, ...)` | (a) test code |
| 12 | `src/hook/watchdog/mod.rs` | `@@ -2874,0 +2883,4 @@ mod tests {` | the 4 lines of the raw-line ban (`position(` paired with `trim()`) | (a) test code |

**Class (c), a production statement: none.** Nine hunks are inside a `#[cfg(test)] mod tests`
(`src/platform/input.rs:624` and the tests module of `src/hook/watchdog/mod.rs`), three hunks
are comments only (hunks 1, 2, 5 - the doc comment of the production const `EXTENDED_KEYS`
changes no statement). The ruling "no production statement changes" holds.

## 3. The mutation sweep on HEAD (5c67875)

Method: in `wt/mut` (detached at 5c67875, `CARGO_TARGET_DIR=<lane>/target-t3/mut`) every
mutation is an exact-text edit whose anchor is asserted to be unique (the driver refuses an
ambiguous anchor), then `cargo test --locked --lib` runs over the whole library with a 600 s
timeout, then the file is restored from a pristine copy, the SHA256 of the restored file is
compared with the pristine one and `git diff --exit-code` must be clean. Driver:
`<lane>/tools/r3_mut.py` (R3-M10: `<lane>/tools/r3_mut10.py`). Logs: `<lane>/logs/r3-R3-M*.log`,
summary `<lane>/logs/r3-mutations.txt`.

| # | Mutation (file:line) | Test that must fail | Observed | Caught |
|---|---|---|---|---|
| R3-M1 | `src/platform/input.rs:251-254`, the OS-prefix disjunct removed (round-2 M9) | `the_os_prefix_sets_the_flag_for_a_key_that_is_not_on_the_list` | `test result: FAILED. 1101 passed; 1 failed; 12 ignored` - that test, `panicked at src\platform\input.rs:940:9` | yes |
| R3-M2 | `src/platform/input.rs:251-254`, the list disjunct removed, only the OS prefix left | the table test, for the navigation keys | `test result: FAILED. 1100 passed; 2 failed; 12 ignored` - the table test and `every_key_record_carries_its_scan_code_and_the_extended_flag`; the report names `VIRTUAL_KEY(45)`, `VIRTUAL_KEY(36)`, `VIRTUAL_KEY(33)` (PgUp, Home, Left): "the record's extended flag is false, expected true" | yes |
| R3-M3 | `src/platform/input.rs:190-192`, `VK_LEFT` -> `VK_F8`, the array keeps its length of 36 | the table test | `test result: FAILED. 1099 passed; 3 failed; 12 ignored` - the table test, `the_extended_key_index_agrees_with_the_documented_list` (`VIRTUAL_KEY(37) is on Microsoft's extended-key list or not`) and the main_thread test | yes |
| R3-M4 | `src/platform/input.rs:937`, the new test's own synthetic prefix `0xE01E` -> `0x001E` (the tester's own) | the new test of C14 | `test result: FAILED. 1101 passed; 1 failed; 12 ignored` - `the_os_prefix_sets_the_flag_for_a_key_that_is_not_on_the_list`, `panicked at src\platform\input.rs:941:9` | yes |
| R3-M5 | `src/hook/watchdog/mod.rs:2903-2908`, the decoy M12b: the same ranges from a local helper plus a dummy `fn_lines(&text,` call | the pin of C15 | `test result: FAILED. 1101 passed; 1 failed; 12 ignored` - `the_watchdog_scans_read_their_ranges_through_the_code_reader`: "no_key_data_leaves_the_raw_input_read takes every range from scan::fn_lines", left: 1, right: 3 | yes |
| R3-M6 | `src/hook/watchdog/mod.rs:2903-2908`, one range of `no_key_data_leaves_the_raw_input_read` back to the pre-C2 raw-line form | the pin, naming the site | `test result: FAILED. 1100 passed; 2 failed; 12 ignored` - the pin: "no_key_data_leaves_the_raw_input_read takes every range from scan::fn_lines", left: 2, right: 3 (and the scan itself, "key data outside the read") | yes |
| R3-M7 | `src/hook/watchdog/mod.rs:2929-2939`, M10a: the injection scan back to raw lines | the pin, naming the site | `test result: FAILED. 1101 passed; 1 failed; 12 ignored` - the pin: "the_watchdog_injects_no_input takes every range from scan::fn_lines", left: 0, right: 1 | yes |
| R3-M8 | `src/hook/watchdog/mod.rs:2993-2996`, M10b: the buffered read back to raw lines | the pin, naming the site | `test result: FAILED. 1101 passed; 1 failed; 12 ignored` - the pin: "the_buffered_read_answers_through_the_method_that_clears_its_buffer takes every range from scan::fn_lines", left: 0, right: 1 | yes |
| R3-M9 | `src/hook/keyboard_hook_callback.rs:334-336`, M11: the mask-retry loop replaced by one call | none (ruling R2-F3) | `test result: ok. 1102 passed; 0 failed; 12 ignored`, exit 0 | no - **the accepted equivalence**, see below |
| R3-M10 | `src/hook/watchdog/mod.rs:2903-2908`, the decoy that keeps the call count at 3 (three dummy `fn_lines(&text,` calls) and computes the ranges from raw lines | the second rule of the pin of C15 | `test result: FAILED. 1100 passed; 2 failed; 12 ignored` - the pin: "no_key_data_leaves_the_raw_input_read computes a range on raw lines" | yes |

After every one of the ten mutations the log records `RESTORED_HASH_EQUAL=True` and
`GIT_DIFF_EXIT=0`; `git status --short` in `wt/mut` and `wt/mut2` was empty before they were
removed. **9 of 10 mutations are caught; the tenth is the accepted equivalence.**

R3-M9 is the one mutation that stays green, and it is not a gap: ruling R2-F3 ruled the
mask-retry loop of `carry_out` an equivalent mutation, because the loop is unreachable on the
current call graph (`carry_out` creates the batch and pushes the mask first, every other caller
pushes into a fresh batch). The guard the loop protects is pinned by
`a_full_batch_takes_no_mask`. It is reported as the accepted equivalence and is not raised as
a finding.

R3-M10 is the tester's own addition: the round-2 decoy (R3-M5) is caught by the **count** rule,
so the count rule alone would have been enough for that decoy. R3-M10 keeps the count at 3 and
therefore bypasses the count rule; it is caught by the second rule of C15, the ban on the
raw-line idiom in the same body. The strengthened pin of C15 is therefore proved on both rules.

## 4. The R2-M1 closure: the table test against a synthetic prefixed table

The read-only table test `the_table_holds_the_scan_codes_of_the_layout_independent_keys` was
pointed at a synthetic table in which one off-list key carries the `0xE0` form its documentation
gives: `table.raw[VK_RETURN] = 0xE01C`, `table.raw[VK_SNAPSHOT] = 0xE037`,
`table.raw[VK_NUMLOCK] = 0xE045`, `table.raw[VK_PAUSE] = 0xE046`, one key at a time, in
`wt/sub` (HEAD) and `wt/parent` (dfaf7b5). The substitution is a temporary edit of the test,
reverted after every run (SHA256 compared, `git diff --exit-code` clean). Driver:
`<lane>/tools/r3_sub.py`; logs `<lane>/logs/r3-sub-*.log`.

| Key | Synthetic value | HEAD 5c67875 | parent dfaf7b5 |
|---|---|---|---|
| `VK_RETURN` (Enter) | `0xE01C` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1113 filtered out` | `test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1112 filtered out` - "VIRTUAL_KEY(13): the record's extended flag is true, expected false" (`src\platform\input.rs:912`) |
| `VK_SNAPSHOT` (Print Screen) | `0xE037` | `test result: ok. 1 passed; 0 failed; 0 ignored; 1113 filtered out` | `test result: FAILED. 0 passed; 1 failed; 0 ignored; 1112 filtered out` - "VIRTUAL_KEY(44): the record's extended flag is true, expected false" |
| `VK_NUMLOCK` | `0xE045` | `test result: ok. 1 passed; 0 failed; 0 ignored; 1113 filtered out` | `test result: FAILED. 0 passed; 1 failed; 0 ignored; 1112 filtered out` - "VIRTUAL_KEY(144): the record's extended flag is true, expected false" |
| `VK_PAUSE` | `0xE046` | `test result: ok. 1 passed; 0 failed; 0 ignored; 1113 filtered out` | `test result: FAILED. 0 passed; 1 failed; 0 ignored; 1112 filtered out` - "VIRTUAL_KEY(19): the record's extended flag is true, expected false" |

The finding of round 2 (R2-M1) is closed: at HEAD the rule line is the assertion for a key whose
documented flag is `false`, so a build that prefixes such a key keeps the flag the OS gives it,
and the outcome line no longer contradicts the OS-prefix term of the rule. At the parent the same
substitution fails for all four keys, which is the red the developer recorded for `VK_RETURN` in
`<lane>/logs/c14-red-outcome.log`; this round ran its own for all four.

## 5. The Power clause of the doc comment of `EXTENDED_KEYS` (`src/platform/input.rs:163-173`)

The comment claims: the Microsoft table carries a Power row (`0xE05E`) the list does not hold;
the prose list of the same page does not name Power either; and the key is unreachable today -
`windows` 0.62.2 has no `VK_POWER`, the config cannot name it, and `MapVirtualKeyW` gives
`0x5E` no scan code on this build. Checked one claim at a time:

| Claim | Evidence | Verdict |
|---|---|---|
| no `VK_POWER` in the `windows` crate the project uses | `Cargo.lock:292-295`: `windows 0.62.2`; a recursive search of `%USERPROFILE%\.cargo\registry\src\index.crates.io-1949cf8c6b5b557f\windows-0.62.2` for `VK_POWER`: **0 matches** (the neighbouring `VK_APPS`, `VK_SLEEP`, `VK_MENU` are present at `.../KeyboardAndMouse/mod.rs:849`, `:1082`, `:999`) | holds |
| no Power arm in `src/data/vk_name.rs` and `src/data/key_spec.rs` | a case-insensitive search for `power` over `src/data/`: **no match** in either file; `vk_name.rs` maps its keys by an explicit `match` arm list that has no `0x5E` entry | holds |
| `MapVirtualKeyW` gives `0x5E` no scan code on this build | a read-only probe through `user32.dll` (P/Invoke, nothing installed, nothing injected): `MapVirtualKeyW(0x5E, mode 0) = 0x0` (mode 0 = `MAPVK_VK_TO_VSC`), `MapVirtualKeyW(0x5E, mode 4) = 0x0` (mode 4 = `MAPVK_VSC_TO_VK`); modes 1 and 3 return `0xF5`, the layout character, not a scan code. The probe is sane: `MapVirtualKeyW(0x41, 0) = 0x1E`, `(0x25, 0) = 0x4B`, `(0x26, 0) = 0x48`, `(0x27, 0) = 0x4D`, `(0x28, 0) = 0x50`, `(0x2D, 0) = 0x52`, `(0x24, 0) = 0x47`, `(0x21, 0) = 0x49`, `(0x2E, 0) = 0x53`, `(0x22, 0) = 0x51`, `(0x23, 0) = 0x4F` | holds |

The clause is accurate on all three counts. The raw literal `VIRTUAL_KEY(0x5E)` is not added
anywhere, as ruling R2-M2 requires.

## 6. The book

`mdbook build book -d <lane>/book-tester3` from the checkout: exit 0,
`INFO HTML book written to C:\projects\tmp\ks-orch\p3-3.1-input-module\book-tester3`
(the `mdbook-mermaid` preprocessor warns that it was built against mdbook 0.5.0 and is called
from 0.5.4 - a toolchain note, not a failure). The book was not edited in this round: the diff
touches no book file.

## 7. The ignored tests - none of them ran

The gate reports 12 ignored, all listed here with their own reason. `cargo test -- --ignored`
and `--include-ignored` were never used; the bench was not run.

| Ignored test | Reason (the owner's check) |
|---|---|
| `bench::latency_bench` | `bench: KS_BENCH_OUT=<file> cargo test --release --locked --lib bench::latency_bench -- --ignored --exact --test-threads=1` - not run, the round-2 bench stands |
| `core::executor::tests::the_win32_runner_opens_a_url` | manual: opens https://example.com in the default browser through Win32Runner on a real executor thread |
| `core::executor::tests::the_win32_runner_types_a_text` | manual: focus an empty Notepad within 3 s; it types the phrase through Win32Runner on a real executor thread |
| `engine::scenarios::manual_checks::m1_scrolllock_then_ctrl_s_switches_the_layout` | manual: in Notepad, ScrollLock then Ctrl+S within 500 ms switches the layout, opens no Save dialog |
| `engine::scenarios::manual_checks::m2_holding_scrolllock_and_typing_x_types_x` | manual: holding ScrollLock and typing x types x and fires nothing |
| `engine::scenarios::manual_checks::m3_scrolllock_then_ctrl_shift_s_opens_save_as` | manual: ScrollLock then Ctrl+Shift+S opens Notepad's Save As dialog |
| `hook::ipc_server::tests::hold_the_daemon_pipe_name_for_a_manual_start` | manual: holds the daemon's pipe for 60 s while the release daemon is started |
| `platform::desktop::tests::input_is_on_this_desktop_while_a_human_uses_it` | manual: run it at the unlocked desktop, not over Remote Desktop with the session locked |
| `platform::focus::tests::a_save_as_dialog_reads_as_a_dialog_with_a_focused_control` | manual: click into the File name box of a Save As dialog within 5 s |
| `platform::foreground::tests::the_foreground_cache_names_the_focused_notepad` | manual: focus a Notepad window within 5 s |
| `platform::input::tests::the_menu_mask_key_is_inserted_into_the_input_stream` | manual: injects vk 0xE8 down and up into the live input stream through `force_real_send` |
| `system::registry::tests::live_registry_with_the_language_hotkey_not_assigned_has_no_combination` | manual: set the input language hot key to (Not assigned) first, and restore it afterwards |

Eleven manual checks are the owner's, and the bench is counted apart; neither is a pass.

## 8. The worktrees and the cleanup

Five worktrees were created under `<lane>/wt/`, each with its own `CARGO_TARGET_DIR`:

| Worktree | Commit | Target dir | Purpose |
|---|---|---|---|
| `wt/head` | 5c67875 | `<lane>/target-t3/head` | the gate and the book |
| `wt/mut` | 5c67875 | `<lane>/target-t3/mut` | the mutations R3-M1..R3-M9 |
| `wt/sub` | 5c67875 | `<lane>/target-t3/sub` | the R2-M1 substitution at HEAD |
| `wt/parent` | dfaf7b5 | `<lane>/target-t3/parent` | the R2-M1 substitution at the parent |
| `wt/mut2` | 5c67875 | `<lane>/target-t3/mut2` | the mutation R3-M10 |

Every worktree was clean (`git status --short` empty) before its removal, and each was removed
with `git worktree remove` **without** `--force`, followed by `git worktree prune`:

```
removed wt/head exit=0 ; removed wt/mut exit=0 ; removed wt/sub exit=0 ; removed wt/parent exit=0 ; removed wt/mut2 exit=0
git worktree list
C:/projects/switch-rs 5c67875 [fix/input-module]
```

The scratch target directories (`<lane>/target-t3/` and the empty `<lane>/wt/`) were removed;
`target-t3 exists: False`, `wt exists: False`. The shared checkout is untouched:
`git status --short` is empty and `git rev-parse HEAD` is
`5c678757a257d0984843c6b2328b3c6cfb4353b8` on `fix/input-module`. Nothing was committed by the
tester.

## 9. What was not run, and why

- The daemon, `swch.exe`, any hook or raw-input registration, any `SendInput` or other input
  injection, any registry write, any system setting change: prohibited. The only Win32 call
  outside the test suite is the read-only `MapVirtualKeyW` probe of section 5, through
  `user32.dll`, which installs nothing and injects nothing.
- The latency bench: not run. No production statement changed in C14 or C15 (section 2), so the
  bench of round 2 on `dfaf7b5` stands for this HEAD, as the ruling of round 2 says.
- The R9 and R16 bench clauses: they name control trees of other lanes (finding F4 of round 2,
  recorded as FU-I8) and cannot be evaluated in this lane. Not re-run.
- The eleven manual checks of section 7: the owner's, reported as not run, never as passes.
- A `Tests:` commit: the brief forbids commits in this lane, and the shared checkout was never
  written to.

## 10. Findings

**None.** The two red findings of round 2 that this round was to close are closed and proved by
mutation, not by reading:

- R2-F1 (the OS-prefix disjunct was unpinned): R3-M1 is caught by the new test of C14, which
  fails under the mutation (`1101 passed; 1 failed`) and passes on HEAD.
- R2-F2 / R2-M3 (the pin of C12 was a text check that the decoy M12b bypassed): R3-M5 (the
  decoy), R3-M6 (one range back to raw lines), R3-M7 and R3-M8 (the two other raw-line sites)
  are all caught by the strengthened pin of C15, each with the site named; R3-M10 shows that the
  second rule of C15 catches a decoy that keeps the call count at 3.

The only mutation that stays green is R3-M9, the mask-retry loop of `carry_out`, which ruling
R2-F3 ruled an equivalent mutation on the current call graph.

## 11. Verdict

**GREEN.** The gate is green on 5c67875, the fix round 2 changes no production statement (nine
test hunks, three comment hunks, no book file, no CHANGELOG, no bench file), 9 of 10 mutations
are caught, the tenth is the accepted equivalence of ruling R2-F3, the R2-M1 substitution passes
for all four keys at HEAD and fails for all four at the parent, the Power clause of
`EXTENDED_KEYS` is accurate in all three of its claims, and the book builds.

TEST DONE
