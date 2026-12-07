RED: lib 1097 passed / 0 failed / 12 ignored, ipc 7 passed / 0 failed / 0 ignored, swch and doc-tests 0 / 0 / 0; the gate is green, 5 of 5 red-firsts replay red and green on HEAD, the D16 bench bound is met and the book builds, but 14 of the 15 named mutations are caught: M10 (the watchdog's three scans reading raw lines again) leaves the whole suite green.

# Tester: p3-3.1-input-module / roadmap item 3.1 "Single input module" (builder half, KS-36)

RED: 14 of the 15 named mutations are caught, but M10 (the watchdog's three scans reading raw
lines again, FU-S1) leaves the whole suite green - the lane's rule that those scans read code
and not lines is not pinned by any test; everything else is green (gate 0, 1097 passed / 0 failed /
12 ignored, 5 of 5 red-firsts replayed red, the D16 bench bound met).

| Item | Value |
|---|---|
| Repository | C:/projects/switch-rs |
| Branch | fix/input-module |
| HEAD examined | d38260a2a49b72fcf27d3eb6ce86c296742761ea (C9) |
| Base | master = origin/master = fc97949ba1037edf55eb24a41129fa2d460c8156 |
| Working tree of the shared checkout | clean, untouched by the tester |
| P (the bench control) | 113088246fd9c40f391b70f45de7d0b9be66c4b5 (master + C1) |
| Lane commits | C1 1130882, C2 eae9dff, C3 6e61758, C4 35b0920, C5 b76df14, C6 cf749c9, C7 d3925bc, C8 8178926, C9 d38260a |
| Tester worktrees | ten, all under C:/projects/tmp/ks-orch/p3-3.1-input-module/wt/, all removed at the end |
| Tester commits | none (this brief forbids commits) |

## 0. What the tester did and did not touch

The shared checkout at C:/projects/switch-rs was read only: `git status --short` is empty and
`git rev-parse HEAD` still answers d38260a. Every build, test, replay and mutation ran in a git
worktree under C:/projects/tmp/ks-orch/p3-3.1-input-module/, each with its own
`CARGO_TARGET_DIR` under the same lane folder. The worktrees are listed and removed in section 9.

No daemon, no `swch`, no hook installer, no `SendInput`, no input injection, no registry write
and no system setting change happened at any point. The only Win32 calls outside the test suite
were the read-only ones inside the bench rows themselves (`MapVirtualKeyW`, `SendMessageTimeoutW`
to a message-only window of the test process).

## 1. The gate on HEAD (d38260a)

Run in `wt/head` with `CARGO_TARGET_DIR=<lane>/target-wt/head`.

| Command | Exit | Result |
|---|---|---|
| `cargo fmt --check` | 0 | no output |
| `cargo check --all-targets --locked` | 0 | `Finished 'dev' profile [unoptimized + debuginfo] target(s) in 16.16s` |
| `cargo clippy --all-targets --locked -- -D warnings` | 0 | `Finished 'dev' profile [unoptimized + debuginfo] target(s) in 3.89s` (the crate itself was recompiled in that run: `Compiling key-switch-rs v0.1.0`, so the fingerprints were not stale) |
| `cargo test --locked --no-fail-fast` | 0 | see the per-binary numbers below |
| `cargo build --release --locked` | 0 | `Finished 'release' profile [optimized] target(s) in 18.07s` (the manifested daemon was built, never run) |
| `mdbook build book -d <lane>/book-tester` | 0 | see section 6 |

### 1.1 Per test binary (`cargo test --locked --no-fail-fast`)

| Binary | running N tests | test result line |
|---|---|---|
| lib (`src/lib.rs`) | `running 1109 tests` | `test result: ok. 1097 passed; 0 failed; 12 ignored; 0 measured; 0 filtered out; finished in 8.55s` |
| bin `src/bin/swch.rs` | `running 0 tests` | `test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s` |
| integration `tests/ipc_roundtrip.rs` | `running 7 tests` | `test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.00s` |
| doc tests | `running 0 tests` | `test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s` |

**Totals: 1104 passed, 0 failed, 12 ignored** (1097 in the library binary + 7 in the ipc binary).
The two `running 0 tests` lines are the swch binary and the doc-test target; neither is a test
suite, and neither is counted as a pass of anything.

The developer's recorded gate (`impl.md` section 13) says 1097 / 0 / 12 plus 7 ipc tests. The
tester's numbers are identical. Full log: `<lane>/logs/head-test.log`.

### 1.2 The twelve ignored tests (never run)

`cargo test` printed all twelve as `ignored`; none of them was executed by the tester (the only
`--ignored` run in this lane is the bench of section 5, with the exact command of `src/bench.rs:10`).
Their names and their manual reasons are in section 7.

## 2. The red-first replay

Every red-first named by the pack (`pack_r1.md` section 8.2) was replayed on the parent commit in
its own worktree with its own `CARGO_TARGET_DIR`. For C2, C5, C6 and C7 the test function of the
child commit was transplanted into the parent's file (the production code of the parent was left
untouched), because the test and the fix share the commit. For C3 and C4 the test already exists
on the tree under test, so nothing was transplanted.

