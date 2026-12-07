# Results analysis: p3-3.4-groundwork / roadmap item 3.4 "Core consolidation"

## VERDICT: ACCEPT

**Summary**: The lane delivers what its spec promised, in full. The shared wait and pump
(`src/platform/message_loop.rs`), the lexical scan helper (`src/scan.rs`), the KS-25 oracle with the
property net at 10,584 checked scripts, the robust Delay deadline test and the FU-1 uninstall guard
are all in the tree at `79335bc`, with every acceptance bullet of `spec.md` mapped to a named test or
a manual check. My own gate run is green (fmt 0, clippy 0, lib 1050 running / 1041 passed /
0 failed / 9 ignored, `ipc_roundtrip` 7 passed) and no test was weakened, deleted or newly ignored.
The tester's `cfd2c5e` closes the acceptance line the cut mis-described (the three request error paths
now each have a test), and `79335bc` bounds the main loop's twin, so a broken pump reports instead of
hanging the gate of the five lanes after this one.

Caveat for the orchestrator: **this merge does not close roadmap item 3.4 as a whole.** Two clauses of
the item's own acceptance - the counting-allocator proof that `Engine::on_key` does not allocate, and
`CompiledBindings` - stay open for later lanes of the item, by the cut's own ruling (`cut.md` section 11,
last row; `impl.md` section 3). See "Roadmap item 3.4" below.

**HEAD examined**: `79335bc42b5399396509a8f3762406908cf7310a` (14 commits above `master`).
**Parent**: `master` = `origin/master` = `51ad7d86cc5f17d53909a2f34613b2612d47338b`, unmerged, unpushed.
Working tree clean, one worktree, no tag, no release.

## Quality gate (own run, `C:\projects\switch-rs`, HEAD `79335bc`)

| Check | Result |
|---|---|
| `cargo fmt --check` | exit 0 (log: `analyst-fmt.txt`) |
| `cargo clippy --all-targets --locked -- -D warnings` | exit 0, no warning (log: `analyst-clippy.txt`) |
| `cargo test --locked` | lib **1050 running, 1041 passed, 0 failed, 9 ignored**; `swch` bin 0; `tests/ipc_roundtrip.rs` **7 running, 7 passed, 0 failed**; doc-tests 0 (log: `analyst-test.txt`) |
| `cargo test --locked -- --list --ignored` | 9 ignored, listed, none run (below) |
| `git diff --stat master...HEAD` | 16 files, +1909 / -248 |

Gate numbers against the parent: the tester measured the parent at **1021 running / 1012 passed /
0 failed / 9 ignored** in a scratch worktree (`test_r1.md` section 1); my HEAD run is **1050 running /
1041 passed / 0 failed / 9 ignored**. The count went **up by 29**, and the diff carries exactly **29
`+#[test]` lines and zero `-#[test]` and zero `-#[ignore]` lines** (my own scan of
`git diff master...HEAD -- src`). The ignored set is unchanged at nine and every one of them is
pre-existing:

```
bench::latency_bench
core::executor::tests::the_win32_runner_opens_a_url
core::executor::tests::the_win32_runner_types_a_text
hook::ipc_server::tests::hold_the_daemon_pipe_name_for_a_manual_start
hook::keyboard_hook_callback::tests::the_menu_mask_key_is_inserted_into_the_input_stream
platform::desktop::tests::input_is_on_this_desktop_while_a_human_uses_it
platform::focus::tests::a_save_as_dialog_reads_as_a_dialog_with_a_focused_control
platform::foreground::tests::the_foreground_cache_names_the_focused_notepad
system::registry::tests::live_registry_with_the_language_hotkey_not_assigned_has_no_combination
```

