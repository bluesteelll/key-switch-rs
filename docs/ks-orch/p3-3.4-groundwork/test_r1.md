# Tester: p3-3.4-groundwork / roadmap item 3.4 (lane HEAD `d692b65` + tester commit `cfd2c5e` vs parent `51ad7d8`)

Verdict: **GREEN**

Lane: Phase 3, lane 2 of roadmap item 3.4 (`Core consolidation`). Branch `refactor/core-groundwork`.
Lane HEAD examined: `d692b651a7b654c5fe15ef2942600b0a9174be6e` (twelve commits C1-C12).
Parent / base: `master` = `origin/master` = `51ad7d86cc5f17d53909a2f34613b2612d47338b` (both unchanged by this lane and by me).
One commit of my own on top: `cfd2c5e` `Tests: main thread: cover the Busy and NoAnswer error paths` (test code only).

Everything below was run by me on this machine. No daemon, no `swch`, no hook, no `SendInput`, no registry write.
Every ignored test was left alone; the only ignored test I ran is the bench, exactly as `impl.md` section 8 gives it.

## 1. The three gates on HEAD

Run in `C:\projects\switch-rs` at `d692b65` (the lane HEAD), then again at `cfd2c5e` (with my `Tests:` commit).

| Gate | `d692b65` (lane HEAD) | `cfd2c5e` (with my `Tests:` commit) |
|---|---|---|
| `cargo fmt --check` | exit 0 | exit 0 |
| `cargo clippy --all-targets --locked -- -D warnings` | exit 0, no warning | exit 0, no warning |
| `cargo test --locked --no-fail-fast` | lib: **1048 running, 1039 passed, 0 failed, 9 ignored**; `swch` bin: 0 tests; `tests/ipc_roundtrip.rs`: **7 running, 7 passed, 0 failed**; doc-tests: 0 | lib: **1050 running, 1041 passed, 0 failed, 9 ignored**; `tests/ipc_roundtrip.rs`: 7 passed |
| `cargo build --release --locked` | exit 0 | exit 0 |

Quoted from the run at `d692b65` (`gate-test-head.log`):