| Commit | Parent | Test replayed | Expected red | Observed |
|---|---|---|---|---|
| C2 eae9dff | C1 1130882 | `scan::tests::fn_lines_and_production_lines_read_code_not_lines` | a compile error: `E0425` for `fn_lines` and `E0425` for `tests_start` | **compile-red, as predicted**: 3 diagnostics, `error[E0425]: cannot find function `fn_lines` in this scope` (twice) and `cannot find function `tests_start` in this scope` (once); `cargo test` exit 101 |
| C3 6e61758 (the declared red commit) | C2 eae9dff | `platform::input::tests::the_input_module_is_the_only_injection_site` | the five-line report of today's counts | **red, exactly the five lines** quoted in `impl.md` section 3; `test result: FAILED. 1071 passed; 1 failed; 12 ignored; 0 measured; 0 filtered out; finished in 7.42s` - the only failing test in the whole suite |
| C4 35b0920 | C3 6e61758 | the same scan | the five-line report (C4 is the commit that makes C3's scan green) | **red on the parent tree (C3)**, the same five lines and the same single failure; green from C4 on |
| C5 b76df14 | C4 35b0920 | `hook::keyboard_hook_callback::tests::carry_out_sends_the_mask_and_the_first_key_in_one_batch` | one batch of two strokes against the expected four (the cut predicted two batches of two) | **red, the developer's declared deviation**: `left: [[Key { vk: VIRTUAL_KEY(232), up: false }, Key { vk: VIRTUAL_KEY(232), up: true }]]` against `right: [[... 232 down, 232 up, 37 down, 37 up]]` |
| C6 cf749c9 | C5 b76df14 | `hook::main_thread::tests::every_key_record_carries_its_scan_code_and_the_extended_flag` | `the Left key-down's wScan is 0, expected 0x4B` | **red, the predicted text**: `assertion `left == right` failed: the Left key-down's wScan is 0, expected 0x4B`, `left: 0`, `right: 75` |
| C7 d3925bc | C6 cf749c9 | `data::sequence::tests::type_text_presses_enter_for_a_newline` | `stroke 2 is Unicode { unit: 10 }, expected Key { vk: VIRTUAL_KEY(13) }` | **red, the predicted text**: `assertion `left == right` failed: stroke 2 is Unicode { unit: 10, up: false }, expected Key { vk: VIRTUAL_KEY(13), up: false }` |

### 2.1 The same five tests on HEAD

Each of the five ran alone on `wt/head` and each printed `running 1 test` and `test result: ok.
1 passed; 0 failed; 0 ignored; 0 measured; 1108 filtered out`:

| Test | On HEAD |
|---|---|
| `scan::tests::fn_lines_and_production_lines_read_code_not_lines` | ok |
| `platform::input::tests::the_input_module_is_the_only_injection_site` | ok |
| `hook::keyboard_hook_callback::tests::carry_out_sends_the_mask_and_the_first_key_in_one_batch` | ok |
| `hook::main_thread::tests::every_key_record_carries_its_scan_code_and_the_extended_flag` | ok |
| `data::sequence::tests::type_text_presses_enter_for_a_newline` | ok |

No `running 0 tests` occurred in any targeted run. Logs: `<lane>/logs/replay-c4.log`,
`replay-c5.log`, `replay-c6.log`, `c3-red-replay.log`.

## 3. The mutation sweep

Method (the one lane 3 used, `p3-3.2-seq-chord-matching/mutate.ps1`): one worktree at HEAD, each
mutation a set of exact-text edits with a unique anchor (the driver aborts when the anchor is not
unique), `cargo test --locked --lib` over the whole library, then `git checkout --` of the touched
files and a SHA256 comparison against the pristine copy of the same file in a second worktree at
the same commit. No mutation was ever committed.

Fifteen named mutations: M1-M10 from `pack_r1.md` section 8.3 and the five item-1.1 leak forms
L1-L5 from the lane-3 script. One supplementary mutation (M7x) was added because the pack's
prediction for M7-M10 could only hold through the shared helper.

| # | Mutation | Test that had to fail | Observed | Caught |
|---|---|---|---|---|
| M1 | the sentinel missing on one record kind (the Unicode arm of `input_of`) | `every_record_of_every_batch_kind_carries_the_sentinel`, `a_unicode_stroke_is_the_unit_itself_with_no_extended_flag` | 3 failed: those two plus `text_strokes_keeps_a_private_use_unit_and_its_record_has_no_extended_flag`; `1094 passed; 3 failed; 12 ignored` | yes |
| M2 | the extended flag derived on a Unicode stroke | `a_unicode_stroke_is_the_unit_itself_with_no_extended_flag` | 2 failed: it and `text_strokes_keeps_a_private_use_unit_and_its_record_has_no_extended_flag` | yes |
| M3 | a press split across two batches when the batch is full (the mask takes one slot, `push_press` takes the key-down when one slot is left) | `a_full_batch_takes_no_press`, the overflow case of the callback tests | 4 failed: `carry_out_sends_the_mask_and_the_first_key_in_one_batch`, `carry_out_keeps_the_order_of_a_decision_with_a_posted_message`, `a_short_batch_bumps_the_counter_of_each_kind_it_carried`, `a_decision_that_overflows_sends_the_whole_press_in_a_second_batch` | yes |
| M4 | the mask pushed after the first action in `carry_out` | `carry_out_sends_the_mask_and_the_first_key_in_one_batch`, `carry_out_keeps_the_order_of_a_decision_with_a_posted_message` | 3 failed: those two plus `a_decision_that_overflows_sends_the_whole_press_in_a_second_batch` | yes |
| M5 | the batch not emptied and the kind flags not cleared on send (`batch.clear()` removed) | `a_short_batch_bumps_the_counter_of_each_kind_it_carried`, `a_two_stroke_batch_hands_two_records_to_the_sender` | 3 failed before the suite hung: `carry_out_keeps_the_order_of_a_decision_with_a_posted_message`, `carry_out_sends_no_mask_stroke_when_the_decision_asks_for_none`, `a_two_stroke_batch_hands_two_records_to_the_sender`; then the run had to be killed after 150 s (see finding F5) | yes (by assertion and by hang) |
| M6 | the short-count counter bumps twice | `a_short_batch_bumps_the_counter_of_each_kind_it_carried` | 1 failed: it (`1096 passed; 1 failed; 12 ignored`) | yes |
| M7 | the no-log:: scan of `src/logging/mod.rs` reads lines again | the pack predicted `scan::tests::fn_lines_and_production_lines_read_code_not_lines` | caught by a different test: `logging::tests::the_functions_on_the_hook_path_log_nothing` (1 failed) | yes |
| M8 | the gesture-path scan of `src/hook/keyboard_hook_callback.rs` reads lines again | the pack predicted the shared scan test | caught by `hook::keyboard_hook_callback::tests::the_gesture_path_starts_no_thread` (1 failed) | yes |
| M9 | the `system_function` scan reads lines again | the pack predicted the shared scan test | caught by `system::system_function::tests::every_language_request_and_every_posted_message_goes_through_post_to_foreground` (1 failed) | yes |
| M10 | the watchdog's scans read lines again | the pack predicted the shared scan test | **NOT CAUGHT**: `test result: ok. 1097 passed; 0 failed; 12 ignored; 0 measured; 0 filtered out` - the whole suite stayed green | **NO** |
| M10a | the watchdog's injection scan (`the_watchdog_injects_no_input`) reads lines again | the same | **NOT CAUGHT**: `1097 passed; 0 failed; 12 ignored` | **NO** |
| M10b | the watchdog's buffered-read range (`the_buffered_read_answers_through_the_method_that_clears_its_buffer`) reads lines again | the same | **NOT CAUGHT**: `1097 passed; 0 failed; 12 ignored` | **NO** |
| M7x | supplementary: the shared `scan::fn_lines` reads lines again | `scan::tests::fn_lines_and_production_lines_read_code_not_lines` | 1 failed: it, panicking at `src\scan.rs:290:5` with the pack's predicted message "no complete function `fn first(` before the tests module" | yes |
| L1 | the repeat flag reaches the deferred Tap arm | `deferred_sequence_and_chord_bindings_never_fire_on_auto_repeat` | 2 failed: it and `tap_held_past_its_term_with_auto_repeat_fires_nothing_on_release` | yes |
| L2 | the repeat flag reaches the deferred Hold arm | `held_hold_binding_with_repeating_action_fires_once_across_many_repeats` | 1 failed: `held_hold_binding_with_repeating_action_fires_once_when_one_repeat_is_followed_by_quiet` | yes |
| L3 | the repeat flag reaches the deferred DoubleTap arm | `deferred_sequence_and_chord_bindings_never_fire_on_auto_repeat` | 1 failed: `a_repeat_inside_the_double_tap_window_does_not_restart_it` | yes |
| L4 | the repeat flag reaches the sequence arm | `a_repeat_of_a_sequence_step_does_not_count_as_the_next_step` | 1 failed: it | yes |
| L5 | the repeat flag reaches the chord arm | `repeats_of_both_chord_keys_do_not_complete_the_chord_again` | 1 failed: it | yes |

**Count: 14 of the 15 named mutations caught (M1-M9, L1-L5). M10 is not caught.** With the
supplementary M7x, 15 of 16.

### 3.1 The restore evidence

Every mutation was reverted with `git checkout --` of the touched files. After every mutation
`git diff --exit-code` answered 0 and the SHA256 of each touched file was equal to the SHA256 of
the pristine copy of the same file in a second worktree at the same commit
(`RESTORED_HASH_EQUAL=True` in `<lane>/logs/mutations-part2.txt` and
`<lane>/logs/mutations-probe.txt`; the first part of the sweep,
`<lane>/logs/mutations-part1.txt`, printed `GIT_DIFF_EXIT=0` with the hash column taken before
the restore and therefore always false - the authoritative comparison is the one above and
`git diff --exit-code`). At the end of the sweep `git status --short` in the mutation worktree
was empty, and the eight touched files hashed identically to their pristine copies:

| File | SHA256 after the sweep |
|---|---|
| `src/platform/input.rs` | C4BC6B33C85B8AF45563479D6B461EB27FCA09F0F0AE22FB98D73A07419DDDFA |
| `src/hook/keyboard_hook_callback.rs` | E587DE0DA641D54FEF19DE958E708D8299C200D6E19B1EB438211759780BD4F0 |
| `src/logging/mod.rs` | 8B95EFD2EA1EAFCF32CA1701AA6429993D65E66DA6BE2E31F7B0A0B1C62278E6 |
| `src/system/system_function.rs` | A60B8568CB1465A064506B839DCB3E9510C20892190B6722954AAFB4453E9BB9 |
| `src/hook/watchdog/mod.rs` | 5AE631114FDBD478A4B33D19F0CBCCB19C92C293F149CFDD6889E684585F42FE |
| `src/scan.rs` | 7535BEB447EFA4FBFF84EA755D65065A02B74C1DDC2A9F2904BAAE84DB38052D |
| `src/engine/winner.rs` | 392C295320B304DEF28D94563A59CFD9CB7BDC59798B7E39E6D9B70DA5D76C85 |
| `src/engine/mod.rs` | 10265767C52211212AE75C4D0A55AE6086FD9B6AF4B405862B516BAFBED3A720 |

The `src/platform/input.rs` and `src/scan.rs` hashes are the same values the developer recorded
in `impl.md` sections 4.1 and 4.3, so the developer's own pin-bite evidence is corroborated.

## 4. The latency bench (counted apart, never a pass)

The command of `src/bench.rs:10`, the only `--ignored` run of this lane:

```powershell
$env:KS_BENCH_OUT='<file>'; $env:KS_BENCH_LABEL='<label>'
cargo test --release --locked --lib bench::latency_bench -- --ignored --exact --test-threads=1
```

Run in `wt/bench-p` (P = master + C1 = 1130882) and `wt/bench-h` (H = d38260a), each with its own
release target directory. Six runs per tree: three first, then three more after the first
measurement showed the gated row sitting at the bench's reporting floor (the brief allows a
rerun; the rerun is included in the medians below).

