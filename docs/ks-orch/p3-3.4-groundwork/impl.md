# IMPL: p3-3.4-groundwork - Core groundwork

Lane: Phase 3, lane 2 of roadmap item 3.4. Branch `refactor/core-groundwork`, cut from `master` at
`51ad7d86cc5f17d53909a2f34613b2612d47338b`; `master` and `origin/master` are still at that sha.
HEAD: `d692b651a7b654c5fe15ef2942600b0a9174be6e`, twelve commits C1-C12, working tree clean.
Cut: `<orch>/p3-3.4-groundwork/cut.md` revision 3 with the orchestrator's rulings on the round-3 critique
(`rulings.md`, "Rulings on the round-3 critique") applied. No merge, no push, no tag, no release.

## 1. What landed

| # | sha | Subject | Red-first kind |
|---|---|---|---|
| C1 | `ef819b2` | `Scan: one lexical helper for the source scans` | compile red on the parent; four planted installer calls |
| C2 | `fa17144` | `Platform: one wait and one pump for the main loop and the executor` | three scans, red on the parent |
| C3 | `9939b56` | `Executor: share the loop's wait and pin MWMO_INPUTAVAILABLE` | mutation M-FLAG on the C3 tree |
| C4 | `7b8f391` | `MainThread: one send-and-wake helper for the handle's requests` | new API (compile red) on the parent |
| C5 | `1024a83` | `Executor: record why no post can reach a reused thread id` | none: a comment |
| C6 | `99020e7` | `Engine: count the press-symmetry scripts and pin the 10,000 requirement` | assertion red on the C6 tree |
| C7 | `f2f2e0d` | `Engine: run the press-symmetry properties at 556 seeds` | none: C6's test turns green |
| C8 | `f8705d0` | `Engine: attribute every gesture fire to its press (KS-25)` | mutations P1, P2, P3, M-REP on the C8 tree |
| C9 | `ea85ffb` | `Engine: a scripted property for the swallowed repeat with no record` | mutation X4 on the C9 tree |
| C10 | `13b0aa0` | `Engine: a purity scan for the decision core` | five planted names on the C10 tree |
| C11 | `f974ed7` | `Executor: make the Delay deadline test robust` | mutation M-TICK on the C11 tree |
| C12 | `d692b65` | `App: remove the keyboard hook on every exit path (FU-1)` | new API (compile red) on the parent |

### C1 - `Scan: one lexical helper for the source scans` (`ef819b2`)

`src/scan.rs` gains `code_lines`, a small lexer over the whole text: line comments, nested block comments,
strings that span lines, raw and byte and C strings, character literals, and lifetimes that stay code. It
yields exactly one entry per source line, so an index on the code is a line number of the file;
`integration_sources` reads `tests/` recursively; `cfg_not_test_block` takes the text and balances braces on
code lines; `code_of` is gone. Migrated: `hook::installer` (its `tests/` scan too), `platform::clipboard`
(its raw matching for `tests/` and doc fences stays), `data::sequence`, and `logging` (`fn_lines` and the
hook-path `log::` scan). Consequence, stated in the commit body: a `log::` that appears only in a comment or
a string of a hook-path function no longer fails that scan; a macro call or a `use log::` still does. No line
of the tree changes verdict.

### C2 - `Platform: one wait and one pump for the main loop and the executor` (`fa17144`)

`src/platform/message_loop.rs` holds one `wait` and one `pump` (both `#[inline]`, stateless) and `Pumped`;
`MainThread::run` and the executor's `run_loop` call them and their local `pump` functions are deleted. A wake
message is consumed, so only the messages posted behind it stay queued for the next pump after the caller's
drain. The watchdog keeps its own wait and its ranged pump. The flag type is
`MSG_WAIT_FOR_MULTIPLE_OBJECTS_EX_FLAGS`, the `windows` 0.62.2 name. The two run-shape scans and
`macros_never_sleep_or_block_in_a_wait` now read code lines and look for `message_loop::wait(`.
`README.md` gains the module in its tree.

### C3 - `Executor: share the loop's wait and pin MWMO_INPUTAVAILABLE` (`9939b56`)

The executor's one wait moves into `wait_for_work`, which the loop and a new real-thread test both call, so
the test exercises the production flags and not a copy of them. The test owns its thread, its queue and its
own message-only window: it posts the executor's `WAKE` and a `WM_CLOSE` behind it, waits, pumps, and checks
that the `WM_CLOSE` was dispatched without more input. No executor is started, no hook is installed and
nothing is injected. The end of the loop thread is waited for with a bound, so a wrong flag fails the
assertion instead of hanging the suite.

### C4 - `MainThread: one send-and-wake helper for the handle's requests` (`7b8f391`)

`set_enabled`, `reload` and `request_reinstall` share `send` (queue, then wake) and `answer` (wait up to
`REPLY_TIMEOUT`). Same channel, same order, same timeouts, same three errors (`Busy`, `ShuttingDown`,
`NoAnswer`); `request_exit` and `wake_for_hidden_input` send no request and are unchanged.

