# Code review: p3-3.4-groundwork @ d692b65

APPROVED (Critical 0, Important 0, Minor 1)

Branch `refactor/core-groundwork`, HEAD `d692b651a7b654c5fe15ef2942600b0a9174be6e`, parent `master`
`51ad7d86cc5f17d53909a2f34613b2612d47338b`. Twelve commits C1-C12, 16 files, +1859 / -243.
Reviewed through git only (`git show` / `git diff`), round 1.

## Gate: fmt ✅ · clippy ✅

- `cargo fmt --check` - exit 0.
- `cargo clippy --all-targets --locked -- -D warnings` - exit 0, no warning. The second run
  re-checked the crate (`Checking key-switch-rs v0.1.0`), so it is not a stale cache hit.

**The working tree was mutated by another actor during this review.** Between my first
`git status` (clean) and my first test batch, `src/core/executor/mod.rs:778` was changed on disk
from `MWMO_INPUTAVAILABLE` to `MSG_WAIT_FOR_MULTIPLE_OBJECTS_EX_FLAGS(0)` - the C3 `M-FLAG` plant -
and three worktrees (`wt-commits` at `9939b56`, `wt-head` at `d692b65`, `wt-parent` at
`51ad7d8`) appeared under the lane folder. On that mutated tree
`platform::message_loop::tests::both_loops_wait_for_all_input_including_queued_input` was red with
`src/core/executor/mod.rs waits for all input, queued input included:
message_loop::wait(timer.handle(), INFINITE, QS_ALLINPUT, MSG_WAIT_FOR_MULTIPLE_OBJECTS_EX_FLAGS(0))`.
**That red is the planted mutation, not a lane defect**: `git show d692b65:src/core/executor/mod.rs`
carries `MWMO_INPUTAVAILABLE`, and the same test is green on the clean tree (below). The tree was
clean again when the gate was re-run, and the gate and every test result below are from the clean
tree. Recorded here so that a tester's log showing this red is not read as a lane failure.

### Tests I ran (targeted, permitted by the brief; the full suite is the tester's M-B3)

All on the clean tree at `d692b65`, `--test-threads=1`, no ignored test run:

| Filter | Result |
|---|---|
| `platform::message_loop::tests::` | 2 passed, 0 failed |
| `core::executor::tests::` | 39 passed, 0 failed, 2 ignored |
| `hook::main_thread::tests::` | 39 passed, 0 failed |
| `engine::tests::` (the purity scan) | 27 passed, 0 failed |
| `core::app::tests::` (the guard) | 9 passed, 0 failed |
| `engine::properties::` | 14 passed, 0 failed, 21.36 s |
| `scan::tests::` | 13 passed, 0 failed |
| `hook::installer::tests::` | 5 passed, 0 failed |
| `logging::tests::` | 9 passed, 0 failed |
| `data::sequence::tests::` | 9 passed, 0 failed |
| `platform::clipboard::tests::` | 13 passed, 0 failed |

179 tests, all green. `engine::properties` at 21.36 s matches `impl.md`'s 20.02 s for the same 14
tests, inside the cut's 30 s stop rule (`cut.md` 8.2).

## Remarks

### 🔴 Critical (UB, data race, lost/stuck keys, hook loss, safety-rule breach, injection loop)

None.

### 🟡 Important (wrong under realistic conditions, roadmap criterion unmet, missing pinning test)

None.

### 🟢 Minor (optional)

#### M1. Two of the three request error paths have no test that asserts them (inherited from the parent)

**Where**: `src/hook/main_thread.rs:627` (`send`), `:643` (`answer`), `:634` and `:647` (the two
producers)  **Confidence**: CONFIRMED (grep on `d692b65` and on `51ad7d8`)

**Problem**: `spec.md:78-79` asks that "each error path (NoAnswer, Busy, ShuttingDown) keeps its
test". `ShuttingDown` is asserted by `a_switch_request_to_an_ended_main_thread_fails_at_once`
(`src/hook/main_thread.rs:2170`) and `a_reinstall_request_to_an_ended_main_thread_fails_at_once`
(`:2270`). `NoAnswer` and `Busy` are named only by the enum (`:567-571`), its `Display` arms
(`:577-579`), the two producers and the two consumers
(`src/hook/config_watcher.rs:202`, `:208`; `src/hook/watchdog/mod.rs:1315`). The parent has the
same gap, so the lane lost nothing, and `cut.md` section 11 maps the bullet to C4 alone.