| Tree | Runs | Every run printed |
|---|---|
| P | 6 | `running 1 test`, `test bench::latency_bench ... ok`, `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1078 filtered out` |
| H | 6 | `running 1 test`, `test bench::latency_bench ... ok`, `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1106 filtered out` |

Raw output files (one Markdown table per run):

- `<lane>/bench/P-run1.md`, `P-run2.md`, `P-run3.md`, `P-run4.md`, `P-run5.md`, `P-run6.md`
- `<lane>/bench/H-run1.md`, `H-run2.md`, `H-run3.md`, `H-run4.md`, `H-run5.md`, `H-run6.md`

### 4.1 The D16 gate: `H R22 p50 <= P R22 p50 + H R21 p50`

| Quantity | Value | The six runs |
|---|---|---|
| P R22 p50 (median of six) | **0.050 us** | 0.100, 0.000, 0.000, 0.000, 0.100, 0.100 |
| H R22 p50 (median of six) | **0.000 us** | 0.000, 0.000, 0.000, 0.100, 0.000, 0.100 |
| H R21 p50 (median of six, evidence) | **0.000 us** | 0.000 in every run |
| The bound | 0.000 <= 0.050 + 0.000 = 0.050 | **MET**, margin 0.050 us |

The finer cross-check, on the row's means (the bench prints them at 1 ns, the p50 at one
0.1 us quantum): P R22 mean **0.052 us**, H R22 mean **0.043 us**, H R21 mean **0.026 us**;
0.043 <= 0.052 + 0.026 = 0.078, a margin of 0.035 us against a run-to-run spread of the means of
0.007 us (P) and 0.025 us (H). On that measure the bound is met with a margin larger than the
noise.

