RED: lib 1101 passed / 0 failed / 12 ignored, ipc 7 passed / 0 failed / 0 ignored (1108 passed in total); the gate on HEAD dfaf7b5 is green, 3 of 3 red-firsts replay red on their parents and green on HEAD, the D16 bench bound is met and the book builds - but 2 of the 20 mutations are uncaught (M9: the OS-prefix disjunct of D17 is unpinned; M11: the mask-retry loop of carry_out is unpinned) and the C12 pin is presence-only (a functionally equivalent bypass leaves the whole suite green).

# Tester round 2: p3-3.1-input-module - the fix round of roadmap item 3.1 "Single input module"

| Item | Value |
|---|---|
| Repository | C:/projects/switch-rs |
| Branch | fix/input-module |
| HEAD examined | dfaf7b5178827b2dcc3a79928ac3614e13b53526 (C13, the docs commit) |
| Base | master = origin/master = fc97949ba1037edf55eb24a41129fa2d460c8156 |
| Round-1 HEAD (the parent of the fix round) | d38260a (C9) |
| Fix-round commits | 52ba547 (C10), 3edcd0f (C11), 6381f59 (C12), dfaf7b5 (C13) |
| P (the bench control) | 113088246fd9c40f391b70f45de7d0b9be66c4b5 (master + C1) |
| Working tree of the shared checkout | clean, untouched by the tester |
| Tester worktrees | seven, all under C:/projects/tmp/ks-orch/p3-3.1-input-module/wt/, all removed at the end |
| Tester commits | none (this brief forbids commits; the shared checkout was never written to) |

## 0. What the tester did and did not touch

The shared checkout at C:/projects/switch-rs was read only: `git status --short` is empty and
`git rev-parse HEAD` still answers dfaf7b5. Every build, test, replay, mutation and bench run
happened in a git worktree under C:/projects/tmp/ks-orch/p3-3.1-input-module/, each with its own
`CARGO_TARGET_DIR` under the same lane folder. The worktrees are listed and removed in section 8.

No daemon, no `swch.exe`, no hook installer, no raw-input registration, no `SendInput`, no input
injection, no registry write and no system setting change happened at any point. The only
`--ignored` run of the whole round is the latency bench of section 4, with the exact command the
brief names. The twelve ignored tests of section 6 were listed, never run; the manual checks stay
the owner's and are reported as **not run**, never as passes.

## 1. The gate on HEAD (dfaf7b5)

Run in `wt/head` with `CARGO_TARGET_DIR=<lane>/target-wt2/head`. Logs:
`<lane>/logs/r2-head-{fmt,check,clippy,test,release}.log` and `<lane>/logs/r2-mdbook.log`.

| Command | Exit | Result |
|---|---|---|
| `cargo fmt --check` | 0 | no diff; the log holds `FMT_EXIT=0` |
| `cargo check --all-targets --locked` | 0 | `Finished `dev` profile [unoptimized + debuginfo] target(s) in 17.08s`, `CHECK_EXIT=0` |
| `cargo clippy --all-targets --locked -- -D warnings` | 0 | `Compiling key-switch-rs v0.1.0 (...)` then `Finished `dev` profile [unoptimized + debuginfo] target(s) in 3.60s`, `CLIPPY_EXIT=0` |
| `cargo test --locked --no-fail-fast` | 0 | see the per-binary numbers in 1.1, `TEST_EXIT=0` |
| `cargo build --release --locked` | 0 | `Finished `release` profile [optimized] target(s) in 15.26s`, `BUILD_EXIT=0` |
| `mdbook build book -d <lane>/book-tester2` | 0 | `INFO HTML book written to ...\book-tester2`, `MDBOOK_EXIT=0` |

**Clippy freshness.** The clippy run recompiled the crate itself (`Compiling key-switch-rs v0.1.0`
in the same log), so the fingerprints were not stale and the 3.60 s is a real measurement of a
freshly checked crate, not of a cached one.

### 1.1 Per test binary (`cargo test --locked --no-fail-fast`)

| Binary | running N tests | test result line |
|---|---|---|
| lib (`src/lib.rs`) | `running 1113 tests` | `test result: ok. 1101 passed; 0 failed; 12 ignored; 0 measured; 0 filtered out; finished in 9.30s` |
| bin `src/bin/swch.rs` | `running 0 tests` | `test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s` |
| integration `tests/ipc_roundtrip.rs` | `running 7 tests` | `test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.01s` |
| doc tests | `running 0 tests` | `test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s` |

**Totals: 1108 passed, 0 failed, 12 ignored** (1101 in the library binary + 7 in the ipc binary).
The two `running 0 tests` lines are the swch binary and the doc-test target; neither is a test
suite and neither is counted as a pass of anything. The round-1 HEAD ran 1104 passed / 0 failed /
12 ignored, so the fix round added 4 passing tests and no failure.

The mdbook run printed one warning, unrelated to the lane: `The mdbook-mermaid preprocessor was
built against version 0.5.0 of mdbook, but we're being called from version 0.5.4`.

## 2. The red-first replays of the fix round

Each replay transplants the HEAD version of the new test into the worktree of the parent commit
and runs the library tests there. The red must come from the assertion of the new test, for the
reason the developer declared, and the same test must be green on HEAD.

| Replay | Parent | Test transplanted | Result on the parent | Result on HEAD |
|---|---|---|---|---|
| C10 | d38260a | `platform::input::tests::the_table_holds_the_scan_codes_of_the_layout_independent_keys` | `test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1108 filtered out; finished in 0.00s`, exit 101 | green in the gate above |
| C10 (second test) | d38260a | `hook::main_thread::tests::every_key_record_carries_its_scan_code_and_the_extended_flag` | `test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1108 filtered out; finished in 0.00s`, exit 101 | green in the gate above |
| C11 | 52ba547 | `platform::input::tests::a_full_batch_takes_no_mask` | `test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1111 filtered out; finished in 0.00s`, exit 101 | green in the gate above |
| C12 | 3edcd0f | `hook::watchdog::tests::the_watchdog_scans_read_their_ranges_through_the_code_reader` | baseline green; one failure per mutation, see 2.3 | green in the gate above |

### 2.1 C10 at d38260a - the extended flag rule

`src/platform/input.rs`: HEAD's `DOCUMENTED` table and the rewritten table test were transplanted
into the parent, so the test asks the parent's rule the question the fix answers.