```
running 1048 tests
test result: ok. 1039 passed; 0 failed; 9 ignored; 0 measured; 0 filtered out; finished in 10.83s
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
running 7 tests
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.01s
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

The `running 0 tests` lines are the `swch` binary and the doc-tests, not a filtered-away suite.

### Clippy freshness

The first clippy run said `Finished in 0.14s`, which is a stale-fingerprint smell. I touched every source file the lane
changed (`git diff --name-only 51ad7d8..d692b65 -- src/*`) and re-ran: `Checking key-switch-rs` then
`Finished \`dev\` profile in 1.56s`, exit 0. The later runs in this report each re-check the crate after an edit
(`Checking key-switch-rs ... Finished in 2.28s`, exit 0).

### No test was weakened, deleted or newly ignored

- `git diff 51ad7d8..d692b65 -- src` contains **no** `-` line with `#[ignore]` and **no** `-` line with `#[test]`.
- The lib test count went from **1021 running** on the parent to **1048 running** on HEAD: +27, exactly the number of
  `+ #[test]` lines in the diff (the two `code_of` unit tests were replaced by the `code_lines` ones, so the net is 27).
- The parent baseline I measured myself in a scratch worktree: `running 1021 tests`, `1012 passed; 0 failed; 9 ignored`.
  (The brief's "1012 lib tests" is the *passed* count of 1021 running tests, 9 of them ignored.)
- The ignored set is unchanged: 9 ignored on the parent and 9 ignored on HEAD, the same nine pre-existing ones
  (`src/bench.rs`, `src/core/executor/mod.rs` x2, `src/hook/ipc_server.rs`, `src/hook/keyboard_hook_callback.rs`,
  `src/platform/desktop.rs`, `src/platform/focus.rs`, `src/platform/foreground.rs`, `src/system/registry.rs`).
  The lane adds none.

## 2. Red-first replay

Every mutation of the ledger in `impl.md` section 2 was re-applied by me, on the tree the ledger names, in a scratch
worktree under the lane folder with its own `CARGO_TARGET_DIR`. The text in the *message* column is the real text I saw.

| # | Mutation | Tree | Observed | Reproduced |
|---|---|---|---|---|
| C1 | the four planted installer calls, on HEAD | `d692b65` | see section 3 | yes, 4 of 4 |
| C1 | the four planted installer calls, on the parent | `51ad7d8` | see section 3 | two red, two already-red/panicking |
| C2 | the three scans (no plant: the parent is the tree) | `51ad8d` with the three scans transplanted | `2 waits outside the message loop and the watchdog:` / `src/platform/message_loop.rs names the wait 0 times, not once`; `src/hook/main_thread.rs waits once through the helper: []`; `MainThread::run waits or sleeps of its own: ["                MsgWaitForMultipleObjectsEx("]` | yes, 3 of 3 |
| C3 | M-FLAG: the wait flag set to `MSG_WAIT_FOR_MULTIPLE_OBJECTS_EX_FLAGS(0)` | `9939b56` | `the WM_CLOSE posted behind a WAKE was not dispatched within 1 s` | yes |
| C4 | the new `send`/`answer` API (compile red) | `51ad8d` with HEAD's three one-line bodies | `error[E0599]: no method named \`send\` found for reference \`&main_thread::MainThreadHandle\`` and `error[E0599]: no associated function or constant named \`answer\` found for struct \`main_thread::MainThreadHandle\`` | yes (E0599, as `impl.md` deviation 2 says) |
| C6 | the count assertion, no plant (the tree still has 64 seeds) | `99020e7` | `the press-symmetry properties run 1152 scripts; roadmap item 3.4 asks for at least 10000` | yes |
| C7 | none | `f2f2e0d` | the same test green | yes |
| C8 | P1: a Hold left to its timer also fires at the key-up | `f8705d0` | `scenario: up RShift at +3259 ms: Text(<12 chars>) fired for press 0x00A1/4, which still waits in the engine after the step; a press fires at most one of its Tap, Hold and DoubleTap (KS-25)` | yes, text and values |
| C8 | P2: the Tap that waits for its DoubleTap window also fires at the key-up | `f8705d0` | `scenario: up CapsLock at +199 ms: 1 gesture fires but only 0 presses were resolved in this step; a press fires at most one of its Tap, Hold and DoubleTap (KS-25)` | yes, text and values |
| C8 | P3: the key-up's fire is extended twice | `f8705d0` | `scenario: up CapsLock at +1898 ms: press 0x0014/5 already fired Text(<12 chars>); Text(<12 chars>) fired for it again; a press fires at most one of its Tap, Hold and DoubleTap (KS-25)` | yes, text and values (`vk = 0x0014`, press `5`, marker `Text(<12 chars>)`) |
| C8 | M-REP: `if !was_repeat` becomes `if true`, so a repeat arms a gesture | `f8705d0` | `scenario: advance 1000 ms to +1649 ms: fired [PressKey(VIRTUAL_KEY(160))] from a timer armed on an auto-repeat; only [PressKey(VIRTUAL_KEY(37))] may fire on one` | yes, text and values |
| C9 | X4: the `mark_repeat_suppressed` call dropped | `ea85ffb` | `scenario: up LShift at +0 ms: Windows got a lone key-up of LShift` | yes |
| C10 | five names planted in `KeyState::new` | `13b0aa0` | `src/engine/keys.rs:90: names Mutex` / `names RwLock` / `names thread::` / `names log::` / `names Instant::now` / `names unsafe` | yes, all six (the scan's list has six tokens; `impl.md` reports five) |
| C11 | M-TICK: the deadline rounded up to the next 15.625 ms tick | `f974ed7` | pure test: `left: Some(Instant { t: ... })` / `right: Some(Instant { t: ... })`; real-clock test: `no attempt had every median below 5ms:` with `Delay(5) ended 10.6504ms late in the median`, `Delay(20) 11.1437ms`, `Delay(50) 12.4701ms` | yes, both tests, same magnitudes as the ledger |
| C12 | the new `HookGuard` API (compile red) | `d692b65` with the guard's definition removed | `error[E0433]: cannot find type \`HookGuard\` in this scope` at `src/core/app.rs:251:25`, `:510:26`, `:534:29`, `:581:26`, then `could not compile key-switch-rs (lib test) due to 4 previous errors; 1 warning emitted` | yes, the same four sites |

No red in the ledger failed to reproduce. Nothing was adjusted to make a red come out.

All worktrees were removed afterwards; `git worktree list` now shows only:

```
C:/projects/switch-rs cfd2c5e [refactor/core-groundwork]
```

## 3. C1's five planted cases: the parent against HEAD

The plant is a call to `windows::Win32::UI::WindowsAndMessaging::SetWindowsHookExW` in `src/data/vk_name.rs` (or in a nested file under `tests/`). The scan under test is `hook::installer::tests::the_hook_installers_are_compiled_out_of_the_tests` (`src/hook/installer.rs:510`).

| Planted call | Parent `51ad7d8` | HEAD `d692b65` |
|---|---|---|
| after a `"` character literal | **green**: the call is missed | **red** at `src/data/vk_name.rs:332` |
| on the closing line of a string that spans two lines | **green**: the call is missed | **red** at `src/data/vk_name.rs:333` |
| after a block comment on the same line | **red already** at `src/data/vk_name.rs:332` | **red** at `src/data/vk_name.rs:332` |
| inside a block comment | **red** at `src/data/vk_name.rs:332` (a false positive) | **green** |
| in `tests/ks_plant/nested.rs` | **panics**, not a report | **red**, under `integration tests that reach a hook:` |

HEAD, all four file plants at once, the real text:

```
thread 'hook::installer::tests::the_hook_installers_are_compiled_out_of_the_tests' panicked at src\hook\installer.rs:576:9:
3 installer calls a test build compiles:
  src/data/vk_name.rs:332: let _ = ('"', windows::Win32::UI::WindowsAndMessaging::SetWindowsHookExW);
  src/data/vk_name.rs:334: second"; let _ = windows::Win32::UI::WindowsAndMessaging::SetWindowsHookExW;
  src/data/vk_name.rs:335: /* a block comment */ let _ = windows::Win32::UI::WindowsAndMessaging::SetWindowsHookExW;
integration tests that reach a hook:
  ...\wt-head\tests\ks_plant\nested.rs:4: let _ = windows::Win32::UI::WindowsAndMessaging::SetWindowsHookExW;