**D16 verdict: MET.** The caveat is stated plainly: the gated row's p50 is quantised at 0.1 us on
both trees (its median sample is below 0.05 us), so the p50 form of the bound is met with a
margin of half a quantum; the mean form is the finer evidence and it is met with a margin
larger than the spread of the means.

| Row | What | P | H | Verdict |
|---|---|---|---|---|
| R21 | the build half of `send_counted` for the masked `PressKey(Left)` batch (no `SendInput`) | not on P | p50 0.000 us, mean 0.026 us | evidence; the slack the gate allows |
| R21v | one `MapVirtualKeyW(VK_LEFT, MAPVK_VK_TO_VSC_EX)`, the call the table replaces | p50 0.271 us | p50 0.280 us | the probe: **no gate** |
| R22 | `carry_out` of a masked `PressKey(Left)` decision | p50 0.050 us | p50 0.000 us | **the gate: MET** |

Two things the bench cannot measure and the cut says so: the saved syscall (one `SendInput`
instead of two for a masked decision - the bench injects nothing), and the asymmetry that makes
the gate conservative in H's favour (on P, `carry_out` pushes the fast action into a thread-local
`Vec` that the drain empties, so a P sample holds one small allocation; on H the ring write is a
fixed-array store).

The developer's probe in `bench-dev-probe.md` (P R22 p50 0.100 us, H R22 p50 0.000 us, H R21 p50
0.000 us) is **not** the official measurement; the numbers above are the tester's, six runs per
tree.