**No test weakened.** The removed `assert`/`expect` lines in the diff are all in rewritten scans whose
assertions I read on HEAD and found equivalent or stronger (`src/hook/main_thread.rs:2084`, `:2113`,
:2147`; `src/hook/installer.rs:510`; `src/logging/mod.rs:366` and `:408`): the one-wait count per
allowed file was **added** (ruling M2), the E5 scan still asserts `check < wait` and the exact next
non-empty code line (ruling M10), the installer scan now reads `tests/` recursively and still asserts
the `#[cfg(not(test))]` block, that every installer call is inside it, that no stray call is in `src` and
that no integration test names a call or `core::app`. `src/engine/scenarios.rs` and `src/engine/keys.rs`
are **not** in the diff at all, so the 240 scenario tests and the D10 production site
(`src/engine/mod.rs:960` -> `src/engine/keys.rs:244`) are untouched.
## Acceptance criteria - `spec.md:72-96` (every bullet, mapped to HEAD evidence)

| # | Bullet (`spec.md`) | Evidence on HEAD | Status |
|---|---|---|---|
| A1 | outside tests `MsgWaitForMultipleObjectsEx(` occurs only in `src/platform/message_loop.rs` and `src/hook/watchdog/mod.rs`; the rewritten executor and `MainThread::run` shape scans still fail on a planted sleep, a second wait and a broken E5 order | `platform::message_loop::tests::only_the_message_loop_and_the_watchdog_wait` `src/platform/message_loop.rs:83` (asserts exactly **one** wait per allowed file - ruling M2); `both_loops_wait_for_all_input_including_queued_input` `:125`; `hook::main_thread::tests::the_main_loop_waits_once_and_never_sleeps` `src/hook/main_thread.rs:2147`; `the_main_loop_checks_its_awake_stretch_before_every_wait` `:2084`; `a_long_stretch_sends_the_main_loop_back_to_the_drain_before_the_wait` `:2113`; `core::executor::tests::macros_never_sleep_or_block_in_a_wait` `src/core/executor/mod.rs:2081`. Tester's own mutations MT6 (planted sleep), MT7 (second wait), MT8 (broken E5 order), MT9 (planted sleep in the executor) - **all caught** (`test_r1.md` section 5) | **met** |
| A2 | a message posted behind a `WAKE` on the executor thread is dispatched without more input; red with the flag removed; the main loop's twin stays green | `core::executor::tests::a_close_posted_behind_a_wake_is_dispatched_without_more_input` `src/core/executor/mod.rs:839` - own thread, own queue, own message-only window, no hook, no injection, both waits bounded (`:891`, `:903`). Red under M-FLAG (`MSG_WAIT_FOR_MULTIPLE_OBJECTS_EX_FLAGS(0)` at `wait_for_work` `src/core/executor/mod.rs:777-778`): `the WM_CLOSE posted behind a WAKE was not dispatched within 1 s` - replayed by the tester on the C3 tree and caught by mutation MT3. The twin `src/hook/main_thread.rs:1338` stayed green under M-FLAG | **met** |
| A3 | the `set_enabled`, `reload` and `request_reinstall` tests stay green, and each error path (NoAnswer, Busy, ShuttingDown) keeps its test | the three call sites share `send` `src/hook/main_thread.rs:627` and `answer` `:643`; `set_enabled` `:603`, `reload` `:611`, `request_reinstall` `:618`. All three error paths now have a test that asserts them: `ShuttingDown` at `src/hook/main_thread.rs:2191` and `:2327`, `Busy` at `:2210` (`a_request_to_a_full_queue_is_busy` `:2198`), `NoAnswer` at `:2224` (`a_request_that_nobody_answers_times_out` `:2216`) - see "The three error paths" below | **met in full** |
| A4 | non-comment, non-test lines of `src/engine/*.rs` name no `Mutex`, `RwLock`, `thread::`, `unsafe` (the `forbid` attribute allowed), `log::` or `Instant::now`; red when one is planted | `engine::tests::the_decision_core_names_no_lock_thread_unsafe_log_or_clock` `src/engine/mod.rs:2105`; forbidden list `:2111-2119`; the one allowed line `#![forbid(unsafe_code)]` `:2120`; harness files excluded `:2123`. Red on all six planted names (`src/engine/keys.rs:90: names Mutex / RwLock / thread:: / log:: / Instant::now / unsafe`), replayed by the tester | **met** |
| A5 | the installer scan is red on a call planted after a `'"'` character literal, after a string that spans several lines and after a block comment, and on a call in a nested `tests/` file | `hook::installer::tests::the_hook_installers_are_compiled_out_of_the_tests` `src/hook/installer.rs:510` over `scan::code_lines` `src/scan.rs:118` and the recursive `scan::integration_sources` `src/scan.rs:41`. All four plants red on HEAD; two were already red on the parent and the nested one **panicked** there (see "Deviation 1") | **met** |
| A6 | the symmetry properties run >= 10,000 scripts; the timer-fire check is red under a planted double fire; the D10 case is red with D10 reverted; the `engine::properties` run time stated for parent and HEAD | `SYMMETRY_SEEDS = 556` `src/engine/properties.rs:108` x 2 properties x 9 configs = **10,008** scripts, pinned by `the_press_symmetry_properties_run_at_least_ten_thousand_scripts` `:815`; the KS-25 property `each_press_fires_at_most_one_of_its_gestures` `:599`; the two-key case `:610`; the D10 property `a_swallowed_repeat_with_no_record_keeps_its_key_up_from_windows` `:779`. Reds P1, P2, P3, M-REP and X4 reproduced verbatim by the tester. Run time: parent 4.37 s (the cut's own measurement) and HEAD 20.02 s (`impl.md` section 3); the tester measured **16.85 s**, the reviewer 21.36 s - all inside the cut's 30 s stop rule | **met** |
| A7 | the delay test passes 20 runs in a row on HEAD and still fails on a planted wait on the system tick | `core::executor::tests::a_delay_ends_within_a_few_ms_of_its_deadline` `src/core/executor/mod.rs:1107` - three attempts, passes if any attempt has all three medians below 5 ms, and `gap >= wanted` stays a hard invariant **in every attempt** (`:1100`); the pure companion `a_delay_plan_arms_the_timer_for_its_deadline` `:1143`. **20 of 20 green** (`test_r1.md` section 6); M-TICK on the C11 tree makes both go red, replayed by the tester | **met** |
| A8 | with a panic injected into the main run through a test seam, the uninstall is recorded before the executor's and the watchdog's stops; if the cut finds no seam, a review check plus a manual stub | `core::app::tests::the_guard_removes_the_hooks_before_the_later_guards_drop` `src/core/app.rs:604`; `the_guard_is_declared_after_what_it_must_precede` `src/core/app.rs:637` (the review check the cut asks for); `a_dropped_guard_removes_the_hooks_through_its_installer` `:544`; `a_disarmed_guard_removes_nothing` `:568`. The cut rules the panic seam inexpressible without touching the hook path, so the lane ships the review check and **no** `#[ignore]` stub - the sanctioned substitute | **met** |
| A9 | bench (counted apart): R7, R8, R13, R14 and R14c, R15 and R16 within the rules, parent against HEAD; no other row regresses, the R19 family included | `bench-parent.md` / `bench-head.md`, three runs per side plus one `KS_BENCH_LOAD=1` run per side, in one session. Every gated row inside its rule; **R19w MEASURED** (see "Bench" below). Counted apart, never a pass | **met** |
| A10 | manual M-C1 (owner, later batch) | the owner's check - start the daemon, type, `swch off` / `swch on`, a `Sequence` with a `Delay`, a `Launch`, an `OpenUrl`. No agent may run the daemon, `swch` or a hook. It stays open for the owner's batch and Checkpoint 3 | **manual, open (owner)** |
| A11 | the gate is green | my own run: fmt 0, clippy 0, lib 1041 passed / 0 failed / 9 ignored, `ipc_roundtrip` 7 passed | **met** |
| A12 | no new call, allocation, lock, Win32 call, timer or wake-up on the key path; the added test time stated | `src/hook/keyboard_hook_callback.rs` has **no diff at all** (my own `git diff master...HEAD -- src/hook/keyboard_hook_callback.rs` is empty). Every engine change is `#[cfg(test)]` (the `src/engine/gestures.rs` diff is the collector field and six appends, all `#[cfg(test)]`; `src/engine/mod.rs` adds two `#[cfg(test)]` accessors `:707`/`:715`). The two loops keep the same `MsgWaitForMultipleObjectsEx` and the same `PeekMessageW` order through `#[inline]` helpers (`src/platform/message_loop.rs:34`, `:49`); `send`/`answer` run on the IPC and watchdog threads; the guard runs only in `Drop`. Added test time: `engine::properties` 14 tests in 16.85-21.36 s on HEAD against 7 tests in 4.37 s on the parent, plus about 2 s from the tester's `Tests:` commit | **met** |
| A13 | README module tree, CHANGELOG for a user-visible change, the book-sync list with `file:line` | `README.md:92` gains `platform/message_loop.rs`; `CHANGELOG.md:1195-1200` carries the one **Fixed** entry of the lane under `## [Unreleased]` (`### Fixed` at `:782`), citing "roadmap item 3.4, FU-1"; the book-sync list is `impl.md` section 10 with code anchors I re-checked on HEAD | **met** |

**Verdict on the mapping**: 12 of the 13 bullets are met by named automated tests on HEAD; A10 is a
manual check that only the owner can run, which the spec itself designates as "owner, later batch".
There is no bullet without evidence.
## Roadmap item 3.4 "Core consolidation" (`book/src/roadmap.md:743-760`) and the rows the spec names

| Roadmap clause | Evidence | Status |
|---|---|---|
| `rg "Mutex\|thread::\|unsafe" src/engine` finds nothing | the literal grep cannot pass: the module's own doc lines (`src/engine/mod.rs:31-32`), the `#![forbid(unsafe_code)]` attribute (`:251`) and the doc path at `schedule.rs:6` all name `unsafe`. Replaced, by ruling Q3 (`answers.md`) and `cut.md` section 11, by the stronger scan `engine::tests::the_decision_core_names_no_lock_thread_unsafe_log_or_clock` `src/engine/mod.rs:2105`, which reads code lines only and fails on six tokens. Red on every planted name | **met by ruling** |
| All regression tests from the earlier items pass | the whole suite is green in my run: 1050 running, 1041 passed, 0 failed, 9 ignored, plus `ipc_roundtrip` 7 passed | **met** |
| A pseudo-random test over 10,000 scenarios holds the invariant that a suppressed key-down implies a suppressed repeat and key-up | `SYMMETRY_SEEDS = 556` x 2 properties x 9 configs = **10,008** scripts, pinned by `the_press_symmetry_properties_run_at_least_ten_thousand_scripts` `src/engine/properties.rs:815`; the KS-25 check runs on the same 10,008 plus its own 576 = **10,584** checked scripts | **met** |
| With a counting `#[global_allocator]`, `Engine::on_key` does not allocate | **not this lane**, by the cut's own ruling (`cut.md` section 11, last row; `impl.md` section 3). Still open for a later lane of item 3.4 | **open, by ruling** |
| `CompiledBindings` in an `ArcSwap` (the item's What) | not this lane; the item's Status after Phase 2 already records that it does not exist yet | **open, by ruling** |

The rows of **Follow-ups from Phase 1/2** that name item 3.4 and that the spec takes in:

| Row | Evidence | Status |
|---|---|---|
| `roadmap.md:1008` - the scenario harness checks the fires of `on_key` on repeat steps, not those of timers | `engine::testing::check_one_gesture_per_press` `src/engine/testing.rs:368`, `GestureCheck` `:1253`, `examine` `:1277`; `Step` carries `armed` / `fired_tokens` / `consumed` (`:186-200`); `push_step` moves the three vectors out with `std::mem::take` (`:1087-1104`), pinned by `a_step_after_a_repeat_reports_no_armed_tokens` `src/engine/properties.rs:733`; the property `each_press_fires_at_most_one_of_its_gestures` `:599` | **closed** |
| `roadmap.md:1020` - R-7, a wake posted to a thread id that is reused | the doc paragraph on `ExecutorHandle::wake` `src/core/executor/mod.rs:291-306` (the reason the spec asks for, with the Raymond Chen citation) | **closed (doc)** |
| `roadmap.md:1021` - the executor wait asks for `MWMO_INPUTAVAILABLE` and no test pins it; one shared wait and pump in `platform` with one pinning test | `src/platform/message_loop.rs:34` (`wait`), `:49` (`pump`); the pinning test `core::executor::tests::a_close_posted_behind_a_wake_is_dispatched_without_more_input` `src/core/executor/mod.rs:839` | **closed** |
| `roadmap.md:1025` - `MainThreadHandle::reload` repeats the send, wake and wait of `set_enabled` | `send` `src/hook/main_thread.rs:627` and `answer` `:643`, shared by `set_enabled` `:603`, `reload` `:611` and `request_reinstall` `:618`; the impl report confirms no other `try_send` + `wake` pair exists in the file (`impl.md` section 6) | **closed** |
| `roadmap.md:1035` - FU-1, an uninstall guard in `App::run` | `HookGuard` `src/core/app.rs:77`, `disarm` `:93`, `Drop` `:98-109`, the guard declared at `:292`; three tests at `:544`, `:568`, `:604` and the declaration-order scan at `:637`; the `CHANGELOG.md` **Fixed** entry | **closed** |
| `roadmap.md:1040` - the installer scan is lexical and reads only the top level of `tests/` | `scan::code_lines` `src/scan.rs:118` (a real lexer: line comments, nested block comments, multi-line strings, raw/byte/C strings, character literals, lifetimes), `scan::integration_sources` `src/scan.rs:41` (recursive); the scan `src/hook/installer.rs:510`; a unit test per lexical rule (`src/scan.rs:286`, `:317`, `:325`, `:331`, `:337`, `:350`, `:364`, `:375`, `:398`) | **closed** |
| `roadmap.md:1043` - no property case reaches the swallowed repeat with no record | `a_swallowed_repeat_with_no_record_keeps_its_key_up_from_windows` `src/engine/properties.rs:779` - nine configs x 16 seeds, red under X4 (`scenario: up LShift at +0 ms: Windows got a lone key-up of LShift`), replayed by the tester | **closed** |
| `roadmap.md:1046` - the real-clock Delay test fails now and then, on `master` too | `a_delay_ends_within_a_few_ms_of_its_deadline` `src/core/executor/mod.rs:1107` made robust (three attempts, earliness still a hard invariant) plus the pure companion `:1143`; 20 of 20 green (`test_r1.md` section 6) | **closed** |

## Issues and claims

| Claim | Regression test | Fails on the old code? | Status |
|---|---|---|---|
| **KS-25** - a press fires at most one of its Tap, Hold and DoubleTap | `engine::properties::each_press_fires_at_most_one_of_its_gestures` `src/engine/properties.rs:599`, the oracle `src/engine/testing.rs:368` / `:1253` / `:1277`, the collector `src/engine/gestures.rs:154-156` and the accessors `:488` / `:496` | yes - three separate mutations (P1 the due-Hold path, P2 the Tap-fires-at-key-up-then-waits path, P3 the key-up fire extended twice) each turn the property red with a real message, replayed verbatim by the tester on the C8 tree | **closed** |
| **D10** (roadmap item 2.5) - the swallowed repeat with no record | `engine::properties::a_swallowed_repeat_with_no_record_keeps_its_key_up_from_windows` `src/engine/properties.rs:779` | yes - X4 (the dropped `mark_repeat_suppressed` call, `src/engine/mod.rs:960` -> `src/engine/keys.rs:244`) makes it red | **closed** |
| **roadmap 3.4 / FU-1** - a main-thread panic outside a callback leaves the keyboard hook installed with no pumping thread | `core::app::tests::the_guard_removes_the_hooks_before_the_later_guards_drop` `src/core/app.rs:604`, `a_dropped_guard_removes_the_hooks_through_its_installer` `:544`, `a_disarmed_guard_removes_nothing` `:568`, `the_guard_is_declared_after_what_it_must_precede` `:637` | yes - MT10 (the guard declared before the two recorders) turns the ordering test red (`left: []`, `right: [0]`), and the removed guard gives a compile red `E0433` | **closed** |
| **roadmap 3.4** - the executor `MWMO_INPUTAVAILABLE` was unpinned | `core::executor::tests::a_close_posted_behind_a_wake_is_dispatched_without_more_input` `src/core/executor/mod.rs:839` | yes - M-FLAG (the flag set to zero) makes it red within 1 s; also caught by MT3 | **closed** |
| **roadmap 2.1/2.2** - one shared wait and pump | the two scans `src/platform/message_loop.rs:83` and `:125`; the two twins `src/core/executor/mod.rs:839` and `src/hook/main_thread.rs:1338` | yes - MT6/MT7/MT8/MT9 | **closed** |
## The three error paths (the cut's claim was wrong; the tester closed it)

`cut.md` section 11 mapped `spec.md:78-79` (each error path - NoAnswer, Busy, ShuttingDown - keeps its
test) to `main_thread.rs:2182`, `:2219` and `:2282`, and claimed those three tests cover the three paths.
**They do not: all three assert `ShuttingDown`.** The reviewer found this by grep on both `d692b65` and
the parent (`review_r1.md` M1), the tester confirmed it independently (`test_r1.md` section 9, row A3),
and the ruling after the review round first deferred it as FU-E1. The ruling after the tester's round 1
(`rulings.md`) then **superseded that deferral**, put FU-E1 in scope, and the tester closed it in the
test-only commit `cfd2c5e`.

On HEAD the three paths are pinned like this:

| Path | Test | Assertion | Red-first |
|---|---|---|---|
| `Busy` | `a_request_to_a_full_queue_is_busy` `src/hook/main_thread.rs:2198` | `Some(MainThreadError::Busy)` at `:2210`, after the queue is filled with `REQUEST_CAPACITY` requests | MT4 (a full queue mapped to `ShuttingDown`) - caught: `left: Some(ShuttingDown)`, `right: Some(Busy)` |
| `NoAnswer` | `a_request_that_nobody_answers_times_out` `src/hook/main_thread.rs:2216` | `Err(MainThreadError::NoAnswer)` at `:2224`, plus `begun.elapsed() >= REPLY_TIMEOUT` at `:2228` | MT5 (a timeout mapped to `ShuttingDown`) - caught: `left: Err(ShuttingDown)`, `right: Err(NoAnswer)` |
| `ShuttingDown` | `a_switch_request_to_an_ended_main_thread_fails_at_once` and `a_reinstall_request_to_an_ended_main_thread_fails_at_once` (`src/hook/main_thread.rs:2191`, `:2327`) | `Err(MainThreadError::ShuttingDown)` | pre-existing on the parent |

**I agree the lane now meets that acceptance line in full.** Each of the three error paths has a test
that asserts the exact variant, each was proved able to fail by a mutation of the mapping it covers
(MT4, MT5), and the tests sit in the `#[cfg(test)] mod tests` of the same file with real constants and no
mocks (`review_r1b.md` walked the delta line by line). The reviewer's M1 is closed and
`phase-3/follow-ups.md` marks FU-E1 **CLOSED** in this lane.

The second test-only commit `79335bc` (FU-T1, in scope by the same ruling) bounds the main loop's twin:
`done.recv_timeout(Duration::from_secs(5))` at `src/hook/main_thread.rs:1389`, the assertions before the
join (`:1390-1398`), the executor twin's own 5 s message. Under a planted pump it now **reports** in
6.00 s instead of hanging for ever (`test_r1.md` section 14). The test's meaning is unchanged - the
`closed` assertion and its message are byte-identical.

## The KS-25 oracle, judged against `cut.md` section 8.3 and the round-2 rulings

I read the implementation on HEAD. The five properties of the cut hold:

1. **The collector appends only at the fire pushes.** The `src/engine/gestures.rs` diff is entirely
   `#[cfg(test)]` and carries exactly six append sites, each immediately beside the push of a fire:
   `:203` (the completed DoubleTap, after `fire.push(double)` at `:201`), `:210` (the deferred Tap, after
   `fire.extend(deferred_tap)` at `:208`, and only when a deferred Tap really exists), `:299` (the
   released Tap, after `released.fired = Some(tap)` at `:297`), `:365` (the Tap of another key's
   key-down, after `fire.push(tap)` at `:363`), `:409` (the timer action, after `fire.push(action)` at
   `:407`) and `:437` (a closed window's Tap, after `fire.push(tap)` at `:435`). **No append exists at
   a removal, at the due-Hold hand-off, at the window re-arm, in `forget` or in `clear`** - the round-2
   ruling C1 asked for exactly this, and the pair-by-press-number rule makes the check independent of
   the order in which `on_timer` removes records and pushes actions.
2. **The pairing is by key and press number, not by index.** `GestureCheck::examine`
   `src/engine/testing.rs:1277` claims the unclaimed identity of `step.consumed` that the binding's
   `KeySpec`s accept, choosing it by `min_by_key((press number, arming number))` (`:1320`); nothing
   reads the k-th fire against the k-th identity. The press number chains across a DoubleTap window's
   re-arm (`:1382-1404`).
3. **A fire with no identity always fails.** `let Some(identity) = claim else { ... }` (`:1321`) has no
   green path: it returns `already_fired` (`:1339`), `still_waits` (`:1353`) or `unresolved` (`:1355`).
   The same holds for a claimed identity the harness never saw (`:1357-1362`).
4. **The two-key `tap_double_tap` case is pinned green.** `two_keys_released_inside_their_windows_fire_once_each`
   `src/engine/properties.rs:610` asserts `last.fired == [marker_action(0), marker_action(3)]` and
   `last.consumed == [(0x0014, 4), (0x00A0, 3)]` - each fire consumed the record of its own key. It is
   green in my run.
5. **The already-fired branch is owned by P3.** The mutation P3 (the key-up's fire extended twice)
   produces `press 0x0014/5 already fired Text(<12 chars>); Text(<12 chars>) fired for it again`,
   replayed verbatim by the tester. The harness limit is on the **fires side only**
   (`MAX_GESTURE_FIRES = 8` `src/engine/testing.rs:1247`, checked at `:1292`), as ruling M4 asks;
   `consumed` and `after` stay unbounded.

The property net: `SYMMETRY_SEEDS = 556` `src/engine/properties.rs:108`, `seeds_of` `:545`,
`run_all` `:552`. The two press-symmetry properties run with the oracle **on** (`:562` Strict, `:582`
FocusWhole) over 9 configs x 556 seeds = **10,008** scripts, and the dedicated KS-25 property `:599`
adds 9 x 64 = 576, so **10,584 scripts** are checked with the oracle live. The count is pinned by
`the_press_symmetry_properties_run_at_least_ten_thousand_scripts` `:815`. The developer measured 20.02 s
on HEAD against 4.37 s on the parent, the tester 16.85 s, the reviewer 21.36 s - all inside the cut's
30 s stop rule (`cut.md` 8.2), and the seed count stays at 556 as the cut requires.

## The red-first ledger, judged

The ledger's trees and red texts are credible and were **replayed independently by the tester** on the
tree the ledger names, with the real messages (`test_r1.md` section 2): C1's compile red and four
plants, C2's three scans on the parent, C3's M-FLAG on the C3 tree, C4's E0599 compile red, C6's count
assertion, C8's P1/P2/P3/M-REP on the C8 tree, C9's X4 on the C9 tree, C10's six planted names on the
C10 tree, C11's M-TICK on the C11 tree and C12's E0433 compile red. The tester also made ten mutations
of its own and caught ten (MT1-MT10, section 5). One criterion holds for every row: the tree named
holds both the mutation site and the test that observes the red (round-2 ruling I1).

**Deviation 1 (C1) - I confirm the developer's account and it is not a defect.** The cut predicts all
four planted installer calls stay green on the parent; two do. The *after a block comment* case is
**already red on the parent** (the parent's `code_of` keeps block-comment text as code), and the
*nested `tests/` file* case makes the **parent panic** (`read an integration test: Os { code: 5, kind:`
`PermissionDenied }`) instead of reporting. I confirmed the parent's `code_of` and its flat
`read_dir(tests)` by reading `git show 51ad7d8:src/scan.rs` and `git show 51ad7d8:src/hook/installer.rs`,
and the tester reproduced both on the parent. The honest reading is: a parent-replay of C1 alone does
not prove the lexer fix - the discriminating evidence is the pair (*after a block comment* red on the
parent, *inside a block comment* green on HEAD), which the tester has. `impl.md` section 2 states this
plainly and the commit body still carries the cut's prediction (fix rounds never amend). **Not a
reason to withhold ACCEPT**; worth remembering for the phase's confidence in C1.

The other eight deviations are cosmetic and confirmed: the `answer` red is E0599 because `answer` is an
associated function of `MainThreadHandle` (`:643`); the flag mutation uses
`MSG_WAIT_FOR_MULTIPLE_OBJECTS_EX_FLAGS(0)` because `MWMO_DEFAULT` is not a name in `windows` 0.62.2;
the `unsafe` plant had to be the raw identifier `r#unsafe` because a literal `unsafe` block cannot
compile under `#![forbid(unsafe_code)]`; P1's real press is `0x00A1/4` (the message kind is the
predicted one); the two-key test pins the consumed pair through the step; the anchors moved in
`src/core/executor/mod.rs`; the 4.57 s at 64 seeds was measured on the C6 tree, not the parent.
## Bench, judged against `impl.md` section 8

The bench is an ignored test, is **counted apart** and is never a pass. I read the raw tables
(`bench-parent.md`, `bench-head.md`: three runs per side plus one `KS_BENCH_LOAD=1` run per side, in one
session) and recomputed the gated rows. Times in microseconds.

| Row | P p50 | H p50 | P p99 | H p99 | Rule | Verdict |
|---|---|---|---|---|---|---|
| R7 | 11.7 | 11.3 | 142.8 | 133.2 | H p50 <= P p50 + 20 us; H p99 <= 1.5 x P p99 + 50 us | **pass** (11.3 <= 31.7; 133.2 <= 264.2) |
| R8 (load run) | 13.1 | 14.2 | 317.4 | 259.3 | as R7 | **pass** (14.2 <= 33.1; 259.3 <= 526.1) |
| R13 | 11.7 | 11.7 | 99.8 | 68.1 | H R13 p50 <= H R7 p50 + 20 us | **pass** (11.7 <= 31.3) |
| R14 | 0.8 | 0.4 | 14.0 | 5.5 | H R14 p50 <= H R14c p50 + 300 ns; p99 reported, not gated | **pass** (0.4 <= 0.6) |
| R14c | 0.8 | 0.3 | 14.0 | 3.9 | the reference of R14 | reference |
| R15 | 3.2 | 2.5 | 56.6 | 31.4 | evidence only | evidence, no regression |
| R12 | 0.1 | 0.1 | 0.2 | 0.3 | reported, no regression against P | **pass** (p50 equal) |
| R16 | 1.8 | 1.6 | 8.8 | 7.5 | H R16 p50 <= H R12 p50 + 20 us, R12 in the same run | **pass** (1.6 <= 20.1) |
| R11 (witness) | 0.6 | 0.6 | 1.5 | 1.3 | the witness term, reported, unchanged | **pass** (0.6 = 0.6, well under 5.4 us) |
| R19 / R19b / R19c / R19e / R19w | 0.3 / 0.5 / 0.4 / 0.157 / 0.3 | 0.3 / 0.4 / 0.4 / 0.139 / 0.5 | 0.6 / 1.2 / 0.9 / 0.285 / 1.4 | 0.7 / 1.0 / 0.8 / 0.273 / 1.5 | p99 <= 100 us on H; p50 against this lane's parent | **pass** |

**R19w is MEASURED this time, and I confirm it from the raw tables, not from the report.** The row's own
text is `NOT MEASURED, the foreground window has no title: ...` when the title path is not exercised
(`src/bench.rs:889-906`). In all eight runs (P1-P3, PL, H1-H3, HL) the R19w line reads the plain
`keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions` - I read it at
`bench-parent.md:33`, `:74`, `:115`, `:160` and `bench-head.md:33`, `:74`, `:115`, `:160`. So the title path
**was** exercised, the row is inside the gates above, and it is excluded from none. The tester's
statement that R19w was MEASURED (not NOT MEASURED) is correct.

**I agree with the tester's bench verdict: every gated row is inside its rule and no other row
regresses.** I recomputed R7, R13, R14, R16 and the R19 family from the raw tables and got the same
verdicts. The two rows whose medians moved most (R6/20 +31.6 us, R19w +0.2 us) are inside the
run-to-run spread the tester recorded, and the machine was otherwise idle. The lane sets no new latency
bound and adds no row, and `src/bench.rs` is not in the diff, so nothing here can gate a later lane.

## The FU-1 guard, as implemented

| Requirement | Evidence on HEAD | Status |
|---|---|---|
| First statement after a successful `hook.install()?`, nothing between the two | `hook.install()?` at `src/core/app.rs:287`; the guard `let mut guard = HookGuard::new(hook, &installer::SYSTEM);` at `:292` - the two are adjacent, only a comment between them; `main.refresh_foreground()` comes **after** the guard at `:295`. Pinned by `the_guard_is_declared_after_what_it_must_precede` `src/core/app.rs:637` (ruling M6) | **met** |
| The hooks are removed before the bounded stops on every exit path | The guard is declared **after** the executor guard (`:258`), the watchdog (`:262`) and the control window (`:277`), so on an unwind it is dropped **first**, then the control window, the watchdog and the executor. `Drop` (`src/core/app.rs:98-109`) calls `uninstall_with`, logs a warning on error and never panics | **met** |
| A normal exit keeps today's order | `hook.uninstall()?` (`:364`), `guard.disarm()` (`:365`), `drop(control_window)` (`:369`), `stop_watchdog(watchdog)` (`:370`), `executor.stop()` (`:371`) - the same order as the parent, with the disarm added so the guard does not unhook twice | **met** |
| The IPC failure path | `hook.uninstall()` at `:308`, `guard.disarm()` at `:311`, then the early return | **met** |
| The guard cannot panic in `Drop` | `uninstall_with` (`src/hook/keyboard_hook.rs:228-253`) takes every handle out of its field before it removes it, so a second call makes no Win32 call at all; its only `?` is `unhook_keyboard` and the `Err` is logged, not unwrapped | **met** |
| The ordering test's evidence | `the_guard_removes_the_hooks_before_the_later_guards_drop` `src/core/app.rs:604` uses a `Recorder` that reports `FakeInstaller::keyboard_counts()` (`:599`, the fake at `src/hook/installer.rs:270`), not a call count. **I checked what that returns and it still discriminates**: `keyboard_counts` is the number of keyboard hooks installed after each keyboard call since the last take, so a recorder that dropped before the guard would see no keyboard call at all and read `[]`, while one that dropped after it sees the guard's `RemoveKeyboard(1)` and reads `[0]`. The assertion `counts == &[0]` therefore fails with `[]` against `[0]` when the declaration order changes - exactly what mutation MT10 produced (`left: []`, `right: [0]`). The exact call sequence is pinned separately by `a_dropped_guard_removes_the_hooks_through_its_installer` `:544`, which asserts `[RemoveWinEvent(3), RemoveWinEvent(2), RemoveKeyboard(1)]`. The value `0` (not `1`) also proves the keyboard hook itself was removed | **met** |

## Invariants

| Area | Status | Notes (file:line) |
|---|---|---|
| Hook callback (passthrough, one outcome, no blocking/alloc, symmetry) | OK | `src/hook/keyboard_hook_callback.rs` has **no diff at all**; the migrated scan `src/logging/mod.rs:366-398` still fails on any `log::` in the file's non-test part, and `:408` covers the hook path in the other files. Both are green in my run |
| Engine purity, matching per owner decisions | OK | `#![forbid(unsafe_code)]` `src/engine/mod.rs:251`; the purity scan `:2105` forbids `Mutex`, `RwLock`, `thread::`, `unsafe`, `log::` and `Instant::now` over the production lines of the engine's sources. The lane changes no matching rule |
| Thread ownership | OK | the shared helpers are stateless `#[inline]` functions; the guard is a local of `App::run` on the installing thread (KS-01); the new real-thread test owns its own thread, queue and message-only window and installs no hook |
| Sentinel, atomics, SAFETY comments | OK | the lane adds no atomic and changes no ordering; every **added** `unsafe` block carries a concrete SAFETY comment: `src/platform/message_loop.rs:40`, `:50`, `:60`; `src/core/executor/mod.rs:810`, `:851`, `:854`, `:880`, `:891`; `src/hook/main_thread.rs:1351`, `:1372`. No `SeqCst`, no `static mut`, no new lock |
| Config reload, IPC | OK | the shared `send`/`answer` keep the same channel, order, timeouts and three errors (`src/hook/main_thread.rs:627-650`); the IPC path and the pipe are untouched |
| No key logging | OK | the hook callback names no `log::` outside its tests; the guard logs only a warning about a failed uninstall (`src/core/app.rs:106`), on the exit path, never on a key event |
| No new dependency | OK | `git diff --stat master...HEAD -- Cargo.toml Cargo.lock` is empty |
| ASCII source | OK | every added line under `src/` is ASCII. The non-ASCII bytes in `src/core/app.rs` and `src/data/sequence.rs` (em dash, ellipsis) are pre-existing on the parent; the only non-ASCII added line in the whole diff is the README tree's box-drawing character, which every other line of that tree carries |
| A `Display` arm for every new variant | OK | the lane adds no variant to any type that has a `Display`. The new `Pumped` (`src/platform/message_loop.rs:20`) is a `pub(crate)` control enum that is never formatted - it only selects the next step of a loop (`src/hook/main_thread.rs:822`, `src/core/executor/mod.rs:761`) |
| No new ignored test | OK | the nine ignored tests are the parent's nine; the lane adds none |
| Print macros | OK | none added |
## Review status

| Stage | Verdict | Note |
|---|---|---|
| Architecture critique, rounds 1-3 | CHANGES_REQUESTED -> resolved | every finding became a binding requirement in `rulings.md`; the round-3 items I1, M1 and M2 are applied and verified in the tree (`impl.md` section 5) |
| Code review round 1 (`review_r1.md`, the diff `51ad7d8..d692b65`) | **APPROVED (Critical 0, Important 0, Minor 1)** | the one Minor (M1, the two untested request error paths) is closed by `cfd2c5e` |
| Code review delta (`review_r1b.md`, `d692b65..79335bc`) | **APPROVED (Critical 0, Important 0, Minor 0)** | the delta is one file, `src/hook/main_thread.rs`, test code only; every hunk header is inside `mod tests` |
| Triage | not needed | no Critical or Important finding was open at either review |
| Tester round 1 (`test_r1.md`) | **GREEN** | the gate on `d692b65` and on `cfd2c5e`, every ledger red replayed verbatim, ten of ten own mutations caught, M-B1/M-B2/M-B3 done |
| Tester round 2 (FU-T1) | **GREEN** | the three gates on `79335bc`: fmt 0, clippy 0, lib 1050 running / 1041 passed / 0 failed / 9 ignored, `ipc_roundtrip` 7 passed |

No CONFIRMED Critical or Important item is open, and the one Minor is closed in the tree.

## Docs and hygiene

| Item | State |
|---|---|
| `README.md` module tree | `README.md:92` gains `platform/message_loop.rs` - the only README change |
| `CHANGELOG.md` | one entry under `## [Unreleased]` -> `### Fixed` (`CHANGELOG.md:782`), at `:1195-1200`, citing "roadmap item 3.4, FU-1": a main-thread panic no longer leaves the keyboard hook installed while the bounded stops run |
| Book pages | **none edited** - `git diff --stat master...HEAD -- book` is empty. The book-sync list for the phase sync is `impl.md` section 10, with the code anchors I re-checked on HEAD (the Phase 1 harness row, R-7, the shared wait and pump, `MainThreadHandle::reload`, FU-1, the lexical installer scan, the D10 property, the purity-scan replacement of the roadmap's literal grep, `architecture.md` and `gaps.md`) |
| Default config | untouched - no config meaning changed in this lane (`src/config/` is not in the diff) |
| Commit subjects | `<Area>: <what>` throughout: the twelve cut commits (`Scan:`, `Platform:`, `Executor:`, `MainThread:`, `Engine:`, `App:`) and the tester's `Tests: main thread: ...` |
| Commit trailers | all 14 commits carry `Co-Authored-By: Claude <model> 5.5 <noreply@anthropic.com>` - twelve name `MiniMax-M4` (the developer) and two name `MiniMax-M3.1-Flash` (the tester). The model named is the model that wrote the commits, and the same names are what `master`'s own trailers carry. The reviewer's open question 4 asks the phase to settle the naming convention; I do not treat it as a defect |
| Branch hygiene | 14 commits, one branch from `master`, no merge, no push, no tag, no release, one worktree, working tree clean |
| No merge commit | the merge into `master` is the lane's merge step, after this verdict |

## Technical debt

Everything the lane pushed out is recorded, not lost:

| Item | Where it is recorded |
|---|---|
| FU-W1 - the stale INFO-rule comment at `src/logging/writer.rs:228-230` | `phase-3/follow-ups.md` (lane 1); `src/logging/writer.rs` is **not** in this lane's diff, so the comment is untouched |
| FU-S1 - three scans that keep their own line-based helper | `phase-3/follow-ups.md` (lane 2, critic M3); `src/hook/keyboard_hook_callback.rs`, `src/system/system_function.rs` and `src/hook/watchdog/mod.rs` are **not** in this lane's diff, so all three are untouched |
| FU-O1 - the claim-by-key ambiguity of the KS-25 check | `phase-3/follow-ups.md` (lane 2, critic O1) and `<orch>/p3-3.2-seq-chord-matching/notes-from-lane-2.md` - **the file exists** (I checked) |
| FU-B1 - `book/src/architecture.md:370` says twelve counters | `phase-3/follow-ups.md` (lane 1), owner: the book sync. `book/` is untouched by this lane |
| FU-B2 - the 100,000-binding test depends on CPU speed | `phase-3/follow-ups.md` (lane 1); that test is not in this lane's diff |
| FU-G1 - the R19w bench gate is vacuous as built | `phase-3/follow-ups.md` (lane 1 -> lane 3); `src/bench.rs` is not in this lane's diff, so the lane did not touch it |
| FU-P1 - the load-time warning for a Tap and a Hold with different terms | `impl.md` section 11 (lane A) |
| FU-S2 - the watchdog keeps its own wait and ranged pump | `impl.md` section 11 |
| FU-S3 - `scan::code_lines` is line-oriented; a call built by macro concatenation stays out of reach | `impl.md` section 11 |
| FU-E1, FU-T1 | **closed in this lane** by `cfd2c5e` and `79335bc`; `phase-3/follow-ups.md` marks FU-E1 CLOSED and FU-T1 in scope of lane 2 |
| The counting-allocator clause and `CompiledBindings` of roadmap item 3.4 | open by the cut's own ruling, for a later lane of item 3.4 |
| M-C1, the owner's daemon check | open for the owner's batch and Checkpoint 3 |

## Problems

**None that block the merge.** The following are recorded for the orchestrator, none of them a reason to
withhold the verdict:

1. **The red-first evidence of C1 is weaker than the cut claimed** - two of the four planted installer
   calls were already red (or panicking) on the parent, so a parent-replay of C1 alone does not prove the
   lexer fix. The discriminating pair is in the tester's report and in `impl.md` section 2, and the fix
   itself is proved by the *inside a block comment* case, which is green on HEAD and red on the parent.
   Owner: none - the lane's evidence is honest and complete; note it in the phase's confidence in C1.
2. **The commit trailers name `MiniMax-M4` and `MiniMax-M3.1-Flash`**, while `CLAUDE.md` and
   `docs/WORKFLOW.md` write the example as `Opus` / `Sonnet`. The names are accurate for who wrote the
   commits and match `master`'s own trailers, so I do not treat it as a defect. Owner: the orchestrator,
   to settle the convention for the phase (the reviewer raised it as open question 4).
3. **Roadmap item 3.4 is not closed by this merge** - the counting-allocator clause and `CompiledBindings`
   stay open by the cut's ruling. The book sync should not mark item 3.4 as done on this merge.
4. **M-C1 stays open** - the owner's daemon check (typing, `swch off`/`on`, a `Sequence` with a `Delay`,
   a `Launch`, an `OpenUrl`). No agent may run the daemon or a hook, so it belongs to the owner's batch.

## Positives

- The shared wait and pump is a pure extraction: both loops keep their flags, their wake ids, their
  `WM_QUIT` meaning and their order, the executor's closing mode still runs through the same single wait,
  and the watchdog keeps its own wait and ranged pump.
- The FU-1 guard is the cleanest part of the lane: declared exactly where ruling M6 puts it, with a
  scan that pins that nothing sits between `hook.install()?` and the guard, and with `uninstall_with`'s
  swap-before-remove making the second call provably free - so the guard cannot panic in `Drop`.
- The KS-25 collector appends at the push and nowhere else, which is the property that makes the check
  independent of the order in which `on_timer` removes records and pushes actions; the pairing by key
  and press number survives the crossed order of the two-key `tap_double_tap` case.
- `code_lines` is a real lexer with a unit test per rule, and `every_source_line_yields_one_entry`
  pins the invariant every migrated scan depends on when it indexes the vector by line number.
- The Delay test's retry is honest: earliness stays a hard per-gap invariant, so only lateness noise is
  absorbed - it does not hide a tick-granular timer.
- The tester found a real defect in the cut's own claim (the three error paths) and closed it, and found
  a test that could hang the gate of five later lanes and bounded it. Both were done in test-only
  commits on the lane branch, with no production line touched.

## Notes for later lanes

- Lane 3 (`p3-3.2-seq-chord-matching`) rewrites `src/engine/gestures.rs` and inherits the KS-25
  collector; it is also the owner of FU-O1 (one synthetic config) and FU-G1.
- Lane 4 (`p3-3.1-input-module`) owns FU-S1 and its own `SendInput(` scan.
- The phase book sync owns FU-B1 and the seven book rows of `impl.md` section 10; the item 3.4 rows
  (R-7, the shared wait and pump, `MainThreadHandle::reload`, FU-1, the installer scan, the Phase 1
  harness row, the D10 property, the purity-scan replacement of the literal grep) close there, not here.
- The five lanes after this one inherit a main loop whose twin reports in 6 s instead of hanging, and a
  `engine::properties` that takes 16.9-21.4 s instead of 4.4 s - both inside the cut's stop rules.

## Merge readiness

**The lane is ready for `git merge --no-ff` into `master`.**

- The branch is `refactor/core-groundwork` at `79335bc`, cut from `master` at `51ad7d8`, with 14 commits
  that are exactly this lane's work (12 cut commits C1-C12 plus two test-only commits by the tester).
  Nothing else is on it; `master` and `origin/master` are still at `51ad7d8`; nothing is merged, pushed,
  tagged or released.
- The gate is green **on the lane HEAD in my own run** (fmt 0, clippy 0, lib 1041 passed / 0 failed /
  9 ignored, `ipc_roundtrip` 7 passed). The merge itself is a clean `--no-ff` of a branch that adds
  files and edits files only (no rename, no mode change, no submodule), so the merge result is the
  lane's tree plus `master`'s - and `master` is the lane's parent, so the merge result is the lane's
  tree. I cannot run the gate on the merge commit without merging, which is not my step; the merge step
  must run the three gates on the merge commit before the push.
- The merge message and the trailer follow the house form (`Merge branch 'refactor/core-groundwork': ...`
  plus the `Co-Authored-By` trailer). Only the merge step pushes.
- Two things to carry into the merge step: **do not mark roadmap item 3.4 as done** (the counting
  allocator and `CompiledBindings` stay open), and **keep M-C1 on the owner's list** before Checkpoint 3.