### C5 - `Executor: record why no post can reach a reused thread id` (`1024a83`)

A doc-comment paragraph on `ExecutorHandle::wake`, no code change: every post to the executor's thread runs
on the main thread before the executor is detached (`AttachedExecutor::stop` and the order of `App::run`), and
after a mid-session death the open join handle (`join: Some(join)`) keeps the thread id reserved, because
Windows does not reuse a thread id while a handle to the thread stays open (Raymond Chen, The Old New Thing,
2014-08-22). The roadmap row closes at the phase book sync, not here.

### C6 - `Engine: count the press-symmetry scripts and pin the 10,000 requirement` (`99020e7`)

`SYMMETRY_SEEDS` and `seeds_of(mode)`; `run_all` iterates `0..seeds_of(mode)`. The value is still 64, so no
script changes in this commit: the new test
`the_press_symmetry_properties_run_at_least_ten_thousand_scripts` pins the requirement of roadmap item 3.4 and
fails until C7 raises the count.

### C7 - `Engine: run the press-symmetry properties at 556 seeds` (`f2f2e0d`)

`SYMMETRY_SEEDS = 556`: 2 properties x 9 configs x 556 seeds = 10,008 scripts. The generator is seeded per
(config index, seed), so seeds 0..63 keep the scripts they had and the other five properties, which stay at
`SEEDS = 64`, are byte-identical.

### C8 - `Engine: attribute every gesture fire to its press (KS-25)` (`f8705d0`)

`Gestures` collects, `#[cfg(test)]`, the identity (key, arming number) of every record a fire consumed,
appended where the fire pushes its action and nowhere else, so a re-arm appends nothing; `record_ids` and
`take_fires` are the two accessors, `Engine::gesture_record_ids` and `Engine::take_gesture_fires` the engine
side. `Step` carries `armed`, `fired_tokens` and `consumed`, `steps()` is new, `push_step` moves the three
vectors out with `std::mem::take`. `check_one_gesture_per_press` with `GestureCheck` pairs each marker fire
with the consumed identity its binding's keys accept (smallest press number, then smallest arming number),
chains press numbers across a DoubleTap window's re-arm, and fails with the unresolved, still-waits or
already-fired message. The marker rewrite lives in `properties.rs` only; a repeat step's tokens are tainted, so
a timer armed on an auto-repeat cannot fire an action that does not repeat. Five new tests.

### C9 - `Engine: a scripted property for the swallowed repeat with no record` (`ea85ffb`)

The D10 path of roadmap item 2.5 as a property: for the nine configs and 16 seeds, with the `Alt+Shift`
blocker in front, LAlt down, LShift down unseen, a filler key down and up, a delay, LShift up unnoticed, then
LShift down and up, both swallowed. The order of the middle steps is load-bearing: a decided key event after
`up_unnoticed` clears the stale flag. `check_nothing_stuck` and `check_no_lone_key_up` are on.

### C10 - `Engine: a purity scan for the decision core` (`13b0aa0`)

`engine::tests::the_decision_core_names_no_lock_thread_unsafe_log_or_clock` reads every `.rs` file directly
under `src/engine` minus `testing.rs`, `scenarios.rs` and `properties.rs`, over `scan::code_lines` and
`scan::production_lines`, and fails on `Mutex`, `RwLock`, `thread::`, `unsafe`, `log::` and `Instant::now`;
the one allowed line is the `#![forbid(unsafe_code)]` attribute itself. It replaces the roadmap's
`rg "Mutex|thread::|unsafe" src/engine` acceptance line, which cannot pass literally.

### C11 - `Executor: make the Delay deadline test robust` (`f974ed7`)

`a_delay_ends_within_a_few_ms_of_its_deadline` keeps its three cases and its 5 ms median bound and now runs
the whole measurement up to three times; it passes if any attempt has all three medians below 5 ms, and
`gap >= wanted` (a Delay that ends early) stays a hard invariant in every attempt. The new pure test
`a_delay_plan_arms_the_timer_for_its_deadline` pins the `Arming` and the deadline `arm` sets with a table of
`(next, now)` rows and no clock.

### C12 - `App: remove the keyboard hook on every exit path (FU-1)` (`d692b65`)

`HookGuard<'a, I: Installer>` removes the three hooks in `Drop` when it is still armed, logs a warning and
never panics. In `App::run` it is the first statement after a successful `hook.install()?`, declared after
the executor guard, the watchdog and the control window, so an unwind drops it first; the two paths that
remove the hooks themselves call `guard.disarm()`. Three guard tests and the declaration-order scan
`the_guard_is_declared_after_what_it_must_precede`. `CHANGELOG.md` gains the one **Fixed** entry of the lane.

## 2. The red-first ledger