```
thread 'platform::input::tests::the_table_holds_the_scan_codes_of_the_layout_independent_keys' (28800) panicked at src\platform\input.rs:832:9:
VIRTUAL_KEY(45): the record's extended flag is false, expected true
VIRTUAL_KEY(45): the record's extended flag is false, the rule of D17 gives true
... the same two lines for VIRTUAL_KEY(36), (33), (46), (35), (34), (37), (38), (39), (40)
```

That is the developer's declared red (`logs/c10-red.log`) verbatim, twenty lines for Insert, Home,
PageUp, Delete, End, PageDown, Left, Up, Right, Down - including the declared deviation that the
report prints `VIRTUAL_KEY(45)` and not `VK_INSERT`. Log: `<lane>/logs/r2-replay-c10-input.log`.

The second C10 test, in `src/hook/main_thread.rs`:

```
thread 'hook::main_thread::tests::every_key_record_carries_its_scan_code_and_the_extended_flag' (27916) panicked at src\hook\main_thread.rs:1061:9:
the Left key-down carries no extended flag
```

Log: `<lane>/logs/r2-replay-c10-mt.log`.

### 2.2 C11 at 52ba547 - the capacity guard of push_mask

The committed form of the test is an assertion on the return value and does not compile before
the commit, so the **statement form** was transplanted (the push of the mask into a full batch,
without the `assert!`):

```
thread 'platform::input::tests::a_full_batch_takes_no_mask' (9748) panicked at src\platform\input.rs:77:9:
index out of bounds: the len is 16 but the index is 16
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1111 filtered out; finished in 0.00s
```

This is the developer's `logs/c11-red.log` text verbatim, and the panic names the site
(`input.rs:77`, the write of the two mask slots). Log: `<lane>/logs/r2-replay-c11.log`.

### 2.3 C12 at 3edcd0f - the watchdog pin

HEAD's `test_fn_lines` helper and the pin test were transplanted into the parent. The pin is a
presence check (the body of each of the three scans must mention `fn_lines(`), so the baseline at
the parent commit is green - the parent already calls `fn_lines` - and the red comes from the
mutations, each of which restores the pre-C2 raw-line form at one site:

```
=== BASELINE sites_as_they_are EXIT=0
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1112 filtered out; finished in 0.00s
=== M10 anchor_count=1
EXIT=101
thread 'hook::watchdog::tests::the_watchdog_scans_read_their_ranges_through_the_code_reader' (29712) panicked at src\hook\watchdog\mod.rs:2871:13:
no_key_data_leaves_the_raw_input_read does not take its range from scan::fn_lines
test result: FAILED. 1100 passed; 1 failed; 12 ignored; 0 measured; 0 filtered out; finished in 8.99s
=== M10a anchor_count=1
EXIT=101
the_watchdog_injects_no_input does not take its range from scan::fn_lines
test result: FAILED. 1100 passed; 1 failed; 12 ignored; 0 measured; 0 filtered out; finished in 9.33s
=== M10b anchor_count=1
EXIT=101
the_buffered_read_answers_through_the_method_that_clears_its_buffer does not take its range from scan::fn_lines
test result: FAILED. 1100 passed; 1 failed; 12 ignored; 0 measured; 0 filtered out; finished in 8.59s
RESTORED_HASH_EQUAL=True
```

Exactly one failure in each run, and the failure names the site. The three names are the three
watchdog scans of `src/hook/watchdog/mod.rs` (`:2919`, `:2950-2954`, `:2983`). The transplanted
file is kept at `<lane>/logs/r2-c12-transplanted.rs`; the log is `<lane>/logs/r2-replay-c12.log`.

**All three red-firsts of the fix round are confirmed.**

## 3. The mutation sweep on HEAD (dfaf7b5)

Method: in `wt/mut` (dfaf7b5, `CARGO_TARGET_DIR=<lane>/target-wt2/mut`) every mutation is an
exact-text edit whose anchor is asserted to be unique - the driver refuses an ambiguous anchor -
then `cargo test --locked --lib` runs with a 240 s timeout, then the file is restored from a saved
copy and the SHA256 of the restored file is compared with the pristine one, and `git diff
--exit-code` must be clean. Log: `<lane>/logs/r2-mutations.txt`; the spec with the anchors:
`<lane>/tools/r2_muts.json`; the driver: `<lane>/tools/r2_mutrun.py`. The pack's section-8
mutations are M1-M16; T1-T4 are the tester's own four, added because the brief asks for at least
two mutations of the tester's own. The pack's M10/M10a/M10b (the round-1 names for the three
watchdog sites) are M13/M14/M15 here, and they were also replayed inside the C12 red-first of
section 2.3.