**Failure**: none today - the refactor is behaviour-preserving (I traced both mappings below).
The exposure is that C4 moved the `Full -> Busy` and `Timeout -> NoAnswer` mappings from three
copies into one shared helper, so a later edit to `send` or `answer` changes the error a caller
sees with no test to catch it: a `swch on` that should answer `Busy` would instead block for
`REPLY_TIMEOUT` on the IPC worker.

**What to do**: either add two tests that assert `MainThreadError::Busy` (a full queue) and
`MainThreadError::NoAnswer` (a main thread that never answers) through `set_enabled`, or have the
orchestrator rule the bullet satisfied by "no test was lost". Cheap; my recommendation is to rule
it out of this lane and fold it into the phase's follow-up list, because nothing in this lane
depends on it.

## The eleven review points

**1. The shared wait and pump.** `src/platform/message_loop.rs` holds one `wait` (`:34`) and one
`pump` (`:49`), both `#[inline]` and stateless; `Pumped` is at `:20`. The single
`MsgWaitForMultipleObjectsEx(` of the package outside the watchdog is `:42`, over production
lines only. `pump` removes the wake message (`PM_REMOVE`, `:53`) and returns `Pumped::Wake` without
dispatching it, so only the messages queued behind it stay - consumed, not peeked, as `Pumped::Wake`'s
doc says (`:22-27`, ruling M9). `MainThread::run` keeps `QS_ALLINPUT` and `MWMO_INPUTAVAILABLE`
(`src/hook/main_thread.rs:810`), its own wake id (`:822`, `MAIN_WAKE`) and its own `WM_QUIT` handling
(`return Ok(())`); the E5 awake-stretch check is at `:804`, before the wait, and `awake_since =
tick_count();` is the next code line after it (`:811`). The executor keeps `QS_ALLINPUT` and
`MWMO_INPUTAVAILABLE` in `wait_for_work` (`src/core/executor/mod.rs:777-778`), its own `WAKE`
(`:760`) and its own `WM_QUIT` handling (the `log::error!` and `Ending::new(End::Died)` at
`:760-772`, moved out of the deleted local `pump`). The clipboard closing mode is untouched in
shape: `runs.close` still returns `Closing::Done => return ending.end` or `RetryAt(at) => break
'pass Next::At(at)`, and that `Next::At` goes through `timer.arm` and the same single
`wait_for_work`; there is no second wait and no sleep. Both restore tests pass in my run
(`core::executor::tests` 39 passed). The watchdog is untouched (`src/hook/watchdog/mod.rs` has no
diff); its two test-only waits are outside `production_lines`, so the one-wait scan counts exactly
one per allowed file (`src/platform/message_loop.rs:83`).

**2. The hook path.** `src/hook/keyboard_hook_callback.rs` has no diff at all. `src/engine/gestures.rs`
changes only under `#[cfg(test)]` (the collector field `:154-157`, the six append sites,
`record_ids` `:488`, `take_fires` `:496`); `src/engine/mod.rs` adds only two `#[cfg(test)]`
accessors (`:707`, `:715`). `src/scan.rs` is `#[cfg(test)] pub(crate) mod scan` (`src/lib.rs:21-22`)
and `testing.rs` / `scenarios.rs` / `properties.rs` are `#[cfg(test)]` (`src/engine/mod.rs:264-271`).
The only production files are `message_loop.rs`, `platform/mod.rs`, `main_thread.rs`,
`executor/mod.rs` and `app.rs`, and none of them runs on a key event: the helper runs on the main
loop and the executor thread, `send`/`answer` on the IPC and watchdog threads, the guard only in
`Drop`. The migrated hook-path no-`log::` scan (`src/logging/mod.rs:408-490`) passes. `pump` has no
panic path (no index, no `unwrap`, no `expect`), and a panic inside a dispatched callback is
unchanged from the parent.