```

The parent with the nested file, the real text:

```
thread 'hook::installer::tests::the_hook_installers_are_compiled_out_of_the_tests' panicked at src\hook\installer.rs:541:55:
read an integration test: Os { code: 5, kind: PermissionDenied, message: "Access is denied." }
```
## 4. The two deviations that matter most

### 4.1 C1: the cut's prediction for the parent is wrong, and the developer says so

**Confirmed.** The cut predicts all four planted calls stay green on the parent. They do not:

- the *after a block comment* case is **already red on the parent** (the parent's `code_of` keeps block-comment text as code, so it never misses a call that follows a comment; its defect runs the other way - a call *inside* a comment is a false red on the parent and green on HEAD),
- the *nested `tests/` file* case makes the **parent panic** instead of reporting (the parent's flat `read_dir(tests)` hands the directory entry to `read_to_string`, which fails with `PermissionDenied`).

I reproduced both on the parent myself. The developer's report is honest about this and states the observation instead of the cut's prediction. **This is not a defect of the lane.** It does mean that a parent-replay of C1 alone does not prove the lexer fix: the discriminating evidence is the pair (*after a block comment* red on the parent, *inside a block comment* green on HEAD), and I have it.

### 4.2 C12: the ordering test's `Recorder` reports counts, not a call count

**The ordering proof still holds.** The `Recorder` of `core::app::tests::the_guard_removes_the_hooks_before_the_later_guards_drop` (`src/core/app.rs:604`) reports `FakeInstaller::keyboard_counts()` (`src/hook/installer.rs:270`), which is *how many keyboard hooks were installed after each keyboard call since the last take* - not a call count.

I read the fake and then proved the claim with a mutation, because a reading is not evidence:

```
=== the ordering test with the guard declared FIRST (it must fail) ===
running 1 test
thread 'core::app::tests::the_guard_removes_the_hooks_before_the_later_guards_drop' panicked at src\core\app.rs:627:13:
  left: []
 right: [0]
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1049 filtered out; finished in 0.00s
=== the same test on the clean tree (it must pass) ===
running 1 test
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1049 filtered out; finished in 0.00s
```

The argument in one line: the guard is declared last, so it drops first; its unhook pushes a count of `0` (the keyboard hook is gone) into `keyboard_counts`; the recorders then read `[0]`. Were the guard declared before the recorders, they would drop first and read an **empty** vector, and the assertion `counts == &[0]` would fail with `[]` against `[0]` - exactly what the mutation produced. So the assertion is a genuine differential on the declaration order, and the value `0` (not `1`) also proves the unhook removed the keyboard hook rather than merely being recorded.

The exact call sequence is asserted by a different test, `a_dropped_guard_removes_the_hooks_through_its_installer` (`src/core/app.rs:544`), which uses `take_calls()` and expects `[Call::RemoveWinEvent(3), Call::RemoveWinEvent(2), Call::RemoveKeyboard(1)]`. The two tests together cover what the deviation worried about. **Not a defect.**

## 5. My own mutations

Each mutation was applied to a scratch worktree at HEAD, named with the test that must catch it *before* the run, and reverted afterwards (`git diff --exit-code`, clean).

| # | Site | Mutation | Must be caught by | Result |
|---|---|---|---|---|
| MT1 | `src/core/app.rs:93`, `HookGuard::disarm` | the `self.armed = false;` is dropped, so a disarmed guard still removes the hooks | `core::app::tests::a_disarmed_guard_removes_nothing` | **caught** (panic at `src/core/app.rs:579`) |
| MT2 | `src/engine/properties.rs:108` | `SYMMETRY_SEEDS` 556 -> 64 | `engine::properties::the_press_symmetry_properties_run_at_least_ten_thousand_scripts` | **caught** (`the press-symmetry properties run 1152 scripts; roadmap item 3.4 asks for at least 10000`) |
| MT3 | `src/platform/message_loop.rs:53`, `pump` | the wake message is not removed (`PEEK_MESSAGE_REMOVE_TYPE(0)`) | `core::executor::tests::a_close_posted_behind_a_wake_is_dispatched_without_more_input` | **caught** (`the WM_CLOSE posted behind a WAKE was not dispatched within 1 s`) |
| MT4 | `src/hook/main_thread.rs:634`, `send` | a full queue maps to `ShuttingDown` instead of `Busy` | `hook::main_thread::tests::a_request_to_a_full_queue_is_busy` (mine) | **caught** (`left: Some(ShuttingDown)`, `right: Some(Busy)`) |
| MT5 | `src/hook/main_thread.rs:647`, `answer` | a timeout maps to `ShuttingDown` instead of `NoAnswer` | `hook::main_thread::tests::a_request_that_nobody_answers_times_out` (mine) | **caught** (`left: Err(ShuttingDown)`, `right: Err(NoAnswer)`) |
| MT6 | `src/hook/main_thread.rs`, `MainThread::run` | a planted `std::thread::sleep(Duration::from_millis(1));` | `hook::main_thread::tests::the_main_loop_waits_once_and_never_sleeps` | **caught** (`MainThread::run waits or sleeps of its own: [...]`) |
| MT7 | `src/hook/main_thread.rs`, `MainThread::run` | a second `message_loop::wait(` | `the_main_loop_waits_once_and_never_sleeps` and `platform::message_loop::tests::both_loops_wait_for_all_input_including_queued_input` | **caught** by both (`MainThread::run waits once: [...]` and `src/hook/main_thread.rs waits once through the helper: [...]`) |
| MT8 | `src/hook/main_thread.rs:805` | the E5 fresh stretch uses the wrong clock (`awake_since = tick_count();` instead of `awake_since = now;`) | `hook::main_thread::tests::a_long_stretch_sends_the_main_loop_back_to_the_drain_before_the_wait` | **caught** (`left: [... "awake_since = tick_count();" ...]`, `right: [... "awake_since = now;" ...]`) |
| MT9 | `src/core/executor/mod.rs:778`, `wait_for_work` | a planted `std::thread::sleep(Duration::from_millis(1));` | `core::executor::tests::macros_never_sleep_or_block_in_a_wait` | **caught** (`sleeps or blocking waits: src/core/executor/mod.rs:778: ...`) |
| MT10 | `src/core/app.rs`, `the_guard_removes_the_hooks_before_the_later_guards_drop` | the guard is declared **before** the two recorders | the same test | **caught** (`left: []`, `right: [0]`) |

Ten mutations, ten caught. No mutation went uncaught.
## 6. M-B2: 20 consecutive runs of the delay test on HEAD

`cargo test --locked --lib core::executor::tests::a_delay_ends_within_a_few_ms_of_its_deadline -- --exact`, on `d692b65`, one after the other, in the main checkout:

```
run  1: running 1 test | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1047 filtered out; finished in 1.02s
run  2: running 1 test | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1047 filtered out; finished in 1.02s
run  3: running 1 test | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1047 filtered out; finished in 1.02s
run  4: running 1 test | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1047 filtered out; finished in 1.02s
run  5: running 1 test | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1047 filtered out; finished in 1.02s
run  6: running 1 test | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1047 filtered out; finished in 1.02s
run  7: running 1 test | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1047 filtered out; finished in 1.02s
run  8: running 1 test | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1047 filtered out; finished in 1.02s
run  9: running 1 test | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1047 filtered out; finished in 1.02s
run 10: running 1 test | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1047 filtered out; finished in 1.02s
run 11: running 1 test | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1047 filtered out; finished in 1.02s
run 12: running 1 test | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1047 filtered out; finished in 1.02s
run 13: running 1 test | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1047 filtered out; finished in 1.02s
run 14: running 1 test | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1047 filtered out; finished in 1.02s
run 15: running 1 test | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1047 filtered out; finished in 1.02s
run 16: running 1 test | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1047 filtered out; finished in 1.02s
run 17: running 1 test | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1047 filtered out; finished in 1.02s
run 18: running 1 test | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1047 filtered out; finished in 1.02s
run 19: running 1 test | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1047 filtered out; finished in 1.02s
run 20: running 1 test | test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1047 filtered out; finished in 1.02s
```

20 of 20 green, each run running exactly one test.

## 7. M-B3: the book as a link check

`mdbook build book -d C:\projects\tmp\ks-orch\p3-3.4-groundwork\book` -> exit 0, `INFO HTML book written to ...\p3-3.4-groundwork\book`. The only warning is the pre-existing `mdbook-mermaid preprocessor was built against version 0.5.0 of mdbook, but we're being called from version 0.5.4`, which is not the lane's. The lane edits no book page (`git diff --stat 51ad7d8..d692b65 -- book` is empty), so this is a regression check only, and it passes.

## 8. M-B1: the bench (counted apart, never a pass)

`[[bin]] test = false` is in `Cargo.toml` for the daemon, as the brief requires; the only ignored test I ran is

```
$env:KS_BENCH_OUT='<orch>/p3-3.4-groundwork/bench-<side>.md'; $env:KS_BENCH_LABEL='<run>'
cargo test --release --locked --lib bench::latency_bench -- --ignored --exact --test-threads=1
```

Three runs on P (`51ad7d8`) and three on H (`d692b65`) in one session, interleaved (P1, H1, P2, H2, P3, H3),
plus one further run per side with `KS_BENCH_LOAD=1` for R8 (PL, HL). Each side ran in its own worktree with its
own release target dir. The raw tables are `bench-parent.md` and `bench-head.md` in this folder.

`p50` is the median of the three runs' p50s; `p99` is the largest of the three runs' p99s, as the rules ask.
All times are microseconds.

| Row | P p50 | H p50 | P p99 | H p99 | Rule | Verdict |
|---|---|---|---|---|---|---|
| R7 | 11.7 | 11.3 | 142.8 | 133.2 | H p50 <= P p50 + 20; H p99 <= 1.5 x P p99 + 50 | **pass** (11.3 <= 31.7; 133.2 <= 264.2) |
| R8/normal (PL, HL) | 13.1 | 14.2 | 317.4 | 259.3 | as R7 | **pass** (14.2 <= 33.1; 259.3 <= 526.1) |
| R8/highest (PL, HL) | 12.5 | 14.1 | 234.9 | 190.3 | as R7 | **pass** (14.1 <= 32.5; 190.3 <= 402.4) |
| R8/normal-rt (PL, HL) | 20.2 | 23.1 | 359.7 | 296.9 | as R7 | **pass** (23.1 <= 40.2; 296.9 <= 589.6) |
| R8/highest-rt (PL, HL) | 20.2 | 23.6 | 292.6 | 244.6 | as R7 | **pass** (23.6 <= 40.2; 244.6 <= 488.9) |
| R13 | 11.7 | 11.7 | 99.8 | 68.1 | H R13 p50 <= H R7 p50 + 20 | **pass** (11.7 <= 31.3) |
| R14 | 0.8 | 0.4 | 14.0 | 5.5 | H R14 p50 <= H R14c p50 + 300 ns | **pass** (0.4 <= 0.6) |
| R14c | 0.8 | 0.3 | 14.0 | 3.9 | the reference of R14 | reference |
| R15 | 3.2 | 2.5 | 56.6 | 31.4 | evidence only | evidence, no regression |
| R12 | 0.1 | 0.1 | 0.2 | 0.3 | reported, no regression against P | **pass** (p50 equal) |
| R16 | 1.8 | 1.6 | 8.8 | 7.5 | H R16 p50 <= H R12 p50 + 20 (R12 in the same run) | **pass** (1.6 <= 20.1) |
| R11 (witness) | 0.6 | 0.6 | 1.5 | 1.3 | the witness term, reported, unchanged; 5.4 us | **pass** (0.6 = 0.6, well under 5.4) |
| R19 | 0.3 | 0.3 | 0.6 | 0.7 | p99 <= 100 us on H; p50 against this lane's parent | **pass** |
| R19b | 0.5 | 0.4 | 1.2 | 1.0 | as R19 | **pass** |
| R19c | 0.4 | 0.4 | 0.9 | 0.8 | as R19 | **pass** |
| R19e | 0.157 | 0.139 | 0.285 | 0.273 | as R19 | **pass** |
| R19w | 0.3 | 0.5 | 1.4 | 1.5 | as R19 | **pass**; **status MEASURED**, see below |

**R19w status, explicitly.** The row's own text starts with `NOT MEASURED` when the foreground window has no title,
and then the row is excluded from every gate. In all eight runs (P1-P3, PL, H1-H3, HL) the row's text is the plain
`keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions`, so the title path **was**
exercised and the row is **MEASURED**. It is therefore inside the gates above, not excluded from them.

**Every other row: no regression.**

| Row | P p50 | H p50 | P p99 | H p99 | note |
|---|---|---|---|---|---|
| R1 | 0.1 | 0.1 | 0.2 | 0.2 | at the 0.1 us timer floor |
| R2 | 0.1 | 0.1 | 0.3 | 0.2 | |
| R3 | 0.1 | 0.1 | 0.1 | 0.1 | |
| R4 | 0.2 | 0.2 | 0.9 | 1.2 | the row the R19 family's p50 is measured against |
| R5 | 0.2 | 0.2 | 1.8 | 2.6 | |
| R6/5 | 222.9 | 225.1 | 960.8 | 711.7 | lateness row; the three P runs spread 193-249, the three H runs 164-288 |
| R6/20 | 372.2 | 403.8 | 647.5 | 700.0 | lateness row; P runs 328.8/372.2/458.6, H runs 274.8/403.8/447.9 - the ranges overlap |
| R6/50 | 398.2 | 336.2 | 558.5 | 735.8 | improved |
| R6/200 | 257.4 | 202.5 | 555.0 | 551.3 | improved |
| R9 | 0.1 | 0.1 | 0.2 | 0.3 | |
| R10 | 0.2 | 0.3 | 0.4 | 0.5 | one timer tick on a 0.1 us floor |
| R12m | 0.6 | 0.6 | 14.5 | 13.9 | |
| R12m2 | 1.0 | 1.0 | 22.1 | 13.9 | |
| R17a | 0.44 | 0.467 | 1.519 | 1.334 | |
| R17c | 0.009 | 0.009 | 0.014 | 0.015 | the bench's own bound p50 <= 1.0 us: **pass** |
| R17f | 0.002 | 0.002 | 0.004 | 0.004 | |
| R17g | 0.318 | 0.308 | 1.268 | 0.890 | the bench's own bound p50 <= 5.0 us: **pass** |
| R17p | 1.0 | 1.0 | 2.1 | 3.7 | |
| R17t | 0.001 | 0.001 | 0.001 | 0.001 | |
| R18 | 3.7 | 3.4 | 30.4 | 14.7 | improved |
| R27 | 3.3 | 3.4 | 23.7 | 42.8 | evidence |
| R27l | 3.4 | 3.0 | 45.0 | 41.6 | evidence |
| R28 | 2.5 | 2.6 | 43.1 | 41.7 | the bench's own bound p50 <= R27's p50 + 1.0 us and <= 20 us: **pass** (2.6 <= 4.4) |

**Machine load.** I ran the eight bench runs alone: no build, no other cargo and no other test of mine was running
(the replay worktrees were built and removed before the bench started). The run-to-run spread on the noisy rows is
visible above (R7 p99 from 40.4 to 142.8 across the three H runs; R6/20 p50 from 274.8 to 447.9). The two rows whose
medians moved most, R6/20 (+31.6 us) and R19w (+0.2 us), are inside that spread; R19w's three H runs read 0.5, 0.3
and 0.6 against the parent's 0.3, 0.3 and 0.6, at the 0.1 us timer floor. No gated row came near its bound.

**Verdict of M-B1: within the rules. No row breaches.**
## 9. Acceptance mapping

Every bullet of `spec.md`'s Acceptance list (`spec.md:72-96`), in the order of the spec.

| # | Acceptance bullet | Evidence | Status |
|---|---|---|---|
| A1 | outside tests `MsgWaitForMultipleObjectsEx(` occurs only in `src/platform/message_loop.rs` and `src/hook/watchdog/mod.rs`; the rewritten executor and `MainThread::run` shape scans still fail on a planted sleep, a second wait and a broken E5 order | `platform::message_loop::tests::only_the_message_loop_and_the_watchdog_wait` `src/platform/message_loop.rs:83` (red on the parent: `2 waits outside the message loop and the watchdog:`), `both_loops_wait_for_all_input_including_queued_input` `src/platform/message_loop.rs:125` (red on the parent), `hook::main_thread::tests::the_main_loop_waits_once_and_never_sleeps` `src/hook/main_thread.rs:2138` (red under the planted sleep MT6 and the second wait MT7), `core::executor::tests::macros_never_sleep_or_block_in_a_wait` `src/core/executor/mod.rs:2081` (red under the planted sleep MT9), `the_main_loop_checks_its_awake_stretch_before_every_wait` `src/hook/main_thread.rs:2075` and `a_long_stretch_sends_the_main_loop_back_to_the_drain_before_the_wait` `src/hook/main_thread.rs:2104` (the latter red under the broken E5 order MT8) | **verified** |
| A2 | a message posted behind a `WAKE` on the executor thread is dispatched without more input; red with the flag removed; the main loop's twin stays green | `core::executor::tests::a_close_posted_behind_a_wake_is_dispatched_without_more_input` `src/core/executor/mod.rs:839` - green on HEAD, red with M-FLAG (`the WM_CLOSE posted behind a WAKE was not dispatched within 1 s`); `hook::main_thread::tests::a_message_posted_behind_a_wake_is_dispatched_without_more_input` `src/hook/main_thread.rs:1338` stayed green under M-FLAG | **verified** |
| A3 | the `set_enabled`, `reload` and `request_reinstall` tests stay green, and each error path (NoAnswer, Busy, ShuttingDown) keeps its test | the three handle tests stay green; `ShuttingDown`: `a_switch_request_to_an_ended_main_thread_fails_at_once` `src/hook/main_thread.rs:2170` and `a_reinstall_request_to_an_ended_main_thread_fails_at_once` `src/hook/main_thread.rs:2270`. **NoAnswer and Busy had no test on the parent and none on the lane HEAD** - the cut's claim that the tests around `main_thread.rs:2182`, `:2219` and `:2282` cover the three error paths is wrong (all three assert `ShuttingDown`). **Gap closed by my `Tests:` commit** `cfd2c5e`: `a_request_to_a_full_queue_is_busy` and `a_request_that_nobody_answers_times_out`, both proved able to fail (MT4, MT5) | **verified after the gap was closed** |
| A4 | non-comment, non-test lines of `src/engine/*.rs` name no `Mutex`, `RwLock`, `thread::`, `unsafe` (the `forbid` attribute allowed), `log::` or `Instant::now`; red when one is planted | `engine::tests::the_decision_core_names_no_lock_thread_unsafe_log_or_clock` `src/engine/mod.rs:2105`; red on all six planted names at `src/engine/keys.rs:90` (`names Mutex`, `names RwLock`, `names thread::`, `names log::`, `names Instant::now`, `names unsafe`) | **verified** |
| A5 | the installer scan is red on a call planted after a `'`"'` character literal, after a string that spans several lines and after a block comment, and on a call in a nested `tests/` file | `hook::installer::tests::the_hook_installers_are_compiled_out_of_the_tests` `src/hook/installer.rs:510`; the lexer `scan::code_lines` `src/scan.rs:118` and the recursive reader `scan::integration_sources` `src/scan.rs:41`. Section 3: all four red on HEAD, two of them already red on the parent, the nested one a panic there | **verified** |
| A6 | the symmetry properties run >= 10,000 scripts; the timer-fire check is red under a planted double fire; the D10 case is red with D10 reverted; the `engine::properties` run time is stated | `engine::properties::the_press_symmetry_properties_run_at_least_ten_thousand_scripts` `src/engine/properties.rs:815` (red at 64 seeds with `the press-symmetry properties run 1152 scripts; roadmap item 3.4 asks for at least 10000`, green at 556); the double fire: P1, P2 and P3 all red in `engine::properties::each_press_fires_at_most_one_of_its_gestures` `src/engine/properties.rs:599`; the D10 case: X4 red in `engine::properties::a_swallowed_repeat_with_no_record_keeps_its_key_up_from_windows` `src/engine/properties.rs:779`; the run time: `impl.md` section 3 states 14 tests in 20.02 s on HEAD and 7 tests in 4.37 s on the parent - I measured 14 tests in **16.85 s** on HEAD (dev profile, `--test-threads=1`), inside the cut's 30 s stop rule | **verified** |
| A7 | the delay test passes 20 runs in a row on HEAD (runs listed in `test_r1.md`) and still fails on a planted wait on the system tick | section 6 (20 of 20 green); M-TICK on the C11 tree: both `a_delay_ends_within_a_few_ms_of_its_deadline` `src/core/executor/mod.rs:1107` and `a_delay_plan_arms_the_timer_for_its_deadline` `src/core/executor/mod.rs:1143` go red | **verified** |
| A8 | with a panic injected into the main run through a test seam, the uninstall is recorded before the executor's and the watchdog's stops; if the cut finds no seam, a review check plus a manual stub | `core::app::tests::the_guard_removes_the_hooks_before_the_later_guards_drop` `src/core/app.rs:604` (the ordering proof, section 4.2), `the_guard_is_declared_after_what_it_must_precede` `src/core/app.rs:637` (the review check the cut asks for: the guard is the first statement after `hook.install()?`), `a_dropped_guard_removes_the_hooks_through_its_installer` `src/core/app.rs:544`, `a_disarmed_guard_removes_nothing` `src/core/app.rs:568`. The lane ships the review check and **no** `#[ignore = "manual: ..."]` stub; the cut rules the panic seam inexpressible without touching the hook path, and the automated evidence above carries the bullet. The lane's test drops the guard rather than injecting a panic into `App::run` - that is the cut's sanctioned substitute, not a missing item | **verified** |
| A9 | bench (counted apart): R7, R8, R13, R14 and R14c, R15 and R16 within the rules, parent against HEAD; no other row regresses, the R19 family included | section 8 | **verified** |
| A10 | manual M-C1 (owner, later batch) | the owner's check; **not run** by me, no agent can run it (the daemon and the hooks are off limits to me) | **manual, not run** |
| A11 | gate green | section 1 | **verified** |

The spec's two non-acceptance clauses:

| Clause | Evidence | Status |
|---|---|---|
| Latency: no new call, allocation, lock, Win32 call, timer or wake-up on the key path; the added test time is stated | the key-path file `src/hook/keyboard_hook_callback.rs` has **no diff** in the lane; the two loops keep the same `MsgWaitForMultipleObjectsEx` and the same `PeekMessageW` order through the shared `#[inline]` helpers (`src/platform/message_loop.rs:34` and `:49`); the new engine state is `#[cfg(test)]` only; the guard runs only in `Drop`. The bench shows no row out of its bound. The added test time: `engine::properties` 14 tests in 16.85 s on HEAD against 7 tests in 4.37 s on the parent (the cut's own parent measurement), plus the +2 s of my `Tests:` commit | **verified** |
| Docs: README module tree, CHANGELOG for a user-visible change, the book-sync list with `file:line` | `README.md:92` gains `platform/message_loop.rs`; `CHANGELOG.md:1195-1200` carries the one **Fixed** entry of the lane (the FU-1 guard); the book-sync list is `impl.md` section 10 with its code anchors, which I re-checked against HEAD; the lane edits no book page, and the book builds (section 7) | **verified** |

## 10. Manual checks

| Check | Who | Status |
|---|---|---|
| M-C1 (the daemon, typing, `swch off`/`on`, a `Sequence` with a `Delay`, a `Launch`, an `OpenUrl`) | the owner, a later batch | **not run** - no agent may run the daemon or `swch` |
| M-B1 (the bench) | tester | **run**, section 8: within the rules |
| M-B2 (20 runs of the delay test) | tester | **run**, section 6: 20 of 20 green |
| M-B3 (the three gates and the book) | tester | **run**, sections 1 and 7: green |

The nine ignored tests on HEAD are all pre-existing and none of them is new in this lane; none of them was run by
me. The only ignored test I ran is the bench, with the exact command `impl.md` section 8 gives.

## 11. Tests added by the tester

One commit on the lane branch, test code only:

- `cfd2c5e` `Tests: main thread: cover the Busy and NoAnswer error paths` - `src/hook/main_thread.rs`:
  - `a_request_to_a_full_queue_is_busy` (`src/hook/main_thread.rs:2189`) - fills the request queue with `REQUEST_CAPACITY` requests and asks for one more, which must be refused with `Busy`;
  - `a_request_that_nobody_answers_times_out` (`src/hook/main_thread.rs:2207`) - asks with no main loop running, so the answer must time out after `REPLY_TIMEOUT` with `NoAnswer`.

Why: acceptance bullet A3 asks that *each* error path of the handle (NoAnswer, Busy, ShuttingDown) keeps its test, and
the cut asserts that such tests exist. Only `ShuttingDown` had one, on the parent and on the lane HEAD, so the lane
left A3 half covered. Both new tests were proved able to fail (MT4 and MT5) and the suite is green with them.
Cost: about 2 s of test time, the `REPLY_TIMEOUT` of the second test. The gate on `cfd2c5e`: fmt exit 0, clippy exit 0,
lib 1050 running / 1041 passed / 0 failed / 9 ignored, `tests/ipc_roundtrip.rs` 7 passed, `cargo build --release --locked` exit 0.

No production code was changed by me, and no existing test was weakened, deleted or marked ignored.

## 12. Notes and findings for the reviewer

**F1 (not a red of this lane; a pre-existing test's robustness).** Under my mutation MT3 (the shared `pump` does not
remove the wake message) the main loop's twin `hook::main_thread::tests::a_message_posted_behind_a_wake_is_dispatched_without_more_input`
(`src/hook/main_thread.rs:1338`) **hangs** instead of failing: it has no time bound, where the executor's new twin
(`src/core/executor/mod.rs:839`) has a 1 s bound and reports `the WM_CLOSE posted behind a WAKE was not dispatched within 1 s`.
The mutation is caught (by the executor's twin), so the lane is not red, but a regression of that shape would hang the
suite rather than fail it. That twin is the parent's test, unchanged by this lane; I did not touch it, because
changing a pre-existing test's shape is outside this lane's scope. Worth a follow-up.

**F2 (the developer's report is honest, keep it that way).** `impl.md` section 2 states C1's four planted cases as
*two reds on the parent, two already-red/panicking on the parent*, where the cut predicted four greens. I confirmed
all four. The commit body of C1 still carries the cut's prediction, which the report explains.

**F3 (measurement).** `engine::properties` took 16.85 s on HEAD on my machine against the 20.02 s `impl.md` states;
both are inside the cut's 30 s stop rule. The parent figure (4.37 s) is the cut's own measurement, which I did not
re-measure because it needs the parent worktree, which I had already removed.

**F4 (tooling, for the orchestrator).** A `CARGO_TARGET_DIR` shared by two worktrees of the same package is *not*
safe: cargo gives both worktrees the same build metadata, so the second one reuses the first one's test binary and
reports `running 0 tests` for a test that exists. Every worktree here therefore had its own target dir. Two
consequences of my own making, recorded so nobody repeats them: `git checkout <same-commit>` does **not** revert a
modified file (use `git checkout -- .`), and `[System.IO.File]` resolves a relative path against the process working
directory, not the PowerShell location (use absolute paths).

## 13. Cleanup

```
C:/projects/switch-rs cfd2c5e [refactor/core-groundwork]
```

`git worktree list` shows one entry. Every scratch worktree (`wt-parent`, `wt-head`, `wt-commits`, `wt-c12`, `wt-a1`)
was removed with `git worktree remove --force` and `git worktree prune`; every scratch target dir and every helper
file under the lane folder was removed. The main checkout is clean (`git status --short` empty), `master` and
`origin/master` are both still at `51ad7d86cc5f17d53909a2f34613b2612d47338b`, and nothing was pushed, tagged or merged.

The only files I added to the lane folder are this report, the two bench tables (`bench-parent.md`, `bench-head.md`),
the gate logs (`gate-test-head.log`, `gate-test-head-plus-tests.log`, `parent-lib.log`), the two bench tables and the book's build output, which the brief asked for.

## 14. Round 2: FU-T1, the main loop's twin test bounded

The orchestrator's ruling **"After the tester's round 1"** (`rulings.md`) puts **FU-T1 in scope**: the main loop's
twin test at `src/hook/main_thread.rs:1338` had no time bound and hung under a planted pump mutation, while the
executor's twin reports within 1 s. A test that can hang stalls the gate of this lane and of the five lanes after it.
The same ruling closes review M1 and follow-up FU-E1 in this lane through my first commit `cfd2c5e`.

### The change

Commit `79335bc` `Tests: main thread: bound the twin test's wait for the loop to end` - **test code only**,
`src/hook/main_thread.rs`, +14 / -5. The twin now carries the same bound the executor's twin carries:

- a `done` channel: the loop thread sends `()` after `main.run(&hook)` returns, and the test waits for it with
  `done.recv_timeout(Duration::from_secs(5))` - the executor twin's 5 s;
- the assertions come **before** the join, so a loop that never ends fails the test instead of blocking in
  `join()`;
- `assert!(ended, "the loop thread did not end on WM_QUIT within 5 s")` - the executor twin's message.

The assertion about the WM_CLOSE is unchanged, with its message. No production code changed.

### The plant, again

The same plant as MT3: the shared `pump` does not consume the wake message.

```
--- the planted pump ---
53: while unsafe { PeekMessageW(msg, None, 0, 0, windows::Win32::UI::WindowsAndMessaging::PEEK_MESSAGE_REMOVE_TYPE(0)) }.as_bool() {
=== the bounded twin test with the planted pump (it must REPORT, not hang) ===
   running 1 test
   thread 'hook::main_thread::tests::a_message_posted_behind_a_wake_is_dispatched_without_more_input' (16132) panicked at src\hook\main_thread.rs:1390:9:
   the WM_CLOSE posted behind a MAIN_WAKE was not dispatched within 1 s
   test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1049 filtered out; finished in 6.00s
```

Before the bound this test **hung** (the loop spun and `join()` waited for a thread that never ended). Now it
**reports** in 6.00 s of test time: the 1 s dispatch check plus the 5 s end bound. With the plant reverted the
same test is green again:

```
=== the same test with the plant reverted (it must be green) ===
   running 1 test
   test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1049 filtered out; finished in 0.00s
```

The plant lived in a scratch worktree (`wt-t1`) with its own target dir; it was reverted, the worktree removed and
the target dir trashed. `git worktree list` shows one entry again.

### The three gates on `79335bc`

| Gate | Result |
|---|---|
| `cargo fmt --check` | exit 0 |
| `cargo clippy --all-targets --locked -- -D warnings` | exit 0 (`Checking key-switch-rs ... Finished in 1.39s`, after the changed file was touched) |
| `cargo test --locked` | lib **1050 running, 1041 passed, 0 failed, 9 ignored**; `tests/ipc_roundtrip.rs` **7 passed**; `swch` 0; doc-tests 0 |
| `cargo build --release --locked` | exit 0 |

The test count is unchanged (1050): this change modifies an existing test and adds none. The bench was **not**
re-run, as the brief says: the change touches no key-path code and no bench row, so M-B1's numbers stand. M-B2's 20
runs and M-B3 stand as well.

### The tree now

```
79335bc Tests: main thread: bound the twin test's wait for the loop to end
cfd2c5e Tests: main thread: cover the Busy and NoAnswer error paths
d692b65 App: remove the keyboard hook on every exit path (FU-1)
```

`master` and `origin/master` are still at `51ad7d86cc5f17d53909a2f34613b2612d47338b`. The working tree is clean,
nothing was pushed, merged or tagged, and no daemon, `swch`, hook, injected input or registry write was involved.

GREEN