### 4.2 The other rows (H against P)

Every row is MEASURED. The rule column names the cut the rule comes from: D10 of
`docs/ks-orch/p2-2.2-timers/cut.md`, D14 of `p2-2.3-control-window/cut.md`, D13 of
`p2-2.5-latency-trim/cut.md` and `p2-2.4-watchdog/cut.md`.

| Row | Rule | P p50 | H p50 | Verdict |
|---|---|---|---|---|
| R1 | p50 <= 1.25 x P + 0.1 us | 0.000 | 0.000 | met (means 0.049 / 0.049) |
| R2 | p50 <= 1.25 x P + 0.1 us | 0.100 | 0.100 | met |
| R3 | p50 <= 1.25 x P + 0.1 us | 0.100 | 0.100 | met |
| R4 | p50 <= 1.25 x P + 0.5 us; p99 <= 1.5 x P p99 + 2 us | 0.200 (p99 0.750) | 0.200 (p99 0.700) | met |
| R5 | p50 <= P p50 | 0.200 | 0.200 | met (equal) |
| R6/5 | p50 <= 1 ms and <= P p50 + 0.5 ms | 364.3 | 381.9 | met |
| R6/20 | the same | 307.5 | 430.7 | met |
| R6/50 | the same | 327.8 | 331.3 | met |
| R6/200 | the same | 252.8 | 320.6 | met |
| R7 | p50 <= P p50 + 20 us; p99 <= 1.5 x P p99 + 50 us | 10.000 (p99 69.95) | 10.500 (p99 55.85) | met |
| R9 | D14: p50 <= 0.5 x control p50 **and** <= H R12 p50 + 2 us | 0.100 | 0.150 | the first clause is not evaluable with P as the control (see F6); the second is met (0.150 <= 2.100); the means are 0.150 and 0.159 us |
| R10 | p50 <= P p50 + 0.5 us | 0.300 | 0.300 | met |
| R11 | p50 <= P p50 + 0.5 us; the witness against 5.4 us | 0.600 | 0.600 | met (0.600 is far below 5.4) |
| R12 | p50 <= 1.05 x P + 0.1 us; p99 <= 1.5 x P p99 + 2 us | 0.100 (p99 0.200) | 0.100 (p99 0.200) | met |
| R13 | H R13 p50 <= H R7 p50 + 20 us | 9.900 | 10.750 | met (10.750 <= 10.500 + 20) |
| R14 | p50 <= H R14c p50 + 0.3 us (the 1 ms-paced rows gate on p50 only) | 0.350 (R14c 0.200) | 0.200 (R14c 0.200) | met |
| R14c | the control of R14 | 0.200 | 0.200 | the control |
| R15 | evidence | 2.400 | 2.450 | evidence |
| R16 | the standing gate (2.5 D13, CLAUDE.md): H p50 <= H R12 p50 + 20 us | 1.650 | 1.400 | met (1.400 <= 20.100); the trim lane's provisional clause is out of scope here (F6) |
| R17t | evidence | 0.001 | 0.001 | evidence |
| R17a | evidence | 0.413 | 0.463 | evidence |
| R17c | provisional bound: p50 <= 1.0 us | 0.008 | 0.009 | met |
| R17f | evidence | 0.002 | 0.002 | evidence |
| R17g | provisional bound: p50 <= 5.0 us | 0.286 | 0.293 | met |
| R17p | evidence | 0.950 | 0.950 | evidence |
| R18 | evidence; sanity bound p50 <= 8 x R17a p50 + 0.5 us | 3.350 | 3.450 | met (3.450 <= 4.204) |
| R19 | p99 <= 100 us on H; p50 by the R4 rule | 0.300 | 0.350 | met (H p99 max 0.5 us) |
| R19 (key-down samples) | the same | 0.300 | 0.450 | met |
| R19b | the same | 0.400 | 0.400 | met |
| R19c | the same | 0.350 | 0.350 | met |
| R19w | the same | 0.200 | 0.300 | met |
| R19w (key-down samples) | the same | 0.300 | 0.400 | met |
| R19e | evidence | 0.116 | 0.117 | evidence |
| R20 | evidence | 0.068 | 0.071 | evidence |
| R12m | the 2.5 rules need the N tree, which does not exist for this lane | 0.600 | 0.600 | evidence |
| R12m2 | the same | 1.000 | 1.000 | evidence |
| R27 | evidence | 2.350 | 2.250 | evidence |
| R27l | evidence | 2.550 | 2.550 | evidence |
| R28 | p50 <= R27 p50 + 1.0 us and p50 <= 20 us | 2.300 | 2.350 | met (2.350 <= 3.250 and <= 20) |

No row breaches its rule. The two rows whose rule names a control tree that this lane does not
have (R9 and R16) are reported in F6 with their numbers.

## 5. Acceptance criteria of roadmap item 3.1

The item's own **Acceptance** list (`book/src/roadmap.md:709-719`) has three lines; the "What"
paragraph adds two more claims that the lane's tests speak to.