**3. The FU-1 guard.** `HookGuard` is `src/core/app.rs:77`, `disarm` `:93`, `Drop` `:100-110`. It is
declared at `:292`, the first statement after `hook.install()?` at `:287`; `main.refresh_foreground()`
follows it, so nothing sits between the two (ruling M6, pinned by the scan at `:637`). It is
declared after `AttachedExecutor` (`:258`), the watchdog (`:262`) and the control window (`:277`), so
an unwind drops it first, then the control window, then the watchdog, then the executor - the order
the FU-1 text asks for. A normal exit keeps today's order: `hook.uninstall()?` (`:364`),
`guard.disarm()` (`:365`), `drop(control_window)`, `stop_watchdog`, `executor.stop()`. The IPC
failure path uninstalls and disarms at `:311`. `uninstall_with` swaps each handle out before it
removes it (`src/hook/keyboard_hook.rs:228-253`), so a second call makes no Win32 call at all and
the guard is safe on a path that already uninstalled - the `Drop` comment is accurate. The guard
cannot panic: `uninstall_with`'s only `?` is `unhook_keyboard`, and the `Err` is logged. It runs on
the installing thread, as a local of `App::run` (KS-01).

**The ordering test's evidence (deviation 7).** The `Recorder` reports
`FakeInstaller::keyboard_counts()` (`src/core/app.rs:599`), not a call count. I checked what that
returns: `keyboard_counts` is the number of keyboard hooks installed *after each keyboard call
since the last `take_calls`* (`src/hook/installer.rs:262`, `:270`). The test takes the calls before the
scope (`:610`), so a recorder that dropped before the guard would see no keyboard call at all and
report `[]`; a recorder that drops after it sees the guard's `RemoveKeyboard(1)` and reports `[0]`.
The assertion `counts == &[0]` (`:627-631`) therefore does discriminate the two declaration orders,
and it also proves the keyboard hook itself was removed, not only the WinEvent hooks. The exact
call sequence is pinned separately by `a_dropped_guard_removes_the_hooks_through_its_installer`
(`:544`), which asserts `[RemoveWinEvent(3), RemoveWinEvent(2), RemoveKeyboard(1)]`. Together the
two tests and the declaration-order scan cover A8. **The deviation does not weaken the evidence.**