One criterion for every row (ruling I1 of the round-2 critique): the tree named holds both the mutation site and
the test that observes the red. Every mutation was applied, run, recorded and reverted; no commit carries one.

### C1 - compile red on the parent, then the four planted installer calls

Compile red, parent tree, the `code_lines` unit tests written before the helper:

```
error[E0425]: cannot find function `code_lines` in this scope
```

The cut (9.3) asks for the parent's verdict and HEAD's verdict for each planted case. I re-ran the four cases on
the final HEAD and on the parent in a temporary worktree at `51ad7d8` (removed afterwards; the repository's
worktree list is back to one entry and the tree is clean), so that the texts below are the ones this report
carries. The plants are temporary and were reverted; the installer scan reads every source of `src` and of
`tests/`:

- `src/data/vk_name.rs`: a call after a `'"'` character literal on the same line;
- `src/data/vk_name.rs`: a call on the closing line of a string that spans two lines;
- `src/data/vk_name.rs`: a call after a block comment on the same line;
- `src/data/vk_name.rs`: a call inside a block comment (the direction in which the parent's defect is a false red);
- `tests/ks_plant/nested.rs`: a new nested integration test file naming a call.

Parent (`51ad7d8`), without the nested file:

```
thread 'hook::installer::tests::the_hook_installers_are_compiled_out_of_the_tests' panicked at src\hook\installer.rs:575:9:
2 installer calls a test build compiles:
  src/data/vk_name.rs:344: /* a block comment */ let _ = windows::Win32::UI::WindowsAndMessaging::SetWindowsHookExW;
  src/data/vk_name.rs:349: /* windows::Win32::UI::WindowsAndMessaging::SetWindowsHookExW */
```

Parent with the nested file - the parent's test does not report, it panics:

```
thread 'hook::installer::tests::the_hook_installers_are_compiled_out_of_the_tests' panicked at src\hook\installer.rs:541:55:
read an integration test: Os { code: 5, kind: PermissionDenied, message: "Access is denied." }
```

HEAD (`d692b65`), all plants:

```
thread 'hook::installer::tests::the_hook_installers_are_compiled_out_of_the_tests' panicked at src\hook\installer.rs:576:9:
3 installer calls a test build compiles:
  src/data/vk_name.rs:333: let _ = ('"', windows::Win32::UI::WindowsAndMessaging::SetWindowsHookExW);
  src/data/vk_name.rs:339: second"; let _ = windows::Win32::UI::WindowsAndMessaging::SetWindowsHookExW;
  src/data/vk_name.rs:344: /* a block comment */ let _ = windows::Win32::UI::WindowsAndMessaging::SetWindowsHookExW;
integration tests that reach a hook:
  C:\projects\switch-rs\tests\ks_plant\nested.rs:4: let _ = windows::Win32::UI::WindowsAndMessaging::SetWindowsHookExW;
```

| Planted call | Parent (`51ad7d8`) | HEAD (`d692b65`) |
|---|---|---|
| after a `'"'` character literal | green: the call is missed | red at `vk_name.rs:333` |
| after a string that spans lines | green: the call is missed | red at `vk_name.rs:339` |
| after a block comment | **red already** at `vk_name.rs:344` | red at `vk_name.rs:344` |
| inside a block comment | **red** at `vk_name.rs:349` (false positive) | green |
| in `tests/<dir>/<file>.rs` | **panics** at `installer.rs:541:55` | red, under `integration tests that reach a hook` |

Deviation, recorded here because the cut predicts otherwise: the cut expects all four cases to stay green on the
parent. Two do. The block-comment case does not: the parent's `code_of` keeps block-comment text as code, so it
never misses a call that follows a comment, and its block-comment defect is the opposite direction - a call
inside a block comment is a false red on the parent and green on HEAD. The nested-file case does not stay green
either: the parent's flat `read_dir(tests)` hands the directory entry to `read_to_string`, which fails, so the
parent's test panics instead of reporting. The body of commit C1 states the prediction ("the four planted
installer calls stay green on the parent"); this report carries the observation. Fix rounds add commits and
never amend, so the body stays as written.

### C2 - three scans, red on the parent

Tree: the parent (`51ad7d8`), which holds the two offenders and none of the three tests. Real reds:

```
only_the_message_loop_and_the_watchdog_wait
2 waits outside the message loop and the watchdog:
  src/core/executor/mod.rs:736: MsgWaitForMultipleObjectsEx(
  src/hook/main_thread.rs:824: MsgWaitForMultipleObjectsEx(
src/platform/message_loop.rs names the wait 0 times, not once

both_loops_wait_for_all_input_including_queued_input
src/hook/main_thread.rs waits once through the helper: []

the_main_loop_waits_once_and_never_sleeps
MainThread::run waits or sleeps of its own: ["                MsgWaitForMultipleObjectsEx("]
```

The one-wait scan also asserts the count per allowed file (ruling M2 of round 1): exactly one
`MsgWaitForMultipleObjectsEx(` in `src/platform/message_loop.rs` and exactly one in
`src/hook/watchdog/mod.rs`, over production lines, so the watchdog's two test-only waits are not counted.

### C3 - mutation M-FLAG on the C3 tree

Tree: the C3 tree, which holds both the mutated flag (inside `wait_for_work`, which C3 adds) and the test.
Mutation: the flag replaced by the zero value `MWMO_DEFAULT` stands for. Real red:

```
the WM_CLOSE posted behind a WAKE was not dispatched within 1 s
```

The main loop's twin stays green. Deviation: `MWMO_DEFAULT` is not a name in `windows` 0.62.2, so the mutation
uses `MSG_WAIT_FOR_MULTIPLE_OBJECTS_EX_FLAGS(0)`; the flag type of the cut's 7.1 sketch is spelled
`MSG_WAIT_FOR_MULTIPLE_OBJECTS_EX_FLAGS` in the code for the same reason.

### C4 - new API, compile red on the parent

Tree: the parent, which holds the three one-line bodies and no helper. Real red:

```
error[E0599]: no method named `send` found for reference `&MainThreadHandle` in the current scope
error[E0599]: no associated function or constant named `answer` found for struct `MainThreadHandle` in the current scope
```

Deviation: the cut predicts `error[E0425]: cannot find function 'answer' in this scope` for the second; the
real red is E0599, because `answer` is an associated function of `MainThreadHandle` and not a free function.

### C5 - none

A comment; the red-first kind is N/A, as the cut says.

### C6 - assertion red on the C6 tree

Tree: the C6 tree, which holds the test and still has `SYMMETRY_SEEDS = 64`. Real red:

```
the press-symmetry properties run 1152 scripts; roadmap item 3.4 asks for at least 10000
```

at `src/engine/properties.rs:485:5` (2 x 9 configs x 64 seeds).

### C7 - none

C6's test turns green. The timings are in section 3.

### C8 - mutations P1, P2, P3 and M-REP on the C8 tree

Tree: the C8 tree, which holds both the mutated lines (`src/engine/gestures.rs`, `src/engine/mod.rs`, which no
earlier commit changes) and the tests that observe the reds. Every mutation was reverted.

**P1** - a Hold left to its timer also fires at the key-up:

```
scenario: up RShift at +3259 ms: Text(<12 chars>) fired for press 0x00A1/4, which still waits in the engine after the step; a press fires at most one of its Tap, Hold and DoubleTap (KS-25)
context: config gestures, seed 26, Strict mode, Checked oracle
```

**P2** - the Tap that waits for its DoubleTap window also fires at the key-up:

```
scenario: up CapsLock at +199 ms: 1 gesture fires but only 0 presses were resolved in this step; a press fires at most one of its Tap, Hold and DoubleTap (KS-25)
context: config tap_double_tap, seed 0, Strict mode, Checked oracle
```

**P3** - the key-up's fire is extended twice:

```
scenario: up CapsLock at +1898 ms: press 0x0014/5 already fired Text(<12 chars>); Text(<12 chars>) fired for it again; a press fires at most one of its Tap, Hold and DoubleTap (KS-25)
context: config gestures, seed 0, Strict mode, Checked oracle
```

**M-REP** - `if !was_repeat` becomes `if true`, so a repeat arms a gesture:

```
scenario: advance 1000 ms to +1649 ms: fired [PressKey(VIRTUAL_KEY(160))] from a timer armed on an auto-repeat; only [PressKey(VIRTUAL_KEY(37))] may fire on one
context: config gestures, seed 0, Focus mode
```

Notes:

- P1's real values (`0x00A1/4`, config `gestures`, seed 26) differ from the cut's predicted `0x00A0/7`; the
  message kind is the predicted still-waits one. P2's real red is the predicted unresolved message and P3's the
  predicted already-fired one, as the round-2 ruling requires.
- P3's real values, which the cut asks for: `vk = 0x0014`, press number `5`, marker `Text(<12 chars>)`.
- The maxima the cut asks for (8.3.3), measured with temporary instrumentation over the 10,584 checked scripts
  and reverted: the largest step carried **3** marker fires, **3** consumed identities and **3** gone records,
  and the largest **surplus was 0**. The 8-fires bound of `MAX_GESTURE_FIRES` was never reached.
- `two_keys_released_inside_their_windows_fire_once_each` pins the two-key case through the check's verdict,
  not through the press numbers themselves: the numbers are internal to `GestureCheck`, and an inherited press
  number is the only way both fires pass. The step's `consumed` is the pair the cut predicts,
  `[(0x0014, 4), (0x00A0, 3)]`.
- The optional reproduction of revision 2's rule (append at the removal, pair by index) for the two-key case was
  **not** reproduced. The cut makes it evidence and not a gate; the test's own job is to keep the case green.

### C9 - mutation X4 on the C9 tree

Tree: the C9 tree, which holds the plant and C9's property. Mutation: the `mark_repeat_suppressed` call dropped
at the swallowed repeat. Real red:

```
scenario: up LShift at +0 ms: Windows got a lone key-up of LShift
context: config default, seed 0, D10 script
```

### C10 - five planted names on the C10 tree

Tree: the C10 tree, which holds the plants in `src/engine/keys.rs` and C10's scan. Each name was planted in
`KeyState::new`, one at a time, and reverted; every red names the file, the line and the token:

```
src/engine/keys.rs:90: names Mutex
src/engine/keys.rs:90: names thread::
src/engine/keys.rs:90: names log::
src/engine/keys.rs:90: names Instant::now
src/engine/keys.rs:90: names unsafe
```

Deviation: the cut's list plants `unsafe {}`. A literal `unsafe` block does not compile under the module's
`#![forbid(unsafe_code)]` (`error: usage of an 'unsafe' block`, `251 | #![forbid(unsafe_code)]`), so the scan
cannot be reached and the red cannot be observed. The token was planted as the raw identifier
`let r#unsafe = 0;`, which compiles and carries the token. The scan is green on the clean tree.

### C11 - mutation M-TICK on the C11 tree

Tree: the C11 tree, as the round-3 ruling I1 requires: the C10 tree's test makes one pass and cannot produce
the row's red, and C11 does not change the mutation site. Mutation: in `DelayTimer::arm`, the deadline rounded
up to the next multiple of 15.625 ms, the recorded deadline included. Both of C11's tests go red.

The pure test `a_delay_plan_arms_the_timer_for_its_deadline`:

```
assertion `left == right` failed: arm(At(Instant { t: 4611872243.996302203s }), Instant { t: 4611872243.946302203s })
  left: Some(Instant { t: 4611872244.008802203s })
 right: Some(Instant { t: 4611872243.996302203s })
```

at `src\core\executor\mod.rs:1178:13`.

The real-clock test `a_delay_ends_within_a_few_ms_of_its_deadline`, in all three attempts:

```
no attempt had every median below 5ms:
attempt 1:
Delay(5) ended 10.984ms late in the median
Delay(20) ended 11.6497ms late in the median
Delay(50) ended 12.985ms late in the median
attempt 2: Delay(5) 10.9382ms, Delay(20) 11.6329ms, Delay(50) 12.8147ms
attempt 3: Delay(5) 11.0055ms, Delay(20) 11.5889ms, Delay(50) 12.9091ms
```

### C12 - new API, compile red on the parent

Tree: the tree with the tests and the call site present and the guard's definition removed. Real red:

```
error[E0433]: cannot find type `HookGuard` in this scope
  --> src\core\app.rs:251:25
    |
251 |         let mut guard = HookGuard::new(hook, &installer::SYSTEM);
    |                         ^^^^^^^^^ not found in this scope
```

the same error at `src\core\app.rs:510:26`, `:534:29` and `:581:26` (the three guard tests), then

```
error: could not compile key-switch-rs (lib test) due to 4 previous errors; 1 warning emitted
```

The line numbers are those of the mutated tree, not of HEAD.

## 3. Measurements

`cargo test --locked --lib engine::properties -- --test-threads=1`, dev profile:

| Tree | Tests | Time |
|---|---|---|
| parent `51ad7d8` (the cut's own measurement, section 4) | 7 | 4.37 s |
| C6 tree, `SYMMETRY_SEEDS = 64` (the parent's scripts plus the count test) | not recorded | 4.57 s |
| C7 tree, `SYMMETRY_SEEDS = 556` | not recorded | 16.27 s |
| C8 tree, 556 seeds with the KS-25 check on | 13 | 17.67 s |
| HEAD `d692b65` | 14 | **20.02 s** |

HEAD is inside the cut's 30 s stop rule (8.2); the seed count stays at 556, as the cut requires. The added time
is test-only: the KS-25 check runs on 10,584 scripts (the 10,008 symmetry scripts and the 576 of its own
property), and C9 adds 9 x 16 = 144 short D10 scripts.

Other runs on HEAD:

- `cargo test --locked --lib core::app::tests --`: 9 passed, 0 failed.
- the lib holds 1,048 tests in all (the filtered-out counts of the runs above agree).
- every `engine::` test passes in 6.64 s when the tests run concurrently (measured on the C8 tree).

## 4. Deviations from the cut

1. **C1, the planted cases.** The block-comment case is already red on the parent and the nested-file case makes
   the parent panic, where the cut predicts green for both. Details and texts in section 2.
2. **C4, the `answer` red.** The real compile error is E0599, not the predicted E0425.
3. **C3, the flag mutation.** `MWMO_DEFAULT` is not a name in `windows` 0.62.2, so M-FLAG used
   `MSG_WAIT_FOR_MULTIPLE_OBJECTS_EX_FLAGS(0)`, and the flag type in the code is spelled
   `MSG_WAIT_FOR_MULTIPLE_OBJECTS_EX_FLAGS` rather than the cut sketch's `MSGWAIT_FLAGS`.
4. **C10, the `unsafe` plant.** A literal `unsafe {}` cannot compile under the module's
   `#![forbid(unsafe_code)]`, so the token was planted as the raw identifier `r#unsafe`; the compile error of
   the literal plant is recorded in section 2.
5. **C8, P1's values.** The real red names press `0x00A1/4` in config `gestures`, seed 26, where the cut
   predicts `0x00A0/7`; the message kind is the predicted one.
6. **C8, the two-key test.** It pins the press numbers through the check's verdict, because they are internal
   to `GestureCheck`; the optional reproduction of revision 2's red was not made.
7. **C12, the ordering test.** Its `Recorder` reports `FakeInstaller::keyboard_counts()`, not a call count:
   `take_calls()` clears the record, and `src/hook/installer.rs` is outside the touch set. Both recorders
   report `[0]`, which is what the ordering proof needs - the guard's unhook call is already recorded and left
   no hook installed.
8. **Anchors.** The cut's anchors at `51ad7d8` moved in `src/core/executor/mod.rs`, which C2, C3 and C5 change:
   `DelayTimer::arm` is at `:504` (cut: `:491`), `plan` at `:487` (cut: `:474`), `Arming` at `:463`,
   `DelayTimer` at `:455`, `wait_for_work` at `:777`, the two Delay tests at `:1107` and `:1143`.
9. **The C7 timing.** The 4.57 s at 64 seeds was measured on the C6 tree, not on the parent; the cut's own
   parent measurement is 4.37 s. Both are recorded above.

Implementation notes that are not deviations:

- `resolved` in `GestureCheck::examine` is the loop index (`for (resolved, marker) in fires.iter().enumerate()`),
  which is what `clippy::explicit_counter_loop` asks for.
- `GestureCheck` keeps `press_no` and `fired_presses` in `HashMap`s and reuses one `after_ids` scratch vector on
  `Scenario`, swapped with `records_seen`, to keep the per-step cost small.
- `VIRTUAL_KEY(id.0)` is constructed in test-only harness code to call `KeySpec::accepts`, the way the engine's
  own match does; coding principle 7's boundary rule is about production paths.
- The pure Delay test pins the `Arming` variant through a `kind` helper and the deadline through `timer.armed`,
  so it covers `plan` and `arm` without a clock.

## 5. The round-3 critique items

| # | Ruling | What this lane did |
|---|---|---|
| I1 | The `M-TICK` row names the **C11 tree** | The mutation was planted and run on the C11 tree; both of C11's tests went red (section 2). The acceptance line "the delay test still fails on a planted wait on the system tick" is therefore proven for the test C11 ships. |
| M1 | Either define the third situation of the `unresolved` message in step 3 and name all three in the coverage sentence, or state in one sentence why only two are reachable | The cut's 8.3.3 takes the second option, and this report states it: a claimed identity that `records_seen` does not hold cannot occur, because every fire consumes a record that existed before its call and a step is one call (`testing.rs:624-645`, `:1005`), so every identity a fire site appends is one `records_seen` holds with a press number in `press_no`. The code defines the situation anyway: a claimed identity with no press number returns the `unresolved` message, and the claim's tie-break reads a missing number as `u32::MAX`, so it never panics. The two defensive paths that remain unexercised are a claimed identity still in `after` (still-waits) and a claimed identity whose press number already fired (already-fired). |
| M2 | Correct the anchor of `DelayTimer::arm` to `executor/mod.rs:491` | The cut carries `:491`, which is right at `51ad7d8`. On HEAD `arm` is at `:504`; the plant was made in `arm`, and the pure test pins what `arm` returns. |

The round-1 and round-2 rulings are applied as the cut delivers them: the guard is the first statement after a
successful `hook.install()?` and the scan asserts that nothing sits between the two (M6); the one-wait scan
asserts the count per allowed file (M2); `code_lines` yields exactly one entry per source line, pinned by
`every_source_line_yields_one_entry` (M5); the rewritten shape scan reads the next **non-empty** code entry
(M10); `Pumped::Wake`'s doc says the wake message is consumed (M9); the wait types come from
`windows::Win32::Foundation` with feature `Win32_Foundation` (M7); the backtracking bound is on the fires side
only (M4); `push_step` moves the three per-step vectors out, pinned by
`a_step_after_a_repeat_reports_no_armed_tokens` (O3); the collector appends only where a fire pushes its action
and the pairing is by key and press number (round-2 C1 and C2); P2's real red is the `unresolved` message at its
own key-up step (round-2 C1); the already-fired branch has an owner, P3 (round-2 O2).

## 6. What the cut asks the developer to report

- **Any other `try_send` plus `wake` pair in `src/hook/main_thread.rs`:** none. The only request-side pair is
  inside `send` - `self.requests.try_send(request(reply))` at `main_thread.rs:632` and `self.wake()` at `:637`.
  `request_exit` (`:654`) posts `WM_QUIT` and sends no request; `wake_for_hidden_input` (`:665`) calls `wake`
  alone; the other `try_send` calls (`:922`, `:928`, `:937`) are replies on the drain path and are followed by no
  wake.
- **The four planted installer cases, parent and HEAD:** section 2, C1.
- **The largest `fires`, `consumed`, surplus and `gone` over the checked scripts:** 3, 3, 0 and 3 (section 2, C8).
- **The parent and HEAD timings of `engine::properties`:** section 3.
- **P3's real `vk`, press number and marker:** `0x0014`, `5`, `Text(<12 chars>)` (section 2, C8).
- **M-TICK's real texts, both tests:** section 2, C11.
- **The coverage sentence on the unexercised paths:** section 5, M1.
- **The optional revision-2 reproduction red for the two-key case:** not reproduced; it is evidence, not a gate.
- **The real offender list of the one-wait scan:** section 2, C2.

## 7. The key path

Nothing of this lane runs on the key path:

- C1: `src/scan.rs` is a `#[cfg(test)]` module.
- C2: the same `MsgWaitForMultipleObjectsEx` and the same `PeekMessageW` loop in the same order, both
  `#[inline]`; no new allocation, lock, Win32 call, timer or wake-up; the hook callbacks are dispatched by the
  same `DispatchMessageW`.
- C3, C10, C11: tests.
- C4: the request path runs on the IPC and watchdog threads; the same `try_send` and the same
  `PostThreadMessageW`.
- C5: a comment.
- C6-C9: `#[cfg(test)]` only - `Gestures::record_ids` and `take_fires`, `Engine::gesture_record_ids`
  (`src/engine/mod.rs:707`) and `Engine::take_gesture_fires` (`:715`).
- C12: the guard is built after `hook.install()` and runs only in `Drop`.

No new dependency, no new Cargo feature, no new hook or raw-input registration, no change to
`hook::installer`. `src/hook/keyboard_hook_callback.rs` still names no `log::` outside its tests, and the
migrated scan enforces it.

## 8. Bench: the commands for the tester (M-B1)

The bench is an ignored test, is counted apart and is never a pass. **I did not run it.** The tester runs
three runs on P (`51ad7d8`) and three on H (`d692b65`) in one session; no owner presence is required
(`answers.md` Q5).

```
$env:KS_BENCH_OUT='<orch>/p3-3.4-groundwork/bench-p.md'; $env:KS_BENCH_LABEL='P'
cargo test --release --locked --lib bench::latency_bench -- --ignored --exact --test-threads=1
```

the same for `H`, and one further run per side with `$env:KS_BENCH_LOAD='1'` for R8. `KS_BENCH_OUT` receives
one Markdown table per run (`src/bench.rs:10-13`).

| Row | Rule |
|---|---|
| R7 | H p50 <= P p50 + 20 us; p99 <= 1.5 x P p99 + 50 us |
| R8 (`KS_BENCH_LOAD=1`) | the same rule as R7 |
| R13 | H R13 p50 <= H R7 p50 + 20 us |
| R14 | H R14 p50 <= H R14c p50 + 300 ns; p99 reported, not gated |
| R14c | the reference of R14 |
| R15 | evidence only |
| R12 | the reference of R16: reported, no regression against P |
| R16 | H R16 p50 <= H R12 p50 + 20 us, with R12 in the same run; p99 reported, not gated |
| R11's witness term | reported, unchanged |
| R19 family | p99 <= 100 us on H; p50 against this lane's own parent by D10's R4 rule; a row that did not exercise the title path is **NOT MEASURED** and excluded from every gate, and the tester reports that status explicitly instead of skipping it |
| every other row | no regression |

This lane sets no new latency bound, so it adds no row and needs no diagnostic probe; it changes no key-path
code, so every row is expected to sit inside the noise. A breach is a defect unless the results report
explains it.

## 9. Manual checks

- **M-C1** (owner, later batch): start the daemon, type, `swch off` / `swch on`, run a `Sequence` with a
  `Delay`, a `Launch` and an `OpenUrl` - nothing hangs, the macros run, the keys stay normal. Not run by me: I
  never run the daemon.
- **M-B1** (tester): the bench of section 8, three runs on P and on H in one session, with the comparison
  table in the results report.
- **M-B2**: 20 consecutive runs of
  `cargo test --locked --lib core::executor::tests::a_delay_ends_within_a_few_ms_of_its_deadline -- --exact`
  on HEAD, listed in `test_r1.md`.
- **M-B3**: the three gates on HEAD and `mdbook build book -d <orch>/p3-3.4-groundwork/book` as a link check;
  the lane edits no book page.
- The lane adds no ignored test. The ignored tests that exist are listed by the suite and were not run.

## 10. Docs and the book-sync list

- `README.md`: the module tree gained `platform/message_loop.rs` in C2 (`README.md:92`).
- `CHANGELOG.md`: one **Fixed** entry under `## [Unreleased]`, the FU-1 guard (C12). Nothing else in this lane
  is visible to a user or in the config, so there is no other entry and no `default_config.ron` change.
- The lane edits no book page. The book-sync list the phase applies (line numbers at `51ad7d8`, as the cut's
  section 13 gives them), with the code anchors on HEAD:

| Book anchor | What the sync records | Code anchor on HEAD |
|---|---|---|
| `book/src/roadmap.md:1008` | the Phase 1 harness row: timer fires are attributed to their press, repeats are checked through a timer chain | `src/engine/testing.rs:368` (`check_one_gesture_per_press`), `:1253` (`GestureCheck`); `src/engine/properties.rs:599` |
| `book/src/roadmap.md:1020` | R-7, closed | the doc paragraph on `ExecutorHandle::wake`, `src/core/executor/mod.rs` |
| `book/src/roadmap.md:1021` | the shared wait and pump, closed | `src/platform/message_loop.rs:20` (`Pumped`), `:34` (`wait`), `:49` (`pump`) |
| `book/src/roadmap.md:1025` | `MainThreadHandle::reload` and its two siblings share `send` and `answer` | `src/hook/main_thread.rs:627` (`send`), `:643` (`answer`) |
| `book/src/roadmap.md:1035` | FU-1, closed | `src/core/app.rs:77` (`HookGuard`), `:292` (the guard in `App::run`), `:311` and `:365` (`guard.disarm()`) |
| `book/src/roadmap.md:1040` | the lexical installer scan, closed | `src/scan.rs:118` (`code_lines`), `:41` (`integration_sources`), `:218` (`cfg_not_test_block`); `src/hook/installer.rs:510` |
| `book/src/roadmap.md:1043` | the D10 property coverage: the scripted property of C9 | `src/engine/properties.rs:779` |
| `book/src/roadmap.md:760` | the acceptance sentence `rg "Mutex|thread::|unsafe" src/engine` is replaced by the purity scan (Q3) | `src/engine/mod.rs:2105` |
| `book/src/architecture.md:26-30`, `:126-196` | the module table and the thread model: `platform/message_loop.rs` and the one wait and pump of the two loops | `src/platform/message_loop.rs` |
| `book/src/gaps.md:245`, `:280-289` | the test-coverage note and what no test exercises, where they name the executor's `MWMO_INPUTAVAILABLE` or the property coverage | `src/core/executor/mod.rs:777` (`wait_for_work`) and the pin test next to it |

## 11. Follow-ups (not in this lane)

- **FU-W1**: `src/logging/writer.rs:228-230` still describes when `counters::summary` warns; lane 1 made it
  warn when a warning counter is non-zero **or** `longest_callback >= SLOW_CALLBACK`. Left untouched.
- **FU-P1**: the load-time warning for a Tap and a Hold with different terms on one combo; lane A adds it.
- **FU-S1**: the three scans that keep their own line-based `non_test_lines`:
  `src/hook/keyboard_hook_callback.rs:1656` (used at `:1716`, `:1755`), `src/system/system_function.rs:362`
  (used at `:378`, `:436`) and `src/hook/watchdog/mod.rs:2816` (used at `:2869`, `:2886`, `:2914`, `:2944`).
- **FU-S2**: the watchdog keeps its own wait and ranged pump.
- **FU-S3**: `scan::code_lines` is line-oriented; a call built by macro concatenation stays out of reach.
- **FU-O1**: the claim-by-key ambiguity of the KS-25 check with a multi-key gesture group and a single-key
  gesture binding on one of its keys that both fire in one timer step; unreachable in this lane's nine configs,
  to be settled by one synthetic config in lane 3 (`p3-3.2-seq-chord-matching`).

## 12. Gate evidence on the final HEAD (`d692b65`)

- `cargo fmt --check`: exit 0.
- `cargo check --all-targets --locked`: exit 0.
- `cargo clippy --all-targets --locked -- -D warnings`: exit 0, no warning.
- `cargo test --locked --lib engine::properties -- --test-threads=1`: 14 passed, 0 failed, 20.02 s.
- `cargo test --locked --lib core::app::tests --`: 9 passed, 0 failed.
- Working tree clean; `master` and `origin/master` at `51ad7d86cc5f17d53909a2f34613b2612d47338b`; one worktree.

Each commit was verified when it landed with `cargo fmt --check`, `cargo check --all-targets --locked`,
`cargo clippy --all-targets --locked -- -D warnings` and the tests its diff touches; no pre-existing warning
was left in code this lane did not touch.

## 13. What was not run

The full `cargo test --locked` (the tester's), the bench and every other ignored test, `cargo test --release`,
`mdbook build`, the daemon, `swch`, any hook or raw-input registration, `SendInput` and any registry write.
No merge, no push, no tag, no release, no change to GitHub settings.

DONE