| Criterion | Evidence | Status |
|---|---|---|
| `rg "SendInput\\(" src` finds one place | the grep over `src` on the H worktree finds one code line, `src/platform/input.rs:245` (the other occurrence is the doc comment of the scan at :552); pinned by `platform::input::tests::the_input_module_is_the_only_injection_site` (ok) and `the_module_imports_only_the_sentinel_and_the_counters` (ok) | **verified** |
| One module is the only place that calls `SendInput` | the same scan: `SendInput(` -> `src/platform/input.rs` 1; `KEYBDINPUT {` -> 1; `injected_sentinel()` -> `src/core/constants.rs` 2 and `src/platform/input.rs` 1; `MapVirtualKeyW(` -> 1; `force_real_send` -> 1 | **verified** |
| `wScan` comes from `MapVirtualKeyW(MAPVK_VK_TO_VSC_EX)` | `the_table_holds_the_scan_codes_of_the_layout_independent_keys`, `the_process_table_is_what_map_virtual_key_returns`, `the_scan_table_holds_one_raw_value_per_virtual_key`, `a_batch_built_with_the_zero_table_has_no_scan_code_and_no_flag`, `every_key_record_carries_its_scan_code_and_the_extended_flag` (all ok) | **verified** |
| `KEYEVENTF_EXTENDEDKEY` is set for the arrows, Ins, Del, Home, End, PgUp, PgDn, RCtrl, RAlt, Win and Apps | the flag is derived from the byte above the low byte of the table's value (D7). On this machine the table returns no `0xE0` prefix for the ten navigation keys, so those records carry **no** flag. The lane records this as FU-I5 (`impl.md` section 6), in the `audit.md` status line and in known-issue row 38 | **verified as implemented; it deviates from the sentence of the road map** (F4) |
| `(Left, [LAlt])` builds LAlt up, Left down (extended), Left up (extended), LAlt down, E8 down, E8 up | **not this lane**: the held-modifier half belongs to `p3-3.1-held-modifiers` (cut Q7, `impl.md` 7.1). The lane delivers the other half of that decision - one batch of [E8 down, E8 up, Left down, Left up] - pinned by `carry_out_sends_the_mask_and_the_first_key_in_one_batch` (ok) | **out of scope for this lane (declared)** |
| `Alt+J -> PressKey("Left")` moves the cursor in Notepad | the owner's manual check M2 of `impl.md` section 10, and the ignored test `platform::input::tests::the_menu_mask_key_is_inserted_into_the_input_stream` (M1). No agent ran either | **manual, not verified** |
| In `Text`, `\n` becomes Enter and `\t` becomes Tab | `type_text_presses_enter_for_a_newline`, `text_strokes_presses_enter_and_tab_and_keeps_the_order_of_the_text`, `a_long_text_is_one_call_of_four_thousand_records`, `an_empty_text_records_nothing` (all ok) | **verified** |
| Every synthesized event carries the sentinel | `every_record_of_every_batch_kind_carries_the_sentinel` (ok) plus the injection-site scan | **verified** |
| A press is never split between two `SendInput` calls | `a_full_batch_takes_no_press` (ok), `a_decision_that_overflows_sends_the_whole_press_in_a_second_batch` (ok) | **verified** |
| A short batch is counted once per kind | `a_short_batch_bumps_the_counter_of_each_kind_it_carried` (ok) | **verified** |

No acceptance bullet is missing a test. The two that are not covered by a test are covered by a
declared manual check (M2) or belong to the other half of the item.

## 6. The book

`mdbook build book -d C:\projects\tmp\ks-orch\p3-3.1-input-module\book-tester` from the H
worktree: **exit 0**.

Output:

```
INFO Book building has started
INFO Running the html backend
INFO HTML book written to `C:\projects\tmp\ks-orch\p3-3.1-input-module\book-tester`
```

One warning, and it is the same one the developer recorded:

```
Warning: The mdbook-mermaid preprocessor was built against version 0.5.0 of mdbook, but we're
being called from version 0.5.4
```

It is a version skew of the mermaid preprocessor, not a defect of the book's pages.

## 7. The manual checks (never run)

The twelve ignored tests of the HEAD build, as `cargo test` printed them. **None of the eleven
manual checks was executed by any agent in this lane**; they are the owner's.