**4. The KS-25 oracle.** The collector appends only where a fire pushes its action:
`src/engine/gestures.rs:203` (the completed DoubleTap), `:210` (the deferred Tap, and only when
`deferred_tap` is `Some` - `deferred_id` is computed from `deferred_tap.as_ref()` before
`fire.extend` consumes it), `:299` (`released.fired = Some(tap)`), `:365` (`other_key_down`),
`:409` (`on_timer`, after `fire_closed_windows` and `fire.push(action)`, so the collector's order is
the decision's fire order), `:437` (`fire_closed_windows`). I grepped every `fire.push` /
`fire.extend` / `released.fired` in the file: each of the six has exactly one append beside it and
no append exists at a removal, at the due-Hold hand-offs, at the window re-arm, at `(None, None)`,
in `forget` or in `clear`. The pairing is by key and press number: `GestureCheck::examine`
(`src/engine/testing.rs:1277`) claims the unclaimed identity of `step.consumed` that the binding's
`KeySpec`s accept, with `min_by_key((press number, arming number))` (`:1320`), and nothing reads
the k-th fire against the k-th identity. The three messages match `cut.md` 8.3.3 verbatim
(`unresolved` `src/engine/testing.rs:1421`, `still_waits` `:1428`, `already_fired` `:1435`), as does the
harness-limit message; the markers are rendered with `{:?}`, which is what produces the
`Text(<12 chars>)` of the recorded reds. `push_step` (`:1087`) moves `armed`, `fired_tokens` and
`consumed` out with `std::mem::take`, and `a_step_after_a_repeat_reports_no_armed_tokens`
(`src/engine/properties.rs:733`) pins it. The bound is on the fires side only:
`MAX_GESTURE_FIRES = 8` (`src/engine/testing.rs:1247`) is checked against `fires.len()` at `:1292`;
`consumed` and `after` are unbounded, as ruling M4 asks. The property runs at 556 seeds with the
check on: `run_all(Mode::Strict, false, Oracle::Checked)` and `run_all(Mode::FocusWhole, false,
Oracle::Checked)` (`src/engine/properties.rs:562`, `:582`) over `seeds_of` = 556 (`:545`), plus the
dedicated property at `:599`. I ran the module: 14 passed.

I also checked the two soundness questions the cut leaves to the reviewer. The marker rewrite's
`binding.repeat = false` is a no-op, because the loader already rejects `repeat: true` on a
deferred trigger (`src/data/binding.rs:125-128`), and the rewrite is otherwise
action-only, which `the_marker_rewrite_changes_only_the_fired_actions` pins over 9 configs x 8
seeds x 2 modes. And a press's Tap and Hold both firing cannot slip through: the Tap's fire
consumes the press record, the Hold's later fire consumes the due Hold that kept the same `seq`
(`src/engine/gestures.rs:270`), so both identities carry one press number and the second fire
hits the already-fired branch.

**5. The scan helper.** `code_lines` (`src/scan.rs:118`) yields exactly one entry per source line,
pinned by `every_source_line_yields_one_entry` (`:286`) which compares against
`text.lines().count()`; I checked the equivalence for a trailing newline, a trailing `\r\n`, an
empty text and a text ending in `\n\r`, which is what `scan_source` relies on when it indexes
`codes[index]` from `text.lines().enumerate()` (`src/hook/installer.rs:416-424`,
`src/platform/clipboard.rs:1440-1448`). Character literals, multi-line strings with escapes, raw /
byte / C strings with any number of `#`, nested block comments and lifetimes-that-stay-code all
have their own test (`src/scan.rs:317-370`); the `'` heuristic reads `'a'` as a character and
`'a` / `'_'`-without-closing-quote as a lifetime. `integration_sources` (`:41`) reads `tests/`
recursively and returns empty when there is no folder; it is used by the installer scan
(`src/hook/installer.rs:540`) and the clipboard scan (`src/platform/clipboard.rs:1586`). Every scan
the cut migrated uses it: installer, clipboard, sequence (`src/data/sequence.rs:487`), `fn_lines` and
the hook-path scan (`src/logging/mod.rs:298`, `:408`), the two message-loop scans, the two
`MainThread::run` shape scans, `macros_never_sleep_or_block_in_a_wait`
(`src/core/executor/mod.rs:2081`), the purity scan and the guard scan. `code_of` is gone from the
tree (the only remaining match is a test's name). The three scans the cut left alone are untouched:
`src/hook/keyboard_hook_callback.rs`, `src/system/system_function.rs` and `src/hook/watchdog/mod.rs`
have no diff.

**6. The purity scan.** `the_decision_core_names_no_lock_thread_unsafe_log_or_clock`
(`src/engine/mod.rs:2105`) forbids `Mutex`, `RwLock`, `thread::`, `unsafe`, `log::` and
`Instant::now` over `code_lines` + `production_lines`, with `#![forbid(unsafe_code)]` as the one
allowed line (`:2120`) and `testing.rs` / `scenarios.rs` / `properties.rs` excluded (`:2122`).
The file set is right: `src/engine` holds 14 `.rs` files, 11 after the exclusion, and the scan
asserts `>= 10`. It is green in my run.

**7. The Delay deadline test.** `a_delay_ends_within_a_few_ms_of_its_deadline`
(`src/core/executor/mod.rs:1107`) now runs the whole measurement up to three times and passes if any
attempt has all three medians below 5 ms. The retry absorbs lateness only: the "never early"
invariant is asserted inside `delay_lateness` for every gap (`:1100`), so an early `Delay` panics
on the first attempt and the retry cannot rescue it. A tick-granular timer is not hidden either:
the comment's own arithmetic puts it about 10 ms late, which no attempt reaches. The pure companion
`a_delay_plan_arms_the_timer_for_its_deadline` (`:1143`) pins both what `arm` returns (the `Arming`
variant through `kind`) and the deadline it records (`timer.armed`), over a six-row `(next, now)`
table with no clock; I traced each row against `plan` (`:487`) and `arm` (`:504`) and they hold,
including the `Keep` row. The 20 consecutive runs are manual check M-B2 (tester).

**8. The nine deviations.** See the next section: none of them changes behaviour and none weakens
an acceptance line.

**9. House style and rules.** Consuming builders, no public setters: `check_one_gesture_per_press`
takes `mut self` and returns `Self`; `HookGuard::disarm(&mut self)` is a private guard-lifecycle
method, not a configuration setter, and is what the cut prescribes. No new variant was added to any
enum that has a `Display` (`BindAction`, `Trigger`, `SequenceStep`, `ConfigError`,
`MainThreadError` are untouched); the three new enums are `Pumped` (production, no `Display`, like
the existing `Arming` and `End`), `State` (private lexer state) and `Oracle` (test-only). No
`unwrap()` was added anywhere (I grepped the diff); every `expect` in production-shaped code
carries an `invariant:` or a concrete reason. The source stays ASCII (no non-ASCII line added under
`src`). Every added `unsafe` block carries a concrete `// SAFETY:` line: `message_loop.rs:41` and
`:55`, and the five in the new executor test (`:814`, `:853`, `:858`, `:882`, `:893`). No new dependency and
no `Cargo.toml` / `Cargo.lock` change; no async runtime, no `tracing`; `log::` calls are
path-qualified; no print macro was added; the new tests live in `#[cfg(test)] mod tests` at the
bottom of their files and use real `VK_*` constants or the harness's `physical_key`.

**10. Commits and docs.** Twelve commits, one coherent item each, subjects `<Area>: <what>`
(`Scan:`, `Platform:`, `Executor:`, `MainThread:`, `Engine:`, `App:`), each ending with a
`Co-Authored-By: Claude MiniMax-M4 5.5 <noreply@anthropic.com>` trailer; twelve distinct shas on a
linear history, so no amend. The trailer names the model that wrote the commits, which is what
CLAUDE.md asks; `master` itself carries the same shape (`Claude MiniMax-M4 5.5`,
`Claude MiniMax-M3.1-Flash 5.5`), so the lane follows the established practice rather than the
literal `Opus` of the rule's example. `README.md:92` gained `platform/message_loop.rs`.
`CHANGELOG.md:1195-1200` holds exactly one **Fixed** entry under `## [Unreleased]` (`:12`), citing
roadmap item 3.4 / FU-1, and nothing else. No book page was edited (`git diff --stat -- book` is
empty).

**11. The acceptance mapping.** See the table after the deviations.

## The nine deviations (`impl.md` section 4), each confirmed or refuted against the tree

| # | Deviation | Verdict | Changes behaviour? | Weakens an acceptance line? |
|---|---|---|---|---|
| 1 | C1's planted cases: the block-comment plant is already red on the parent and the nested-`tests/` plant makes the parent panic, where the cut predicts green for both | **CONFIRMED** by reading the parent: `git show 51ad7d8:src/scan.rs` `code_of` handles only `"` strings per line and `//` comments, so block-comment text stays code (a call after a comment is never missed, a call *inside* one is a false red); `git show 51ad7d8:src/hook/installer.rs:539-541` does a flat `read_dir(tests)` and hands the directory entry to `read_to_string`, which fails. HEAD's `code_lines` (`src/scan.rs:118`) and `integration_sources` (`:41`, used at `src/hook/installer.rs:540`) fix both | no | It weakens the *evidence* the cut predicted, not the criterion: the defect is real and HEAD's verdicts are the ones the cut wants. The honest red-first claim is "two reds on the parent, two already-red / panicking", and `impl.md` says so |
| 2 | C4's `answer` red is E0599, not E0425 | **CONFIRMED** by shape: `answer` is an associated function inside `impl MainThreadHandle` (`src/hook/main_thread.rs:643`, impl at `:600`), so E0599 is the right diagnostic | no | no |
| 3 | C3's flag mutation uses `MSG_WAIT_FOR_MULTIPLE_OBJECTS_EX_FLAGS(0)` and the code spells the flag type that way | **CONFIRMED**: the type is `src/platform/message_loop.rs:13`, the call `:42`, the executor's use `src/core/executor/mod.rs:778`. The production code passes the real `MWMO_INPUTAVAILABLE` | no | no |
| 4 | C10's `unsafe` plant had to be the raw identifier `r#unsafe` | **CONFIRMED**: `src/engine/mod.rs:251` carries `#![forbid(unsafe_code)]`, so a literal `unsafe {}` block cannot compile and the scan is unreachable; the scan tests `"unsafe"` as a plain substring (`:2112-2119`), so the raw identifier carries the token | no | no - five of the six tokens are planted literally and `unsafe` is planted in the only form that compiles |
| 5 | C8's P1 names press `0x00A1/4` in config `gestures`, seed 26, where the cut predicts `0x00A0/7` | **NOT REPLAYED** (I do not mutate the tree). The message *kind* is the predicted `still_waits` and the producing code is as the cut describes (`src/engine/testing.rs:1428`); the press and arming numbers come from the engine's `seq` | no | no |
| 6 | The two-key test pins the press numbers through the check's verdict, not the numbers themselves | **CONFIRMED**: `two_keys_released_inside_their_windows_fire_once_each` (`src/engine/properties.rs:610`) asserts `last.fired == [marker_action(0), marker_action(3)]` and `last.consumed == [(0x0014, 4), (0x00A0, 3)]`, so the consumed pair *is* asserted while the press-number chain stays internal to `GestureCheck`. `cut.md` 8.3.4 calls the revision-2 reproduction evidence, not a gate | no | no |
| 7 | The ordering test's `Recorder` reports `keyboard_counts()`, not a call count | **CONFIRMED**, and the evidence survives: `keyboard_counts` is `[]` when no keyboard call was recorded since `take_calls` and `[0]` after the guard's `RemoveKeyboard(1)`, so `counts == &[0]` fails if the recorders drop first. The exact call list is pinned by the first guard test | no | no |
| 8 | The cut's `51ad7d8` anchors moved | **CONFIRMED**: `DelayTimer::arm` `src/core/executor/mod.rs:504` (parent `:491`), `plan` `:487`, `Arming` `:463`, `DelayTimer` `:455`, `wait_for_work` `:777` | no | no |
| 9 | The 4.57 s at 64 seeds was measured on the C6 tree, not the parent | **UNVERIFIED** (a timing claim; only the tester can re-measure). The cut's own parent measurement is 4.37 s | no | no |

**None of the nine changes behaviour and none weakens an acceptance line.** Deviation 1 is the only
one that touches an acceptance line, and it changes the *strength of the red-first evidence*, which
`impl.md` reports rather than hides.

## The acceptance mapping (`spec.md:72-96`), one line per bullet

| # | Bullet | Evidence on HEAD | Provided as the cut promised? |
|---|---|---|---|
| A1 | `MsgWaitForMultipleObjectsEx(` only in `message_loop.rs` and `watchdog/mod.rs` outside tests; the rewritten shape scans still fail on a planted sleep, a second wait and a broken E5 order | `only_the_message_loop_and_the_watchdog_wait` (`src/platform/message_loop.rs:83`, exactly one per allowed file), `both_loops_wait_for_all_input_including_queued_input` (`:125`), `the_main_loop_waits_once_and_never_sleeps` (`src/hook/main_thread.rs:2138`), the two E5 scans (`:2075`, `:2104`), `macros_never_sleep_or_block_in_a_wait` (`src/core/executor/mod.rs:2081`). All green in my run; the scan's own red under the planted flag is recorded at the top | yes |
| A2 | A message posted behind a `WAKE` on the executor thread is dispatched without more input; red with the flag removed; the main loop's twin stays green | `a_close_posted_behind_a_wake_is_dispatched_without_more_input` (`src/core/executor/mod.rs:839`) calls the production `wait_for_work` (`:777`) and `message_loop::pump`, owns its thread, queue and message-only window, installs no hook and injects nothing, and bounds both waits (`:901`, `:903`). Green in my run; the twin `src/hook/main_thread.rs:1338` green | yes; the red under `M-FLAG` is the developer's claim (see Open questions) |
| A3 | The three handle tests stay green and each error path keeps its test | `send`/`answer` (`src/hook/main_thread.rs:627`, `:643`) are behaviour-preserving (traced below); both `ShuttingDown` tests pass. `NoAnswer` and `Busy` have no test - see M1 | partly; nothing was lost, two paths were never pinned |
| A4 | Non-comment, non-test lines of `src/engine/*.rs` name no `Mutex`, `RwLock`, `thread::`, `unsafe`, `log::` or `Instant::now`; red when one is planted | `the_decision_core_names_no_lock_thread_unsafe_log_or_clock` (`src/engine/mod.rs:2105`), 11 files, green in my run | yes |
| A5 | The installer scan is red on a call after a `'"'` literal, after a multi-line string, after a block comment, and in a nested `tests/` file | `the_hook_installers_are_compiled_out_of_the_tests` (`src/hook/installer.rs:510`) over `code_lines` and `integration_sources`; green on the clean tree in my run | yes in code; the four plants are the developer's claim |
| A6 | >= 10,000 symmetry scripts; the timer-fire check red under a planted double fire; the D10 case red with X4; the run time stated for parent and HEAD | `SYMMETRY_SEEDS = 556` (`src/engine/properties.rs:108`) x 2 properties x 9 configs = 10,008, pinned by `the_press_symmetry_properties_run_at_least_ten_thousand_scripts` (`:815`); the KS-25 property `:599`; the two-key case `:610`; the D10 property `:779`. I ran the module: 14 passed, 21.36 s. `impl.md` states 4.37 s (parent) and 20.02 s (HEAD) | yes; the reds are the developer's claims |
| A7 | The delay test passes 20 runs in a row and still fails on a planted tick wait | `a_delay_ends_within_a_few_ms_of_its_deadline` (`src/core/executor/mod.rs:1107`) and `a_delay_plan_arms_the_timer_for_its_deadline` (`:1143`), both green in my run. The 20 runs are M-B2 (tester) | yes; the 20 runs and the `M-TICK` red are pending |
| A8 | With a panic injected through a test seam, the uninstall is recorded before the executor's and the watchdog's stops; or a review check plus a manual stub | `the_guard_removes_the_hooks_before_the_later_guards_drop` (`src/core/app.rs:604`) and `the_guard_is_declared_after_what_it_must_precede` (`:637`), both green. The `#[ignore]` fallback is not expressible, as `cut.md` 9.2 argues (`App::run` reaches `installer::SYSTEM`, which panics under test, and the installer scan forbids `core::app` in `tests/`) | yes, as the cut promised |
| A9 | The bench rows within the rules, no other row regresses | manual check M-B1 (tester). The lane adds no row and no bound and changes no key-path code | pending the tester |
| A10 | Manual M-C1 | owner, later batch | pending the owner |
| A11 | The gate is green | `cargo fmt --check` exit 0, `cargo clippy --all-targets --locked -- -D warnings` exit 0, 179 targeted tests green. The full `cargo test --locked` is M-B3 | partly: the static half is verified here, the suite is the tester's |
| A12 | No new call, allocation, lock, Win32 call, timer or wake-up on the key path; the added test time stated | `keyboard_hook_callback.rs` has no diff; every engine change is `#[cfg(test)]`; the only production files are `message_loop.rs`, `platform/mod.rs`, `main_thread.rs`, `executor/mod.rs`, `app.rs`, none of which runs on a key event. The added test time is `impl.md` section 3 | yes |
| A13 | README module tree, CHANGELOG for a user-visible change, the book-sync list with `file:line` | `README.md:92`; `CHANGELOG.md:1195-1200`; `impl.md` section 10 | yes |

Roadmap rows: `book/src/roadmap.md:760` (1) is replaced by the purity scan, as ruling Q3 allows;
(2) "all regression tests from the earlier items pass" is the gate; (3) "10,000 scenarios" is C6+C7
at 10,008 scripts; (4) the counting allocator is explicitly not this lane.

## Checklist walked (items with no reachable failure, one line each)

- **R1 hook callback**: no diff in the adapter; `pump` has no panic path; the callback still ends
  in exactly one of `LRESULT(1)` or `CallNextHookEx`.
- **R2 injection sentinel**: no `SendInput` site was added or touched (`src/data/sequence.rs`'s diff
  is its test module only).
- **R3 shared state**: no `static mut`, no `&'static mut`, no `RefCell`/`Cell` in shared state, no new
  `Mutex`; `HookGuard` is a local of `App::run` and its `Drop` runs on the installing thread (KS-01);
  the message-loop helpers are stateless.
- **R4 atomics**: the lane adds no atomic and changes no ordering; `uninstall_with`'s
  `swap(AcqRel)` is unchanged.
- **R5 builders**: `check_one_gesture_per_press` is a consuming builder; no `set_*` setter was added.
- **R6 Display**: no new variant on any type that has a `Display`.
- **R7 specificity order**: `update_bindings` untouched.
- **R8 key identity**: `keys.rs` untouched; the KS-25 check uses `KeySpec::accepts`, the engine's own
  matcher.
- **R9 registry / process reads**: untouched; the lane writes nothing.
- **R10 message loop and shutdown**: one wait and one pump per loop, each loop's own wake id and
  `WM_QUIT` handling, main's E5 check before its wait, and now a guard that removes the hooks on
  every exit path - the item this lane was cut for.
- **Unsafe**: every added block has a concrete `// SAFETY:` line; `uninstall_with`'s
  swap-before-remove makes the guard's second call a no-op; the guard cannot panic in `Drop`.
- **Win32 handles**: no handle is opened or closed outside the existing owners; the test's
  message-only window is destroyed by `DefWindowProc` on the `WM_CLOSE` it posts to itself.
- **Tests**: no ignored test was added (the nine `#[ignore]`s on HEAD are all pre-existing), no test
  calls `logging::init`, and the new real-thread test installs no hook and injects nothing.

## Positive

- The FU-1 guard is the cleanest part of the lane: declared exactly where the ruling puts it, with a
  scan that pins "nothing between `hook.install()?` and the guard", and with `uninstall_with`'s
  swap-before-remove making the second call provably free.
- The shared `wait`/`pump` is a pure extraction: both loops keep their flags, their wake ids, their
  `WM_QUIT` meaning and their order, and the executor's closing mode still runs through the same
  single wait.
- The KS-25 collector appends at the push and nowhere else, which is the property that makes the
  check independent of the order in which `on_timer` removes records and pushes actions.
- `code_lines` is a real lexer with a test per rule, and `every_source_line_yields_one_entry` pins the
  invariant every migrated scan depends on when it indexes `codes[index]`.
- The Delay test's retry is honest: earliness stays a hard per-gap invariant, so only lateness noise
  is absorbed.

## Open questions

1. **M1 / A3.** Does `spec.md:78-79` require *adding* tests for `NoAnswer` and `Busy`, or only that no
   test is lost? The fact that settles it: the parent's test list (two `ShuttingDown` assertions, no
   `NoAnswer` or `Busy` assertion) and `cut.md` section 11, which maps the bullet to C4 alone.
   Recommendation: rule it out of this lane and add it to the phase follow-ups.
2. **The mutation reds I did not replay.** A2's real-thread red, A5's four plants, A6's
   P1/P2/P3/M-REP/X4, A7's M-TICK and C12's removed guard are the developer's claims. For each I
   checked that the named tree holds both the mutation site and the observing test, and that the
   mutation would reach the assertion; the tester is replaying them now and `test_r1.md` settles them.
3. **The transient tree mutation** recorded at the top: a `M-FLAG` plant appeared in
   `src/core/executor/mod.rs` mid-review and was reverted. If the tester's log shows
   `both_loops_wait_for_all_input_including_queued_input` red, that is the plant, not the lane.
4. **The commit trailer** names `Claude MiniMax-M4 5.5`, not the `Opus` of CLAUDE.md's example. It
   names the model that wrote the commits and matches `master`'s own trailers, so I did not raise it;
   a ruling would settle it for the phase.