| # | Mutation | Test that must fail (pack section 8) | Observed | Caught |
|---|---|---|---|---|
| M1 | the list term removed from the rule (`input.rs:244-249`) | `the_table_holds_the_scan_codes_of_the_layout_independent_keys` | `test result: FAILED. 1099 passed; 2 failed; 12 ignored` - that test and `every_key_record_carries_its_scan_code_and_the_extended_flag` | yes |
| M2 | `VK_LEFT` dropped from `EXTENDED_KEYS` (36 -> 35) | the table, the index and the main_thread test | `test result: FAILED. 1098 passed; 3 failed; 12 ignored` - all three | yes |
| M3 | `VK_SNAPSHOT` added (36 -> 37) | the index and the table test | `test result: FAILED. 1099 passed; 2 failed; 12 ignored` | yes |
| M4 | `VK_RETURN` added | the index and the table test | `test result: FAILED. 1099 passed; 2 failed; 12 ignored` | yes |
| M5 | `VK_NUMLOCK` added | the index and the table test | `test result: FAILED. 1099 passed; 2 failed; 12 ignored` | yes |
| M6 | `VK_RSHIFT` added | the index and the table test | `test result: FAILED. 1099 passed; 2 failed; 12 ignored` | yes |
| M7 | the flag set although `wScan == 0` | `a_record_without_a_scan_code_never_carries_the_extended_flag` | `test result: FAILED. 1099 passed; 2 failed; 12 ignored; 0 measured; 0 filtered out; finished in 9.24s` - that test plus `a_batch_built_with_the_zero_table_has_no_scan_code_and_no_flag`; text `Key { vk: VIRTUAL_KEY(37), up: false } carries the extended flag without a scan code` (`<lane>/logs/r2-m7-rerun.log`) | yes |
| M8 | the Unicode arm consults `EXTENDED` | `a_unicode_stroke_is_the_unit_itself_with_no_extended_flag` | `test result: FAILED. 1100 passed; 1 failed; 12 ignored` - that test | yes |
| **M9** | **the OS-prefix term removed from the rule** | **the table test and `every_key_record_carries_its_scan_code_and_the_extended_flag` (the pack expects both to fail)** | **`test result: ok. 1101 passed; 0 failed; 12 ignored`, exit 0 - the whole suite is green** | **NO** |
| M10 | `push_mask` ignores its capacity check | `a_full_batch_takes_no_mask` | `test result: FAILED. 1100 passed; 1 failed; 12 ignored` - that test (a panic, index out of bounds) | yes |
| **M11** | **`carry_out` does not retry after `push_mask` returns false** | **none that the pack can name (the pack expects the suite to stay green)** | **`test result: ok. 1101 passed; 0 failed; 12 ignored`, exit 0** | **NO** |
| M12 | the watchdog decoy (a dummy `fn_lines(` plus a raw-line range) | none expected | `test result: FAILED. 1100 passed; 1 failed; 12 ignored` - but by `hook::watchdog::tests::no_key_data_leaves_the_raw_input_read`, **not** by the new pin | yes, by the wrong test |
| M13 | the raw-input scan reads raw lines again | the C12 pin | `test result: FAILED. 1100 passed; 1 failed; 12 ignored` - `the_watchdog_scans_read_their_ranges_through_the_code_reader` | yes |
| M14 | the injection scan reads raw lines again | the C12 pin | `test result: FAILED. 1100 passed; 1 failed; 12 ignored` - the same pin | yes |
| M15 | the buffered-read range reads raw lines again | the C12 pin | `test result: FAILED. 1100 passed; 1 failed; 12 ignored` - the same pin | yes |
| M16 | `wVk` zeroed for a virtual key | the menu mask key test and the table test | `test result: FAILED. 1099 passed; 2 failed; 12 ignored` - both | yes |
| T1 | the sentinel dropped from the record (tester's own) | - | `test result: FAILED. 1095 passed; 6 failed; 12 ignored` | yes |
| T2 | the key-up flag dropped from a key record (tester's own) | - | `test result: FAILED. 1099 passed; 2 failed; 12 ignored` | yes |
| T3 | the mask flag not recorded on the batch (tester's own) | - | `test result: FAILED. 1100 passed; 1 failed; 12 ignored` - `a_short_batch_bumps_the_counter_of_each_kind_it_carried` | yes |
| T4 | the batch not emptied on send, so the overflow loop spins (tester's own) | - | three tests failed and then the suite **hung**: `MUTATION_TEST_EXIT=-1 TIMEOUT_HANG` after 240 s | yes, by assertion and by hang |

**18 of the 20 mutations are caught. Two are not: M9 and M11.** Every mutation was restored:
after each of the twenty the log records `RESTORED_HASH_EQUAL=True GIT_DIFF_EXIT=0`, and the
final `STATUS_AFTER=` of the sweep is empty. The worktree `wt/mut` is clean at dfaf7b5.

One honest note about the method: the first attempt of M7 was compile-red from my own unbalanced
parentheses (`error: mismatched closing delimiter`, `unclosed delimiter` at `input.rs:246`), not
from the product. The mutation was re-run with balanced parentheses in a fresh scratch worktree
and the run is on disk at `<lane>/logs/r2-m7-rerun.log`: two failures, the two tests named above,
`RESTORED_HASH_EQUAL True`. A compile-red edit is not evidence about the product.

### 3.1 M9 - the OS-prefix disjunct of D17 is not pinned

The pack expected M9 to fail the table test and the main_thread test. It fails neither, and the
whole suite stays green. The reason is measured, not guessed:

```
OS-prefixed vk count: 26; prefixed but NOT on EXTENDED_KEYS: (none);
on EXTENDED_KEYS but OS gives no 0xE0 prefix: 0x23,0x25,0x26,0x27,0x28,0x2D,0x24,0x21,0x2E,0x22
```

(probe: `<lane>/tools/r2_prefixprobe.ps1`, log `<lane>/logs/r2-m9proof.log`). On this build every
virtual key the OS prefixes with `0xE0` is already on `EXTENDED_KEYS`, and the only list members
the OS does not prefix are the ten navigation keys, which get their flag from the list disjunct.
So `os_prefix || on_list` and `on_list` give the same verdict for every key this machine can
produce, and the table test - whose `expected_extended` column is Microsoft's list - cannot tell
the two disjuncts apart. M9 is therefore not observable here, but it is not harmless: it drops a
disjunct that D17 names, and it would change the answer on a keyboard or driver that sends a
`0xE0`-prefixed scan code for a key Microsoft's list does not name (FU-I7 of the pack's open
list).

A closing test exists and was demonstrated, in the tester's scratch worktree: a synthetic
`ScanTable { raw }` with `raw[VK_A] = 0xE01E` - a `0xE0`-prefixed scan code for a key that is not
on the list - fails under M9 and passes on HEAD:

```
panicked at src\platform\input.rs:984:9: the OS prefix gives the flag even for a key off the list
(under M9)              -> test result: FAILED
(on HEAD, dfaf7b5)      -> test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1113 filtered out
```

Scripts: `<lane>/tools/r2_m9proof.ps1` and `<lane>/tools/r2_closing_on_head.ps1`. The tester was
not allowed to commit in this lane, so that test is **not** in the repository; the gap is
reported as F2 in section 9.

### 3.2 The decoy M12 and the stronger M12b

The pack's M12 was the decoy it wanted tested: a dummy `fn_lines(` call plus a raw-line range,
which the pack expected to leave the suite green. The observed result differs: the suite fails,
but the failure comes from the **pre-existing** scan test `no_key_data_leaves_the_raw_input_read`
whose own range logic broke, and not from C12's new pin. So the new pin did not fall for the
decoy, but it also did not catch it.

The stronger variant M12b keeps the ranges functionally correct (a local brace-balancing range
over the function text) and adds a dummy `fn_lines(` call, so the pin's presence check passes:

```
M12b decoy, the PIN test alone      exit 0 / RESULT ok. 1 passed
M12b decoy, the whole library       exit 0 / RESULT ok. 1101 passed
```

A bypass that computes the same ranges passes both the new pin and the whole suite. The pin
proves that the text of each scan mentions `fn_lines(`, not that the range comes from it. This
is the same shape of gap as F1 of round 1, one layer down: the pin is a text check, not a
behaviour check. Script: `<lane>/tools/r2_decoy.py`.

## 4. The latency bench (counted apart, never a pass)

The command of `src/bench.rs:10`, the only `--ignored` run of this lane and of this round:

```powershell
$env:KS_BENCH_OUT='<file>'; $env:KS_BENCH_LABEL='<label>'
cargo test --release --locked --lib bench::latency_bench -- --ignored --exact --test-threads=1
```

P = 1130882 in `wt/bench-p`, H = dfaf7b5 in `wt/bench-h`, each with its own release target
directory. Four runs per tree (the brief asks for at least three). Every run printed
`running 1 test`, `test bench::latency_bench ... ok`,
`test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1078 filtered out` (P) and the same
with `1106 filtered out` (H). Raw outputs: `<lane>/bench/r2-P-run{1..4}.md` and
`<lane>/bench/r2-H-run{1..4}.md`, one Markdown table per run, with `<lane>/bench/r2-*-run*.log`
beside them.

### 4.1 The D16 gate: `H R22 p50 <= P R22 p50 + H R21 p50`

The gate is the median of the runs' p50s on each tree (cut.md D16).

| Quantity | Round 2 | The four runs |
|---|---|---|
| P R22 p50 (median of four) | **0.100 us** | 0.100, 0.100, 0.100, 0.100 |
| H R22 p50 (median of four) | **0.000 us** | 0.000, 0.000, 0.000, 0.000 |
| H R21 p50 (median of four, evidence) | **0.000 us** | 0.000 in every run |
| The bound | 0.000 <= 0.100 + 0.000 = 0.100 | **MET**, margin 0.100 us |

**D16 verdict: MET.** The finer cross-check on the row's means: P R22 mean 0.100 us, H R22 mean
0.000 us, H R21 mean 0.000 us; 0.000 <= 0.100 + 0.000. The caveat of round 1 still holds and is
stated plainly: the gated row's p50 is quantised at 0.1 us on both trees, so the p50 form of the
bound is met by a whole quantum.

| Row | What | P p50 | H p50 | Verdict |
|---|---|---|---|---|
| R21 | the build half of `send_counted` for the masked `PressKey(Left)` batch (no `SendInput`) | not on P | p50 0.000 us, mean 0.000 us | evidence; the slack the gate allows |
| R21v | one `MapVirtualKeyW(VK_LEFT, MAPVK_VK_TO_VSC_EX)`, the call the table replaces | p50 0.276 us | p50 0.279 us | the probe: **no gate** |
| R22 | `carry_out` of a masked `PressKey(Left)` decision | p50 0.100 us | p50 0.000 us | **the gate: MET** |

### 4.2 The other rows (H against P, medians of four runs)

The rule column names the cut the rule comes from: D10 of `docs/ks-orch/p2-2.2-timers/cut.md`,
D14 of `p2-2.3-control-window/cut.md`, D13 of `p2-2.5-latency-trim/cut.md`, 2.4 with ruling L2 of
`p2-2.4-watchdog/cut.md`, and the lane's own cut (D16, K1-M2).

| Row | Rule | P p50 | H p50 | Verdict |
|---|---|---|---|---|
| R1 | p50 <= 1.25 x P + 0.1 us | 0.000 | 0.000 | met |
| R2 | p50 <= 1.25 x P + 0.1 us | 0.100 | 0.100 | met |
| R3 | p50 <= 1.25 x P + 0.1 us | 0.100 | 0.100 | met |
| R4 | p50 <= 1.25 x P + 0.5 us; p99 <= 1.5 x P p99 + 2 us | 0.200 (p99 0.600) | 0.200 (p99 0.600) | met |
| R5 | p50 <= P p50 | 0.200 | 0.200 | met (equal) |
| R6/5 | p50 <= 1 ms and <= P p50 + 0.5 ms | 106.700 | 114.100 | met |
| R6/20 | the same | 188.100 | 304.100 | met |
| R6/50 | the same | 356.750 | 427.100 | met |
| R6/200 | the same | 361.000 | 356.500 | met |
| R7 | p50 <= P p50 + 20 us; p99 <= 1.5 x P p99 + 50 us | 8.900 (p99 21.100) | 9.200 (p99 20.200) | met |
| R9 | D14: p50 <= 0.5 x control p50 **and** <= H R12 p50 + 2 us | 0.100 | 0.150 | the first clause is not evaluable with P as the control (4.4, F7); the second is met (0.150 <= 2.100) |
| R10 | p50 <= P p50 + 0.5 us | 0.300 | 0.300 | met |
| R11 | p50 <= P p50 + 0.5 us; the witness against 5.4 us | 0.600 | 0.600 | met (0.600 is far below 5.4) |
| R12 | p50 <= 1.05 x P + 0.1 us; p99 <= 1.5 x P p99 + 2 us | 0.100 (p99 0.200) | 0.100 (p99 0.200) | met |
| R12m | the 2.5 rules need the N tree, which does not exist for this lane | 0.600 | 0.600 | evidence |
| R12m2 | the same | 1.000 | 1.000 | evidence |
| R13 | H R13 p50 <= H R7 p50 + 20 us | 9.650 | 10.600 | met (10.600 <= 29.200) |
| R14 | p50 <= H R14c p50 + 0.3 us (the 1 ms-paced rows gate on p50 only) | 0.200 | 0.200 | met (0.200 <= 0.500) |
| R14c | the control of R14 | 0.200 | 0.200 | the control |
| R15 | evidence | 2.450 | 2.500 | evidence |
| R16 | the standing gate (2.5 D13): H p50 <= H R12 p50 + 20 us | 1.450 | 1.450 | met (1.450 <= 20.100); the trim lane's provisional clause is out of scope here (4.4) |
| R17t | evidence | 0.001 | 0.001 | evidence |
| R17a | evidence | 0.412 | 0.412 | evidence |
| R17c | provisional bound: p50 <= 1.0 us | 0.008 | 0.009 | met |
| R17f | evidence | 0.002 | 0.002 | evidence |
| R17g | provisional bound: p50 <= 5.0 us | 0.294 | 0.292 | met |
| R17p | evidence | 1.000 | 1.000 | evidence |
| R18 | evidence; sanity bound p50 <= 8 x R17a p50 + 0.5 us | 3.900 | 3.400 | met (3.400 <= 3.796) |
| R19 | p99 <= 100 us on H; p50 by the R4 rule | 0.300 | 0.300 | met (H p99 0.500) |
| R19 (key-down samples) | the same | 0.300 | 0.300 | met (H p99 0.550) |
| R19b | the same | 0.400 | 0.400 | met (H p99 0.650) |
| R19c | the same | 0.400 | 0.400 | met (H p99 0.500) |
| R19w | the same | 0.250 | 0.200 | met (H p99 0.400) |
| R19w (key-down samples) | the same | 0.300 | 0.300 | met (H p99 0.450) |
| R19e | evidence | 0.118 | 0.113 | evidence |
| R20 | evidence | 0.074 | 0.070 | evidence |
| R27 | evidence | 3.000 | 2.800 | evidence |
| R27l | evidence | 2.800 | 2.850 | evidence |
| R28 | p50 <= R27 p50 + 1.0 us and p50 <= 20 us | 2.100 | 2.150 | met (2.150 <= 3.800 and <= 20) |

**No row breaches its rule.**

### 4.3 What moved against round 1

Round 1 measured H = d38260a with six runs per tree, round 2 measures H = dfaf7b5 with four.
The P tree is the same commit (1130882) in both rounds, so P's movement is measurement noise.

| Row | Tree | Round 1 p50 median | Round 2 p50 median | Note |
|---|---|---|---|---|
| R22 | P | 0.050 | 0.100 | one quantum up; the control of the gate, which is still met |
| R22 | H | 0.000 | 0.000 | unchanged |
| R21 | H | 0.000 | 0.000 | unchanged |
| R27 | H | 2.250 | 2.800 | up 0.55 us; evidence row, and R28's bound is met |
| R27l | H | 2.550 | 2.850 | up 0.30 us; the H p99 median fell (19.650 -> 16.450) while the H max median rose (80.100 -> 160.800), an outlier |
| R28 | H | 2.350 | 2.150 | down 0.20 us |
| R6/5, R6/20, R6/50, R6/200 | H | 381.850 / 430.700 / 331.300 / 320.600 | 114.100 / 304.100 / 427.100 / 356.500 | the round-1 numbers were taken while the machine was busy; all four stay under 1 ms |
| R7, R13, R15, R18 | H | 10.500 / 10.750 / 2.450 / 3.450 | 9.200 / 10.600 / 2.500 / 3.400 | within the run-to-run spread of the previous round |
| R16 | H | 1.400 | 1.450 | up 0.05 us; the standing bound (20.100 us) is met by a wide margin |
| R21v | H | 0.280 | 0.279 | the probe row, unchanged |

Nothing in the movement is a breach, and the gated row (R22) did not move on H.

### 4.4 The two clauses that cannot be evaluated here

- **R9** (2.3 D14, `p2-2.3-control-window/cut.md:410`): `HEAD p50 <= 0.5 x C11 p50` names the 2.3
  lane's own control tree C11, which this lane does not have; this lane's control is P. With P
  substituted the clause reads 0.150 <= 0.050, which no measurement can satisfy at the bench's
  0.1 us quantum. The second clause, `H R12 p50 + 2 us` = 2.100 us, is met with a wide margin.
  R9 is reported as evidence, exactly as round 1 did under F6.
- **R16** (2.5 D13): the provisional clause `H p50 <= 0.5 x P R16 p50` belongs to the trim lane's
  P/N/H setup, where N is P with one removed line; no N tree exists for this lane. The standing
  gate `H R16 p50 <= H R12 p50 + 20 us` = 20.100 us is met with a wide margin (1.450).

The same situation as round 1's F6, unchanged by the fix round.

## 5. The book and the RON validation harness

`mdbook build book -d <lane>/book-tester2` from the `wt/head` worktree: **exit 0**, output
`INFO HTML book written to C:\projects\tmp\ks-orch\p3-3.1-input-module\book-tester2`. One
warning, the same one the developer recorded and the same one round 1 saw:

```
Warning: The mdbook-mermaid preprocessor was built against version 0.5.0 of mdbook, but we're
being called from version 0.5.4
```

It is a version skew of the mermaid preprocessor, not a defect of the pages.

**The RON validation harness** (`book/src/methodology.md#validation-harness`) was rebuilt from the
book against the `wt/head` tree (a path dependency, so the shared checkout was never touched):
harness at `<lane>/cfgcheck-r2`, driver `<lane>/tools/r2_cfgcheck.py`, log
`<lane>/logs/r2-cfgcheck.log`. The pages C13 edited are `book/src/config/actions.md` and
`README.md`; 15 RON blocks were extracted from them (8 from `actions.md`, 7 from `README.md`) and
each was loaded twice: unwrapped, as it is printed in the page, and wrapped in a whole config.

**The developer's claim is reproduced exactly.**

| Block | Page | Unwrapped | Wrapped |
|---|---|---|---|
| config-actions-1 | `book/src/config/actions.md` block 1 | ERR | OK |
| config-actions-2 | block 2 | ERR | OK |
| config-actions-3 | block 3 | ERR | OK |
| config-actions-4 | block 4 | ERR | OK |
| config-actions-5 | block 5 | ERR | OK |
| config-actions-6 | block 6 | ERR | OK |
| config-actions-7 | block 7 | ERR | OK |
| config-actions-8 | block 8 | ERR | OK |
| README-1 | `README.md` block 1 | **OK** | ERR |
| README-2 | block 2 | ERR | OK |
| README-3 | block 3 | ERR | OK |
| README-4 | block 4 | ERR | OK |
| README-5 | block 5 | ERR | OK |
| README-6 | block 6 | ERR | OK |
| README-7 | block 7 | ERR | OK |

**14 of the 15 blocks load only in the wrapped variant**, and the README's first block loads
unwrapped (`OK: 5 bindings`) and fails wrapped - because it is already a whole config:

```
ERR: config parse error (...wrapped-README-1.ron): 5:21: Unexpected field named 'bindings' in
'RawBinding', expected one of 'keys', 'sequence', 'chord', 'action', 'block_default',
'block_original_combo', 'when', 'trigger', 'allow_extra_modifiers', or 'repeat' instead
```

The 14 unwrapped failures all say the same thing, which is the expected reason - a page prints
the bindings, not the config:

```
ERR: config parse error (...config-actions-1.ron): 1:7: Unexpected field named 'keys' in
'RawConfig', expected 'bindings' instead
```

The harness reads every example of the two pages C13 touched and finds no broken example.

## 6. The twelve ignored tests (none of them ran)

As `cargo test` printed them on HEAD. **None was executed**: the only `--ignored` run of the round
is the bench of section 4, with the exact command of `src/bench.rs:10`. The manual checks belong
to the owner and are reported as **not run**, never as passes.

| # | Ignored test | What the owner checks by hand |
|---|---|---|
| 1 | `platform::input::tests::the_menu_mask_key_is_inserted_into_the_input_stream` | run it with `--ignored` while Notepad has the focus: 2 of 2 records, nothing typed, no menu opens (M1) |
| 2 | `platform::desktop::tests::input_is_on_this_desktop_while_a_human_uses_it` | at the unlocked desktop: this desktop receives keyboard input |
| 3 | `platform::focus::tests::a_save_as_dialog_reads_as_a_dialog_with_a_focused_control` | within 5 s click into the File name box of a Save As dialog |
| 4 | `platform::foreground::tests::the_foreground_cache_names_the_focused_notepad` | within 5 s focus a Notepad window: the cache names notepad.exe |
| 5 | `core::executor::tests::the_win32_runner_opens_a_url` | the page opens in the default browser through the Win32Runner |
| 6 | `core::executor::tests::the_win32_runner_types_a_text` | within 3 s focus an empty Notepad: the whole phrase appears at once |
| 7 | `hook::ipc_server::tests::hold_the_daemon_pipe_name_for_a_manual_start` | hold the pipe for 60 s, start the release daemon, check it stops with "[FATAL] could not create the IPC pipe", press CapsLock and check it is not remapped |
| 8 | `system::registry::tests::live_registry_with_the_language_hotkey_not_assigned_has_no_combination` | set the input language hot key to (Not assigned) first, and restore it afterwards |
| 9 | `engine::scenarios::manual_checks::m1_scrolllock_then_ctrl_s_switches_the_layout` | in Notepad, ScrollLock then Ctrl+S within 500 ms switches the layout and opens no Save dialog |
| 10 | `engine::scenarios::manual_checks::m2_holding_scrolllock_and_typing_x_types_x` | holding ScrollLock and typing x types x and fires nothing |
| 11 | `engine::scenarios::manual_checks::m3_scrolllock_then_ctrl_shift_s_opens_save_as` | ScrollLock then Ctrl+Shift+S opens Notepad's Save As dialog |
| 12 | `bench::latency_bench` | **not a manual check**: the bench of section 4, counted apart and never a pass |

The owner's own checks M1-M8 of `impl.md` section 10 are the owner's too. M4 (KS-36's
app-level half: `PressKey("Up")` in an RDP or Hyper-V window, `PressKey("RAlt")` as AltGr) is
the one that matters most for this lane, because it is the only check that can see what the scan
code does in a consumer that is not Windows.

## 7. The acceptance criteria of roadmap item 3.1

The item's **Acceptance** list (`book/src/roadmap.md:709-719`) has three lines; the "What"
paragraph adds more claims. Every criterion is mapped to a named test or to a declared manual
check. Nothing is missing.

| Criterion | Test that pins it | Status |
|---|---|---|
| `rg "SendInput\(" src` finds one place | `platform::input::tests::the_input_module_is_the_only_injection_site` (ok) | **verified** |
| One module is the only place that calls `SendInput` | the same scan test, plus `the_module_imports_only_the_sentinel_and_the_counters` (ok) | **verified** |
| `wScan` comes from `MapVirtualKeyW(MAPVK_VK_TO_VSC_EX)` | `the_table_holds_the_scan_codes_of_the_layout_independent_keys`, `the_process_table_is_what_map_virtual_key_returns`, `the_scan_table_holds_one_raw_value_per_virtual_key`, `a_batch_built_with_the_zero_table_has_no_scan_code_and_no_flag`, `hook::main_thread::tests::every_key_record_carries_its_scan_code_and_the_extended_flag` (all ok) | **verified** |
| `KEYEVENTF_EXTENDEDKEY` is set for the arrows, Ins, Del, Home, End, PgUp, PgDn, RCtrl, RAlt, Win and Apps | the flag now follows Microsoft's documented list where the OS gives no prefix (D17), so the ten navigation keys carry the flag on this build too; pinned by `the_table_holds_the_scan_codes_of_the_layout_independent_keys` and `the_extended_key_index_agrees_with_the_documented_list` (both ok) | **verified** (this is what the fix round changed) |
| A record with no scan code carries no extended flag | `a_record_without_a_scan_code_never_carries_the_extended_flag` (ok) | **verified** |
| A Unicode stroke is the unit itself and carries no extended flag | `a_unicode_stroke_is_the_unit_itself_with_no_extended_flag` (ok) | **verified** |
| `(Left, [LAlt])` builds LAlt up, Left down (extended), Left up (extended), LAlt down, E8 down, E8 up | **not this lane**: the held-modifier half belongs to `p3-3.1-held-modifiers`. This lane delivers the other half - one batch of [E8 down, E8 up, Left down, Left up] - pinned by `carry_out_sends_the_mask_and_the_first_key_in_one_batch` (ok) | **out of scope (declared)** |
| `Alt+J -> PressKey("Left")` moves the cursor in Notepad | the owner's manual check M2 and the ignored test `the_menu_mask_key_is_inserted_into_the_input_stream`; neither was run | **manual, not verified** |
| In `Text`, `\n` becomes Enter and `\t` becomes Tab | `type_text_presses_enter_for_a_newline`, `text_strokes_presses_enter_and_tab_and_keeps_the_order_of_the_text`, `a_long_text_is_one_call_of_four_thousand_records`, `an_empty_text_records_nothing` (all ok) | **verified** |
| Every synthesized event carries the sentinel | `every_record_of_every_batch_kind_carries_the_sentinel` (ok) plus the injection-site scan | **verified** |
| A press is never split between two `SendInput` calls | `a_full_batch_takes_no_press` (ok), `a_decision_that_overflows_sends_the_whole_press_in_a_second_batch` (ok) | **verified** |
| A short batch is counted once per kind | `a_short_batch_bumps_the_counter_of_each_kind_it_carried` (ok) | **verified** |
| The watchdog's scans read code, not lines | `hook::watchdog::tests::the_watchdog_scans_read_their_ranges_through_the_code_reader` (ok) - a **text** pin, see F2 of section 9 | **verified as a text pin only** |

## 8. The round-1 findings, as far as a test can close them

| Round-1 finding | Status now | Evidence |
|---|---|---|
| **F1** - the watchdog's three scans are not pinned | **closed as stated, with a residual weakness** | C12's pin catches each of the three sites: M13, M14 and M15 each fail exactly one test, `the_watchdog_scans_read_their_ranges_through_the_code_reader`, with the message naming the site (`no_key_data_leaves_the_raw_input_read does not take its range from scan::fn_lines`, `the_watchdog_injects_no_input ...`, `the_buffered_read_answers_through_the_method_that_clears_its_buffer ...`). The residual: the pin checks that the text mentions `fn_lines(`, not that the range comes from it - the M12b bypass leaves the whole suite green (F2 of section 9) |
| **F3** - `push_mask` has no capacity guard of its own | **closed** | C11 added the guard (`if self.len + 2 > BATCH_CAPACITY { return false; }`); M10 removes it and the suite fails with `a_full_batch_takes_no_mask` (a panic, index out of bounds, exactly C11's red) |
| **F4** - the read-only table test pins this machine's measured values | **closed for the flag, with a documented residual** | The expectation for the extended flag is now Microsoft's documented list, not the machine's `0xE0` prefix, so a build that returns the prefixed values of Microsoft's table passes; the test says so in its own doc comment. The residual: the machine's low byte for the documented keys must still equal Microsoft's documented low byte, and a deviation is reported with the message "wScan is ..., Microsoft's table gives ..." |
| **F5** - the overflow path's termination rests on one line | **closed by documentation, not by a test** | The comment at `src/hook/keyboard_hook_callback.rs:345-346` names the dependency. The tester's own T4 shows the other side: with `batch.clear()` removed from `send_counted`, three tests fail and then the suite hangs (240 s timeout) - the loop `while !batch.push_press(vk) { send_counted(&mut batch); }` never ends |
| **F6** - two bench clauses whose control tree does not exist | **unchanged** | R9 and R16 need the control trees of the 2.3 and 2.5 lanes; see 4.4 |

Round-1 **F2** (the inverted assertion message in `main_thread.rs`) is **not fixed**: the
assertion at `src/hook/main_thread.rs:1092-1094` still reads
`down.dwFlags.0 & KEYEVENTF_EXTENDEDKEY.0 != 0` with the message "the Left key-down carries no
extended flag", and the RCtrl pair below it says the same. The assertion is right; the message
reads as the opposite. It is a Minor, and it is a text fix, not a behaviour fix.

## 9. The findings of this round

### F1. The OS-prefix disjunct of the rule of D17 is not pinned - RED

**What.** `src/platform/input.rs:244-249` reads
`if w_scan != 0 && (((raw >> 8) & 0xFF) == 0xE0 || EXTENDED.get(...))`. The mutation M9 removes the
OS-prefix disjunct and leaves only the documented list. Nothing fails: the whole suite reports
`test result: ok. 1101 passed; 0 failed; 12 ignored`, exit 0. The pack expected the table test and
`every_key_record_carries_its_scan_code_and_the_extended_flag` to fail; neither does.

**Why.** Measured, not guessed: on this build every `0xE0`-prefixed virtual key (26 of them) is
already on `EXTENDED_KEYS`, and the only list members the OS gives no prefix are the ten
navigation keys, which get the flag from the list disjunct. So the two disjuncts are
indistinguishable for every key this machine can produce, and the table test - whose
`expected_extended` column is Microsoft's list - cannot separate them either.

**Why it matters.** The mutation is not a no-op in general: it drops a disjunct that D17 names, and
it changes the answer on a keyboard or driver that sends a `0xE0`-prefixed scan code for a key
Microsoft's list does not name (the pack's open item FU-I7). A build of that shape would send
the navigation block without the extended flag, and every scan-code consumer would read the wrong
key.

**How it closes.** One test, and the tester has already written and run it in a scratch worktree:
a synthetic `ScanTable { raw }` with `raw[VK_A] = 0xE01E` asserts that the OS prefix alone gives
the flag for a key that is not on the list. Under M9 it fails (`the OS prefix gives the flag even
for a key off the list`), on HEAD it passes (`test result: ok. 1 passed; 0 failed; 0 ignored; 0
measured; 1113 filtered out`). The tester was not allowed to commit in this lane, so the test is
**not** in the repository; the scripts are `<lane>/tools/r2_m9proof.ps1` and
`<lane>/tools/r2_closing_on_head.ps1`.

**Who fixes it.** The developer, with that test (or an equivalent one), or the reviewer, by
accepting the gap in writing.

### F2. The C12 pin is a text check, not a behaviour check - Minor

**What.** The new test `the_watchdog_scans_read_their_ranges_through_the_code_reader` checks that
the body of each of the three watchdog scans mentions `fn_lines(`. The pack's own decoy (M12) was
caught, but by the pre-existing test `no_key_data_leaves_the_raw_input_read`, whose range logic
broke - not by the pin. The stronger variant M12b, which computes the same ranges correctly and
merely calls `fn_lines(` in passing, leaves **both** the pin and the whole library green:
`RESULT ok. 1 passed` for the pin, `RESULT ok. 1101 passed` for the suite.

**Why it matters.** The pin as written proves that the text mentions the helper, not that the
range comes from it. Round 1's F1 was exactly this gap one layer up; the fix round closed the
three call sites for the mutations the pack named, but the pin cannot catch a bypass that keeps
the helper call and changes where the range comes from.

**Who fixes it.** The developer, by making the pin assert the value of the range (for example that
the range equals the one `scan::fn_lines` returns) instead of the presence of the call.

### F3. The mask-retry loop of `carry_out` is unpinned - Minor, known

**What.** The mutation M11 replaces `while !batch.push_mask() { input::send_counted(&mut batch); }`
with `let _ = batch.push_mask();` and the whole suite stays green
(`test result: ok. 1101 passed; 0 failed; 12 ignored`). The pack says so in advance: "Failing
test: **none that this pack can name**". Every `carry_out` test pushes the mask into an empty
batch, so the capacity path is never exercised with a full batch.

**Why it matters.** The retry loop is what keeps the mask out of a batch that has no room; without
it the mask record is silently dropped. The consequence is a wrong key stream, not a crash.

**Who fixes it.** The developer, with a test that fills the batch first; or the reviewer, by
accepting the gap. It is the same shape as F1 one layer up, and the pack already names it.

### F4. Two bench clauses that name control trees this lane does not have - Observation

R9 (2.3 D14) compares against the 2.3 lane's own C11 tree and R16 (2.5 D13) has a provisional
clause against that lane's N tree. Neither tree exists here. The standing bounds are met with a
wide margin (R9 0.150 us against R12 + 2 us = 2.100 us; R16 1.450 us against R12 + 20 us =
20.100 us). Unchanged from round 1 (F6) and reported as evidence, not as a breach.

### F5. The inverted assertion message is still there - Minor

Round-1 F2: `src/hook/main_thread.rs:1092-1094` asserts
`down.dwFlags.0 & KEYEVENTF_EXTENDEDKEY.0 != 0` and the message reads "the Left key-down carries
no extended flag"; the RCtrl pair below says the same. The assertion is right (Left's record
carries the flag), the message reads as the opposite. Not fixed by the fix round. A text fix.

## 10. What was not run, and why

- **The daemon, `swch.exe`, any hook or raw-input installer, any `SendInput`, any input
  injection, any registry write, any system setting change**: prohibited by the safety rules and
  by the brief. Nothing of the kind happened. The only Win32 calls outside the test suite were the
  read-only ones inside the bench rows (`MapVirtualKeyW`, `SendMessageTimeoutW` to a message-only
  window of the test process).
- **The eleven manual ignored tests**: they need the live desktop, a real Notepad, an elevated
  daemon or a registry setting. They are listed in section 6 as the owner's checks. They are not
  passes.
- **`cargo test -- --ignored` and `--include-ignored`**: never used. The only `--ignored` run is
  the bench of section 4, exactly the command of `src/bench.rs:10`.
- **A `Tests:` commit**: the brief forbids commits in this lane, and the shared checkout was never
  written to. The closing test of F1 lives in the lane's scripts, not in the repository.
- **A second machine or a second build**: the test's dependence on this machine's
  `MapVirtualKeyW` values is discussed in F4 of section 8 and is the pack's open item 4.
- **The held-modifier half of roadmap item 3.1** (`p3-3.1-held-modifiers`) and the app-level
  half of KS-36 (RDP, VM, games, AltGr): not this lane, and not settleable without injection.

## 11. The worktrees and the cleanup

Seven worktrees were created under `C:/projects/tmp/ks-orch/p3-3.1-input-module/wt/`:

| Worktree | Commit | Used for |
|---|---|---|
| `wt/head` | dfaf7b5 | the gate of section 1 and the RON harness |
| `wt/mut` | dfaf7b5 | the mutation sweep of section 3 (M1-M16, T1-T4, M12b) |
| `wt/c10` | d38260a | the C10 red-first replay of section 2.1 |
| `wt/c11` | 52ba547 | the C11 red-first replay of section 2.2 |
| `wt/c12` | 3edcd0f | the C12 red-first replay of section 2.3 |
| `wt/bench-p` | 1130882 | the bench on P |
| `wt/bench-h` | dfaf7b5 | the bench on H |

Before the removal the state was: `head`, `mut`, `bench-p`, `bench-h` clean; `c10`, `c11`, `c12`
dirty with the transplanted test code (`M src/hook/main_thread.rs`, `M src/platform/input.rs`,
`M src/hook/watchdog/mod.rs`). Those three were cleaned with `git checkout -- .` first (the
transplanted copy of the C12 file is kept at `<lane>/logs/r2-c12-transplanted.rs`, and the
transplant scripts are under `<lane>/tools/`), so that the removal needed no force.

```
=== git worktree remove (no --force) ===
head    -> exit 0
mut     -> exit 0
c10     -> exit 0
c11     -> exit 0
c12     -> exit 0
bench-p -> exit 0
bench-h -> exit 0
=== git worktree prune ===
prune exit 0
=== AFTER: git worktree list ===
C:/projects/switch-rs dfaf7b5 [fix/input-module]
```

The scratch target directories `<lane>/target-wt2`, `<lane>/cfgcheck-r2-target` and
`<lane>/cfgcheck-r2` were deleted (`exists now: False` for each), and the empty `<lane>/wt`
folder was removed. One worktree was created a second time afterwards: `wt/mut` was re-cut at
dfaf7b5 to re-run the corrected M7 mutation with its output on disk
(`<lane>/logs/r2-m7-rerun.log`), and it was removed the same way (`git worktree remove` without
`--force`, exit 0, then `git worktree prune`, exit 0); the target directory was deleted again. The lane folder keeps only the reports, the logs, the bench outputs, the
book build (`book-tester2`) and the tester's scripts under `tools/`. The folders `book-tester`,
`cfgcheck` and `cfgcheck-target` are round 1's leftovers and were left untouched.

The final state of the shared checkout:

```
=== git status --short ===
(empty)
=== rev-parse HEAD ===
dfaf7b5178827b2dcc3a79928ac3614e13b53526
=== branch ===
fix/input-module
=== worktree list ===
C:/projects/switch-rs dfaf7b5 [fix/input-module]
=== stash list ===
(empty)
```

The tester changed nothing in the shared tree.

## 12. The verdict

**RED.** The gate is green (lib 1101 passed / 0 failed / 12 ignored, ipc 7 passed / 0 failed /
0 ignored, fmt, check, clippy, release build and mdbook all exit 0), all three red-firsts of the
fix round replay red on their parents for the reason the developer declared and are green on
HEAD, the D16 bench bound is met with a margin of 0.100 us (0.000 <= 0.100 + 0.000), the book
builds and the RON harness reproduces the developer's claim about the fifteen examples exactly.

The reason for the RED is the mutation sweep: **18 of the 20 mutations are caught, 2 are not**.

1. **M9** - the OS-prefix disjunct of the rule of D17 can be removed and the whole suite stays
   green (F1). The pack expected this mutation to fail two named tests; it fails none. A closing
   test exists and is proven, but the brief forbids the tester from committing it.
2. **M11** - the mask-retry loop of `carry_out` can be removed and the whole suite stays green
   (F3). The pack names this gap in advance.

On top of that, the C12 pin that closes round 1's F1 is a presence check: a functionally
equivalent bypass (M12b) leaves the whole suite green (F2). One uncaught mutation outweighs a
green gate, and there are two.

**What is solid.** The product behaviour of the fix round is verified: the extended flag follows
Microsoft's documented list where the OS gives no prefix (the pack's M1-M8, M10, M13-M16 and
the tester's T1-T4 all fail as they must), `push_mask` refuses a batch that has no room, the
watchdog's three scans are pinned to the code reader for every mutation the pack named, the
hook path pays no measurable latency (D16 met, no row breaches its rule), and every published
RON example of the pages the fix round touched loads.

**What is not.** The rule of D17 is pinned only in its second half; the first half (the OS
prefix) is unpinned, and the mask-retry loop is unpinned.

TEST DONE