| # | Ignored test | What the owner checks by hand |
|---|---|---|
| 1 | `platform::input::tests::the_menu_mask_key_is_inserted_into_the_input_stream` (moved into the module by this lane) | run it with `--ignored` while Notepad has the focus: 2 of 2 records, nothing typed, no menu opens (M1) |
| 2 | `platform::desktop::tests::input_is_on_this_desktop_while_a_human_uses_it` | run it at the unlocked desktop (not over Remote Desktop with the session locked): this desktop receives keyboard input |
| 3 | `platform::focus::tests::a_save_as_dialog_reads_as_a_dialog_with_a_focused_control` | start it, then within 5 s click into the File name box of a Save As dialog: the foreground window reads as a dialog and its thread's focus is a window other than the dialog |
| 4 | `platform::foreground::tests::the_foreground_cache_names_the_focused_notepad` | start it, then focus a Notepad window within 5 s: the cache names notepad.exe in any case |
| 5 | `core::executor::tests::the_win32_runner_opens_a_url` | the page opens in the default browser through the Win32Runner on a real executor thread |
| 6 | `core::executor::tests::the_win32_runner_types_a_text` | within 3 s focus an empty Notepad: the whole phrase appears at once |
| 7 | `hook::ipc_server::tests::hold_the_daemon_pipe_name_for_a_manual_start` | hold the pipe for 60 s, start the release daemon, check it stops with "[FATAL] could not create the IPC pipe", press CapsLock in Notepad and check that it is not remapped |
| 8 | `system::registry::tests::live_registry_with_the_language_hotkey_not_assigned_has_no_combination` | set Settings > Time & language > Typing > Advanced keyboard settings > Input language hot keys > Switch Input Language to (Not assigned) first, and restore it afterwards |
| 9 | `engine::scenarios::manual_checks::m1_scrolllock_then_ctrl_s_switches_the_layout` | in Notepad, ScrollLock then Ctrl+S within 500 ms switches the layout, opens no Save dialog |
| 10 | `engine::scenarios::manual_checks::m2_holding_scrolllock_and_typing_x_types_x` | holding ScrollLock and typing x types x and fires nothing |
| 11 | `engine::scenarios::manual_checks::m3_scrolllock_then_ctrl_shift_s_opens_save_as` | ScrollLock then Ctrl+Shift+S opens Notepad's Save As dialog |
| 12 | `bench::latency_bench` | **not a manual check**: the bench of section 4, counted apart from the pass count and never a pass. It was run with the only permitted `--ignored` command (`src/bench.rs:10`, `--lib` only). |

The owner's own checks M1-M8 of `impl.md` section 10 are the owner's too; M4 (KS-36's app-level
half: `PressKey("Up")` in an RDP or Hyper-V window with NumLock on, `PressKey("RAlt")` as AltGr)
is the one that matters for this lane, because the table of this machine gives the navigation
block no `0xE0` prefix.

## 8. Findings

### F1. The watchdog's three scans are not pinned - RED

**What.** The lane's C2 (FU-S1) moved `tests_start` and `fn_lines` into `src/scan.rs` and turned
every scan that read raw lines into one that reads code. The shared helper is pinned: M7x (the
helper reading raw lines again) fails `scan::tests::fn_lines_and_production_lines_read_code_not_lines`
with the panic "no complete function `fn first(` before the tests module", exactly as the pack
predicted. Three of the four *call sites* are pinned too: M7 (the no-log:: scan), M8 (the
gesture-path scan) and M9 (the `system_function` scan) each fail their own test.

**What is not pinned.** All three of the watchdog's scan sites. Reverting any of them to raw
lines leaves the whole suite green:

| Mutation | Site | Result |
|---|---|---|
| M10 | `src/hook/watchdog/mod.rs`, the `allowed` ranges of `no_key_data_leaves_the_raw_input_read` | `test result: ok. 1097 passed; 0 failed; 12 ignored; 0 measured; 0 filtered out` |
| M10a | `src/hook/watchdog/mod.rs`, the ranges of `the_watchdog_injects_no_input` | `test result: ok. 1097 passed; 0 failed; 12 ignored; 0 measured; 0 filtered out` |
| M10b | `src/hook/watchdog/mod.rs`, the range of `the_buffered_read_answers_through_the_method_that_clears_its_buffer` | `test result: ok. 1097 passed; 0 failed; 12 ignored; 0 measured; 0 filtered out` |

**Why it matters.** The line-reading variant is not a harmless variant: the raw-line range ends
at the first line that is exactly "}", which can be *before* the end of the function, so the
scanned span can be shorter than the code-based one and a real violation can slip past. The
watchdog's three scans are the ones that keep key data out of the raw-input read and injected
input out of the watchdog.

**Why the tester's mutation is a fair one.** It is the pack's own M10 ("the watchdog's scans read
lines again"), it is the pre-C2 behaviour of those three sites, and the same shape of mutation
was caught at the other three sites (M7, M8, M9). The pack's expectation for M10 - that the
shared helper panics - cannot hold, because the mutation replaces the call and leaves the shared
helper untouched; that is why the pack's prediction and the observed result differ.

**Who fixes it.** The developer, with a test that pins each of the three watchdog sites (the
pack's expectation for M10 would have to be re-derived), or the reviewer, by accepting the gap
in writing. The tester was not allowed to commit in this lane and did not add a test.

### F2. An inverted assertion message - Minor

`src/hook/main_thread.rs:1093-1096` asserts that the RCtrl record **carries** the extended flag
(`rctrl.dwFlags.0 & KEYEVENTF_EXTENDEDKEY.0 != 0`) while the failure message reads "the RCtrl
key-down carries no extended flag". The assertion is right (RCtrl's measured value is `0xE01D`,
so the flag is set); the message is wrong. A reader who "repairs" the message by inverting the
assertion would break a passing test.

### F3. `push_mask` has no capacity guard - Minor

`src/platform/input.rs:76-81` writes two slots without a capacity check of its own. Its safety
rests on the caller using it on an empty batch - which `carry_out` does - but the code does not
enforce the convention; the doc comment states it.

### F4. The read-only table test pins this machine's measured values - Minor

`src/platform/input.rs:697-825` (`the_table_holds_the_scan_codes_of_the_layout_independent_keys`)
expects the values `MapVirtualKeyW` returns on this machine (layout `00000419`): no `0xE0` prefix
for the navigation block and the arrows, `0x54` for Print Screen, `0xE11D` for Pause. A machine
or a CI image whose layout returns the `0xE0`-prefixed values of Microsoft's table would fail
the test. The cut's second-machine rule (D7, K3-M2) says such a difference is recorded and
escalated rather than corrected inside the lane, but no CI run of this branch exists yet, because
only the merge step pushes.

### F5. The overflow path's termination rests on one line - Observation

M5 (`batch.clear()` removed from `send_counted`) did not fail an assertion and stop: three tests
failed, and then the suite **hung**. `carry_out`'s loop `while !batch.push_press(vk) { send_counted(&mut batch); }`
never ends when the batch is not emptied. The product is correct (it clears the batch), but the
guard is one line in one place and the dependency is not written down; a comment at the loop
would name it.

### F6. Two bench clauses whose control tree does not exist for this lane - Observation

- **R9** (2.3 D14): "H p50 <= 0.5 x C11 p50 and <= H R12 p50 + 2 us". `C11` is the 2.3 lane's own
  control; this lane's control is P. With P substituted the clause reads 0.150 <= 0.050 us, which
  is not satisfiable at the bench's 0.1 us p50 quantum (half of 0.100 us is below one quantum).
  The second clause is met with a wide margin, the means are 0.150 us (P) and 0.159 us (H), and
  the lane does not touch the foreground cache path that R9 times.
- **R16** (2.5 D13): the provisional clause "H p50 <= 0.5 x P R16 p50" (0.825 us) belongs to the
  trim lane's P/N/H setup, where N is P with one removed line. No N tree exists for this lane.
  The standing gate (H R16 p50 <= H R12 p50 + 20 us) is met with a wide margin: 1.400 <= 20.100.

Both rows are reported as evidence rather than as breaches, with their numbers above.

## 9. What was not run, and why

- **The daemon, `swch.exe`, any hook or raw-input installer, any `SendInput`, any input
  injection, any registry write, any system setting change**: prohibited by the safety rules and
  by the brief. Nothing of the kind happened.
- **The eleven manual ignored tests**: they need the live desktop, a real Notepad, an elevated
  daemon or a registry setting. They are listed in section 7 as the owner's checks. They are
  not passes.
- **`cargo test --release` as a whole suite**: the release daemon carries a `requireAdministrator`
  manifest and would prompt for UAC. The only `--ignored` run of this lane is the bench of
  section 4, with `--lib` only and exactly the command of `src/bench.rs:10`.
- **`cargo test -- --ignored` and `--include-ignored`**: never used.
- **The mdbook RON validation harness (cfgcheck)** of the C9 lane: the developer's evidence
  (`impl.md` 8.4), not re-run by the tester.
- **The held-modifier half of roadmap item 3.1** (`p3-3.1-held-modifiers`): not this lane.
- **The app-level half of KS-36** (RDP, VM, games, AltGr): no agent can settle it without
  injection; it is the owner's manual check M4.

## 10. The worktrees

Ten worktrees were created under `C:/projects/tmp/ks-orch/p3-3.1-input-module/wt/` and all ten
were removed:

| Worktree | Commit | Used for |
|---|---|---|
| `wt/head` | d38260a | the gate of section 1 |
| `wt/mut` | d38260a | the mutation sweep (M1-M9, L1-L5) |
| `wt/mut2` | d38260a | the two extra watchdog mutations (M10a, M10b) |
| `wt/bench-p` | 1130882 | the bench on P |
| `wt/bench-h` | d38260a | the bench on H |
| `wt/c1` | 1130882 | the C2 red-first replay |
| `wt/c3` | 6e61758 | the C3 and C4 red-first replay |
| `wt/c4` | 35b0920 | the C5 red-first replay |
| `wt/c5` | b76df14 | the C6 red-first replay |
| `wt/c6` | cf749c9 | the C7 red-first replay |

Each was removed with `git worktree remove` (no `--force`; the four with a transplanted test
snippet were first cleaned with `git checkout -- .`), followed by `git worktree prune`. The
scratch target directories `<lane>/target-wt` and `<lane>/target-wt2` were removed as well.

The final state of the repository:

```
C:/projects/switch-rs d38260a [fix/input-module]
```

`git status --short` in the shared checkout is empty and `git rev-parse HEAD` still answers
d38260a: the tester changed nothing in the shared tree.

## 11. The verdict

**RED.** The gate is green, all five red-firsts replay red on their parents and green on HEAD,
the D16 bench bound is met and the book builds, but one of the fifteen named mutations is not
caught: the watchdog's three scans can read raw lines again with the whole suite green (F1).
The product behaviour of the lane is verified; the gap is in the test suite's own coverage of
FU-S1's third migration.

TEST DONE

