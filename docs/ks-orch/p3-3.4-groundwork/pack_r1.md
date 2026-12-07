# Context pack: p3-3.4-groundwork (round 1)

Scout: project-analyst. Read-only. Every anchor below was checked against the working tree at HEAD
`d692b651a7b654c5fe15ef2942600b0a9174be6e` unless the row says "parent" (`51ad7d86cc5f17d53909a2f34613b2612d47338b`).
Anything I could not verify by reading or by a permitted command is marked **UNVERIFIED**.

## 0. Scope, base, tree state (verified)

| Fact | Value | How |
|---|---|---|
| Branch | `refactor/core-groundwork` | `git branch --show-current` |
| HEAD | `d692b65` = `d692b651a7b654c5fe15ef2942600b0a9174be6e` | `git rev-parse HEAD` |
| Parent / base | `master` = `origin/master` = `51ad7d86cc5f17d53909a2f34613b2612d47338b` | `git rev-parse master origin/master` |
| Working tree | clean (`git status --short` empty) | `git status` |
| Worktrees | one: `C:/projects/switch-rs` | `git worktree list` |
| Commits in the lane | 12 (C1-C12), all on the branch | `git log 51ad7d8..d692b65` |
| `cargo check --all-targets --locked` | exit 0 at HEAD (run by me, dev profile) | command run |
| No merge, no push, no tag, no release | branch is unmerged; `master` still at the base sha | git refs |

Lane inputs (read): `spec.md`, `cut.md` (rev 3 + 3 mechanical fixes), `rulings.md`, `impl.md`, `answers.md`,
`critique.md`, `critique_r2.md`, `critique_r3.md`. Cross-lane: `<orch>/p3-3.2-seq-chord-matching/notes-from-lane-2.md`
(FU-O1 note exists, read).

## 1. The delta map

`git diff --stat 51ad7d8..d692b65` (16 files, +1859 / -243):

```
 CHANGELOG.md                 |   6 +
 README.md                    |   1 +
 src/core/app.rs              | 223 ++++++++++++++++++++++++
 src/core/executor/mod.rs     | 254 ++++++++++++++++++++-------
 src/data/sequence.rs         |   7 +-
 src/engine/gestures.rs       |  55 +++++-
 src/engine/mod.rs            |  83 +++++++++
 src/engine/properties.rs     | 403 +++++++++++++++++++++++++++++++++++-----
 src/engine/testing.rs         | 317 +++++++++++++++++++++++++++++++++-
 src/hook/installer.rs        |  13 +-
 src/hook/main_thread.rs      | 206 +++++++++++-----------
 src/logging/mod.rs           |  10 +-
 src/platform/clipboard.rs     |  12 +-
 src/platform/message_loop.rs  | 167 ++++++++++++++++++++++++   (new)
 src/platform/mod.rs          |   1 +
 src/scan.rs                  | 344 +++++++++++++++++++++++++++++++-----
```

Per file, what changed and the anchors a checker needs:

| File | What changed | Anchors on HEAD |
|---|---|---|
| `src/platform/message_loop.rs` (NEW) | the one `wait` and the one `pump`, both `#[inline]`, stateless; `Pumped` enum (`Empty`/`Wake`/`Quit`). The only `MsgWaitForMultipleObjectsEx(` of the package outside the watchdog. `pump` removes the wake message (`PM_REMOVE`); only messages queued behind it stay. Two scans live here. | `Pumped` `src/platform/message_loop.rs:20`; `wait` `:34`; `pump` `:49`; scan `only_the_message_loop_and_the_watchdog_wait` `:83`; scan `both_loops_wait_for_all_input_including_queued_input` `:125`; the wait call `:42`; imports `:9-15` |
| `src/platform/mod.rs` | + `pub mod message_loop;` | `src/platform/mod.rs:20` |
| `src/scan.rs` | `code_lines` (new lexer: one entry per source line, nested block comments, multi-line strings, raw/byte/C strings, char literals, lifetimes stay code) replaces the per-line `code_of`; `code_of` is gone; `integration_sources` reads `tests/` recursively; `cfg_not_test_block` now takes the text and balances braces on code lines. | `integration_sources` `src/scan.rs:41`; `code_lines` `:118`; `cfg_not_test_block` `:218`; `production_lines` `:262`; `doc_code_lines` `:238`; `scanned_sources` `:30`; `rust_files` `:16`; test `every_source_line_yields_one_entry` `:286`; test `the_production_lines_end_at_the_tests_module` `:275` |
| `src/hook/main_thread.rs` | `MainThread::run` calls `message_loop::wait`/`pump` (its local pump is deleted); `MainThreadHandle::{set_enabled,reload,request_reinstall}` share `send` (queue then wake) and `answer` (wait up to `REPLY_TIMEOUT`). | wait `src/hook/main_thread.rs:810`; pump `:822`; E5 check `:803-807`; `send` `:627` (try_send `:632`, wake `:637`); `answer` `:643`; `set_enabled` `:603`; `reload` `:611`; `request_reinstall` `:618`; `request_exit` `:653`; `wake_for_hidden_input` `:664`; drain-path replies `:922`, `:928`, `:937`; twin test `a_message_posted_behind_a_wake_is_dispatched_without_more_input` `:1338`; E5 scans `:2075`, `:2103`; `the_main_loop_waits_once_and_never_sleeps` `:2138` |
| `src/core/executor/mod.rs` | the loop's wait moves into `wait_for_work` (production flags, called by the loop and by the new real-thread test); the loop calls `message_loop::wait`/`pump`; the R-7 doc paragraph on `ExecutorHandle::wake`; the Delay deadline test made robust (3 attempts) + a new pure `arm` test. | `wait_for_work` `src/core/executor/mod.rs:777` (the wait itself `:778`); pump `:760`; `ExecutorHandle::wake` doc `:291-300`, fn `:301`; `DelayTimer` `:455`; `Arming` `:463`; `plan` `:487`; `arm` `:504`; test `a_close_posted_behind_a_wake_is_dispatched_without_more_input` `:839`; test `a_delay_ends_within_a_few_ms_of_its_deadline` `:1107`; test `a_delay_plan_arms_the_timer_for_its_deadline` `:1143`; scan `macros_never_sleep_or_block_in_a_wait` `:2081` |
| `src/core/app.rs` | `HookGuard<'a, I: Installer>` removes the three hooks in `Drop`; declared as the first statement after a successful `hook.install()?`; `disarm()` on the two paths that remove the hooks themselves. Three guard tests + a declaration-order scan. | `HookGuard` `src/core/app.rs:77`; `disarm` `:93`; `Drop` impl `:100-110`; executor/watchdog/control-window declarations `:258`, `:262`, `:277`; `hook.install()?` `:287`; guard `:292`; `guard.disarm()` `:311` and `:365`; test `a_dropped_guard_removes_the_hooks_through_its_installer` `:544`; test `a_disarmed_guard_removes_nothing` `:568`; test `the_guard_removes_the_hooks_before_the_later_guards_drop` `:604`; scan `the_guard_is_declared_after_what_it_must_precede` `:636`; `Recorder` uses `keyboard_counts()` `:599` |
| `src/engine/gestures.rs` | `#[cfg(test)]` fire collector: the identity `(key, arming number)` of every record a fire consumed, appended **only where a fire pushes its action**; `record_ids`/`take_fires` accessors. | collector field `src/engine/gestures.rs:154-157`; append sites `:203`, `:210`, `:299`, `:365`, `:409`, `:437`; `record_ids` `:488`; `take_fires` `:496`; `press` `:174`; `release` `:251`; `other_key_down` `:321`; `on_timer` `:374`; `fire_closed_windows` `:413` |
| `src/engine/mod.rs` | two `#[cfg(test)]` engine-side accessors; the purity scan (replaces the roadmap's literal `rg` acceptance line). | `gesture_record_ids` `src/engine/mod.rs:707`; `take_gesture_fires` `:715`; `#![forbid(unsafe_code)]` `:251`; purity scan `the_decision_core_names_no_lock_thread_unsafe_log_or_clock` `:2105` (forbidden tokens `:2112-2119`, allowed line `:2120`, harness files `:2122`) |
| `src/engine/testing.rs` | the KS-25 harness: `check_one_gesture_per_press`, `GestureCheck` (key + press-number pairing, press-number chain across a DoubleTap re-arm), `Step` gains `armed`/`fired_tokens`/`consumed`, `steps()`, `push_step` moves the three per-step vectors out. | `Step` `src/engine/testing.rs:186` (`armed` `:195`, `fired_tokens` `:197`, `consumed` `:200`); `check_press_symmetry` `:323`; `check_nothing_stuck` `:330`; `check_repeats_fire_only` `:337`; `check_mask_rule` `:347`; `check_no_lone_key_up` `:358`; `check_one_gesture_per_press` `:368`; `steps()` `:383`; `advance_ms` `:680`; `check_repeat_fire` `:1040`; `push_step` `:1087` (consumed taken `:1095`); `fail` `:1194`; `MAX_GESTURE_FIRES = 8` `:1247`; `GestureCheck` `:1253`; `examine` `:1279` |
| `src/engine/properties.rs` | `SYMMETRY_SEEDS = 556`, `seeds_of(mode)`; the marker rewrite; the KS-25 property; the two-key case; the D10 scripted property; the 10,000-script count test. | `SEEDS = 64` `src/engine/properties.rs:103`; `SYMMETRY_SEEDS = 556` `:108`; `seeds_of` `:545`; `run_all` `:552`; `each_press_fires_at_most_one_of_its_gestures` `:599`; `two_keys_released_inside_their_windows_fire_once_each` `:610`; `every_deferred_binding_gets_a_marker_of_its_own` `:646`; `the_marker_rewrite_changes_only_the_fired_actions` `:691`; `a_step_after_a_repeat_reports_no_armed_tokens` `:733`; `a_swallowed_repeat_with_no_record_keeps_its_key_up_from_windows` `:779`; `the_press_symmetry_properties_run_at_least_ten_thousand_scripts` `:815`; oracle wiring `:495`, `:523` |
| `src/hook/installer.rs` | the installer scan migrates to `code_lines` + `integration_sources` (recursive `tests/`); the Win32 block is still `#[cfg(not(test))]`. | scan `the_hook_installers_are_compiled_out_of_the_tests` `src/hook/installer.rs:510`; report/assert `:565`, `:576`; integration loop `:537-540`; `take_calls` `:262`; `keyboard_counts` `:270` |
| `src/platform/clipboard.rs` | clipboard scan migrates to `code_lines` + `integration_sources`. | scan `the_clipboard_calls_are_compiled_out_of_the_tests` `src/platform/clipboard.rs:1558`; integration loop `:1586-1589` |
| `src/data/sequence.rs` | paste injection-site scan migrates to `code_lines`. | scan `the_paste_adds_no_injection_site` `src/data/sequence.rs:487` |
| `src/logging/mod.rs` | `fn_lines` and the hook-path no-`log::` scan read code lines. | `fn_lines` `src/logging/mod.rs:298`; hook-path scan `:365-380` |
| `README.md` | module tree gains `platform/message_loop.rs` | `README.md:92` |
| `CHANGELOG.md` | one **Fixed** entry under `## [Unreleased]` (FU-1 guard) | `CHANGELOG.md:1195-1200` (header `:12`) |

Files in the brief's list **not** in the diff: `src/engine/keys.rs` (untouched; the D10 mutation site is
`src/engine/mod.rs:960` -> `keys.rs:244 mark_repeat_suppressed`, existing code) and `src/bench.rs` (untouched).
Files in the diff the brief's list **misses**: `src/data/sequence.rs`, `src/hook/installer.rs`,
`src/logging/mod.rs`, `src/platform/clipboard.rs`, `src/platform/mod.rs`.

Unchanged and relevant (the brief asks about them): `src/hook/keyboard_hook_callback.rs` (no diff at all),
`src/engine/keys.rs` (no diff), `src/bench.rs` (no diff), `Cargo.toml`/`Cargo.lock` (no diff),
`book/` (no diff), `src/config/` (no diff).

## 2. The twelve commits (sha, subject, files, red, tree)

Verified with `git log --format="%h %s" --name-only 51ad7d8..d692b65`. "red" is what `impl.md` section 2 reports.

| # | sha | subject | files | red claimed in `impl.md` | tree the red ran on |
|---|---|---|---|---|---|
| C1 | `ef819b2` | Scan: one lexical helper for the source scans | `src/scan.rs`, `src/hook/installer.rs`, `src/platform/clipboard.rs`, `src/data/sequence.rs`, `src/logging/mod.rs` | compile red `E0425 cannot find function code_lines`; then 4 planted installer calls | parent (compile red); plants re-run on parent and on HEAD |
| C2 | `fa17144` | Platform: one wait and one pump for the main loop and the executor | `src/platform/message_loop.rs` (new), `src/platform/mod.rs`, `src/hook/main_thread.rs`, `src/core/executor/mod.rs`, `README.md` | 3 scans red on the parent (one-wait scan, both-loops scan, main-loop shape scan) | parent |
| C3 | `9939b56` | Executor: share the loop's wait and pin MWMO_INPUTAVAILABLE | `src/core/executor/mod.rs` | mutation M-FLAG (flag -> 0) | **C3 tree** (ruling M8 as amended: `wait_for_work` is added by C3) |
| C4 | `7b8f391` | MainThread: one send-and-wake helper for the handle's requests | `src/hook/main_thread.rs` | compile red `E0599 no method named send` / `no associated function answer` | parent |
| C5 | `1024a83` | Executor: record why no post can reach a reused thread id | `src/core/executor/mod.rs` | none (a doc comment) | n/a |
| C6 | `99020e7` | Engine: count the press-symmetry scripts and pin the 10,000 requirement | `src/engine/properties.rs` | assertion red `the press-symmetry properties run 1152 scripts; roadmap item 3.4 asks for at least 10000` | C6 tree (still `SYMMETRY_SEEDS = 64`) |
| C7 | `f2f2e0d` | Engine: run the press-symmetry properties at 556 seeds | `src/engine/properties.rs` | none: C6's test turns green | n/a |
| C8 | `f8705d0` | Engine: attribute every gesture fire to its press (KS-25) | `src/engine/gestures.rs`, `src/engine/mod.rs`, `src/engine/testing.rs`, `src/engine/properties.rs` | mutations P1 (still-waits), P2 (unresolved), P3 (already-fired), M-REP (repeat arms a gesture) | C8 tree |
| C9 | `ea85ffb` | Engine: a scripted property for the swallowed repeat with no record | `src/engine/properties.rs` | mutation X4 (`mark_repeat_suppressed` dropped) | C9 tree |
| C10 | `13b0aa0` | Engine: a purity scan for the decision core | `src/engine/mod.rs` | 5 planted names (Mutex, thread::, log::, Instant::now, unsafe) | C10 tree |
| C11 | `f974ed7` | Executor: make the Delay deadline test robust | `src/core/executor/mod.rs` | mutation M-TICK (deadline rounded up to the next 15.625 ms tick) | **C11 tree** (round-3 ruling I1) |
| C12 | `d692b65` | App: remove the keyboard hook on every exit path (FU-1) | `src/core/app.rs`, `CHANGELOG.md` | compile red `E0433 cannot find type HookGuard` | parent (tests + call site present, guard definition removed) |

## 3. The acceptance list (`spec.md:72-96`) and the candidate evidence

Each bullet of the spec's Acceptance list, with what I could find on HEAD. "no evidence found" is a fact, not a verdict.

| # | Acceptance bullet (spec.md) | Candidate evidence on HEAD |
|---|---|---|
| A1 | `spec.md:73-75`: outside tests, `MsgWaitForMultipleObjectsEx(` occurs only in `src/platform/message_loop.rs` and `src/hook/watchdog/mod.rs`; the rewritten executor and `MainThread::run` shape scans still fail on a planted sleep, a second wait and a broken E5 order | scan `only_the_message_loop_and_the_watchdog_wait` `src/platform/message_loop.rs:83` (asserts exactly one per allowed file, over production lines, so the watchdog's two test-only waits at `src/hook/watchdog/mod.rs:2610`, `:2622` are not counted); scan `both_loops_wait_for_all_input_including_queued_input` `:125`; `the_main_loop_waits_once_and_never_sleeps` `src/hook/main_thread.rs:2138`; `the_main_loop_checks_its_awake_stretch_before_every_wait` `:2075`; `a_long_stretch_sends_the_main_loop_back_to_the_drain_before_the_wait` `:2103`; executor scan `macros_never_sleep_or_block_in_a_wait` `src/core/executor/mod.rs:2081`. Production call sites on HEAD: `src/platform/message_loop.rs:42`, `src/hook/watchdog/mod.rs:735` (grep-verified: no other production occurrence) |
| A2 | `spec.md:76-77`: a message posted behind a `WAKE` on the executor thread is dispatched without more input; red with the flag removed; the main loop's twin stays green | test `a_close_posted_behind_a_wake_is_dispatched_without_more_input` `src/core/executor/mod.rs:839` (own thread, own queue, own message-only `STATIC` window, posts `WAKE` then `WM_CLOSE`, observes with `IsWindow` at `:882`, bounds the wait: `"the WM_CLOSE posted behind a WAKE was not dispatched within 1 s"` `:901`, `"the loop thread did not end on WM_QUIT within 5 s"` `:903`); mutation site = the flag in `wait_for_work` `src/core/executor/mod.rs:778`; twin `src/hook/main_thread.rs:1338` |
| A3 | `spec.md:78-79`: the `set_enabled`, `reload` and `request_reinstall` tests stay green, and each error path (NoAnswer, Busy, ShuttingDown) keeps its test | the three call sites share `send`/`answer` (`src/hook/main_thread.rs:603`, `:611`, `:618`, `:627`, `:643`). **Error paths:** `ShuttingDown` is asserted by two tests (`a_switch_request_to_an_ended_main_thread_fails_at_once` `src/hook/main_thread.rs:2170`, `a_reinstall_request_to_an_ended_main_thread_fails_at_once` `:2269`). **NoAnswer and Busy have no test that asserts them** (grep for `MainThreadError::NoAnswer`/`MainThreadError::Busy` finds only the enum at `:567-571`, the `Display` arms `:577-579`, the two producers `:634`, `:647`, and the two consumers `src/hook/config_watcher.rs:202`, `:208` / `src/hook/watchdog/mod.rs:1315`). Unchanged from the parent (the parent's grep shows the same two ShuttingDown assertions only). Flag for the tester: the bullet says "each error path keeps its test" - on the parent only ShuttingDown had one |
| A4 | `spec.md:80-81`: non-comment, non-test lines of `src/engine/*.rs` name no `Mutex`, `RwLock`, `thread::`, `unsafe` (the `forbid` attribute allowed), `log::` or `Instant::now`; red when one is planted | scan `the_decision_core_names_no_lock_thread_unsafe_log_or_clock` `src/engine/mod.rs:2105`; forbidden list `:2112-2119`; the one allowed line `#![forbid(unsafe_code)]` `:2120`; harness files excluded `:2122` (`testing.rs`, `scenarios.rs`, `properties.rs`); reads `src/engine` directly, requires >= 10 files `:2146` |
| A5 | `spec.md:82-83`: the installer scan is red on a call planted after a `'"'` character literal, after a string that spans several lines and after a block comment, and on a call in a nested `tests/` file | scan `the_hook_installers_are_compiled_out_of_the_tests` `src/hook/installer.rs:510`; the lexer that must catch these is `code_lines` `src/scan.rs:118`; the recursive `tests/` reader `integration_sources` `src/scan.rs:41`, used at `src/hook/installer.rs:537` and `src/platform/clipboard.rs:1586`. **Two of the four cases behave differently on the parent than the cut predicts** - see deviation 1 in section 5 |
| A6 | `spec.md:84-86`: the symmetry properties run >= 10,000 scripts; the timer-fire check is red under a planted double fire; the D10 case is red with D10 reverted (the 2.5 mutation X4); the `engine::properties` run time stated for parent and HEAD | count test `the_press_symmetry_properties_run_at_least_ten_thousand_scripts` `src/engine/properties.rs:815`; `SYMMETRY_SEEDS = 556` `:108`, `seeds_of` `:545`; the KS-25 property `each_press_fires_at_most_one_of_its_gestures` `:599`; the two-key case `two_keys_released_inside_their_windows_fire_once_each` `:610` (asserts `consumed == [(0x0014, 4), (0x00A0, 3)]`); the D10 property `a_swallowed_repeat_with_no_record_keeps_its_key_up_from_windows` `:779`; X4 mutation site = the dropped `mark_repeat_suppressed` call, production site `src/engine/mod.rs:960` -> `src/engine/keys.rs:244`; timings in section 8 |
| A7 | `spec.md:87-88`: the delay test passes 20 runs in a row on HEAD and still fails on a planted wait on the system tick | test `a_delay_ends_within_a_few_ms_of_its_deadline` `src/core/executor/mod.rs:1107` (3 attempts, passes if any attempt has all three medians < 5 ms; the "never early" invariant is asserted per gap at `:1095`); the pure companion `a_delay_plan_arms_the_timer_for_its_deadline` `:1143`; the mutation site `DelayTimer::arm` `:504` (the plant rounds the deadline up to the next 15.625 ms tick); **the 20 runs are manual check M-B2, not run yet** |
| A8 | `spec.md:89-91`: with a panic injected into the main run through a test seam, the uninstall is recorded before the executor's and the watchdog's stops | test `the_guard_removes_the_hooks_before_the_later_guards_drop` `src/core/app.rs:604` (uses a stand-in `Recorder` that reports on drop, `:592-600`); scan `the_guard_is_declared_after_what_it_must_precede` `:636`; the guard itself `HookGuard` `:77`, `Drop` `:100-110`; the install `:287`, the guard `:292`, the disarms `:311`, `:365`. The cut says the `#[ignore]` fallback is not expressible (no seam without touching the hook path) - `cut.md` section 11 row `spec.md:89-91` |
| A9 | `spec.md:92-93`: the bench rows within the rules, no other row regresses, R19 family included | manual check M-B1 (section 6). **Not run by the developer** (`impl.md` section 8) |
| A10 | `spec.md:94-95`: manual M-C1 (owner, later batch) | manual check M-C1 (section 6). Not runnable by any agent |
| A11 | `spec.md:96`: the gate is green | manual check M-B3 (section 6). The developer's own gate evidence is in `impl.md` section 12 (`cargo fmt --check`, `cargo check --all-targets --locked`, `cargo clippy --all-targets --locked -- -D warnings` all exit 0). I re-ran `cargo check --all-targets --locked` at HEAD: exit 0. **fmt/clippy/full test suite not re-run by me.** |
| A12 | `spec.md:98-100`: no new call, allocation, lock, Win32 call, timer or wake-up on the key path; the added test time is stated | the lane's claim (`impl.md` section 7): `src/scan.rs` is `#[cfg(test)]`; the two loops keep the same `MsgWaitForMultipleObjectsEx` and the same `PeekMessageW` order; C3/C10/C11 are tests; C4 is the request path on the IPC and watchdog threads; C6-C9 are `#[cfg(test)]` only; C12's guard runs only in `Drop`. The `#[cfg(test)]` collector is in `src/engine/gestures.rs:154-157` and its accessors `:488`, `:496`, `src/engine/mod.rs:707`, `:715` |
| A13 | `spec.md:102-105`: README module tree, CHANGELOG for a user-visible change, the book-sync list with `file:line` | `README.md:92`; `CHANGELOG.md:1195-1200`; the book-sync list is `impl.md` section 10 with anchors (spot-checked against HEAD: `src/engine/testing.rs:368`, `:1253`; `src/engine/properties.rs:599`, `:779`; `src/engine/mod.rs:2105`; `src/core/app.rs:77`, `:292`, `:311`, `:365`; `src/scan.rs:118`, `:41`, `:218`; `src/hook/installer.rs:510`; `src/hook/main_thread.rs:627`, `:643`; `src/core/executor/mod.rs:777`; `src/platform/message_loop.rs:20`, `:34`, `:49` - all confirmed) |

Also in the spec's acceptance set: the roadmap line `book/src/roadmap.md:760` (`rg "Mutex|thread::|unsafe" src/engine` finds
nothing) is **replaced** by the C10 purity scan; the lane edits no book page (the phase book sync rewrites the
sentence - ruling Q3 in `answers.md`). The remaining roadmap sub-clause "with a counting allocator `Engine::on_key`
does not allocate" is explicitly **not this lane** (`cut.md` section 11, last row).

## 4. The rulings that bind the checks

### 4.1 Round-3 items the developer reports as applied (check these)

| Ruling | Requirement | Where to look on HEAD |
|---|---|---|
| I1 | the `M-TICK` row names the **C11 tree** (the C10 tree's test makes one pass) | the M-TICK mutation site is `DelayTimer::arm` `src/core/executor/mod.rs:504`; both C11 tests are at `:1107` and `:1143`. `impl.md` section 2 (C11) reports both going red on the C11 tree |
| M1 | either define the third `unresolved` situation in step 3 and name all three, or state in one sentence why only two are reachable | `impl.md` section 5 (M1) takes the second option: a claimed identity `records_seen` does not hold cannot occur, because every fire consumes a record that existed before its call and a step is one call (`src/engine/testing.rs:1087` push_step, one `take_gesture_fires` at `:1095`; `GestureCheck::examine` at `:1279`). The code defines the third path anyway: `src/engine/testing.rs:1364-1372` returns `unresolved` for a claimed identity with no press number, and the tie-break reads a missing number as `u32::MAX` (`:1327`). The two defensive paths that remain unexercised: a claimed identity still in `after` (still-waits) and a claimed identity whose press number already fired (already-fired) |
| M2 | correct the `DelayTimer::arm` anchor to `executor/mod.rs:491` | `:491` is the **parent** anchor (verified: `git show 51ad7d8:src/core/executor/mod.rs` has `fn arm` at line 491). On HEAD `arm` is at `src/core/executor/mod.rs:504`; `plan` `:487` (parent `:474`); `Arming` `:463` (parent `:450`); `DelayTimer` `:455` (parent `:442`); `wait_for_work` `:777`; the two Delay tests `:1107` and `:1143` |

### 4.2 Round-1 and round-2 rulings that bind (short list with the place to look)

| Ruling | Requirement | Where on HEAD |
|---|---|---|
| M6 (r1) | the guard is the first statement after a successful `hook.install()?`, with nothing between the two | `src/core/app.rs:287` install, `:292` guard, `:295` `main.refresh_foreground()` (after the guard, so M6 holds); the scan asserts it `:636-668` |
| M2 (r1) | the one-wait scan asserts the count per allowed file | `src/platform/message_loop.rs:83-120` (exactly one in `message_loop.rs`, exactly one in `watchdog/mod.rs`) |
| M5 (r1) | `code_lines` yields exactly one entry per source line | `src/scan.rs:118`; pinned by `every_source_line_yields_one_entry` `src/scan.rs:286` |
| M9 (r1) | `Pumped::Wake`'s doc says the wake message is consumed (`PM_REMOVE`) and only the messages behind it stay queued | `src/platform/message_loop.rs:22-27` |
| M10 (r1) | the shape scan reads the next **non-empty** code entry after the wait; `between[..4]` still holds with comment entries present | `src/hook/main_thread.rs:2075` (`the_main_loop_checks_its_awake_stretch_before_every_wait`) and `:2103` (`a_long_stretch_sends_the_main_loop_back_to_the_drain_before_the_wait`) |
| M7 (r1) | the wait types come from `windows::Win32::Foundation` with feature `Win32_Foundation` | `src/platform/message_loop.rs:9-15` (`Foundation::{HANDLE, WAIT_EVENT}`); the flag type `MSG_WAIT_FOR_MULTIPLE_OBJECTS_EX_FLAGS` `:13`; `Cargo.toml`'s feature list includes `Win32_Foundation` |
| M4 (r1) | the backtracking bound is on the fires side only | `src/engine/testing.rs:1247` (`MAX_GESTURE_FIRES = 8`, checked at `:1292`); the observed maximum over the checked scripts is reported as 3 (`impl.md` section 2, C8) |
| O3 (r1) | `push_step` moves the three per-step vectors out; a step after a `repeat` reports no armed tokens | `src/engine/testing.rs:1087-1104` (`std::mem::take` at `:1102`, `:1103`, `:1104`); pinned by `a_step_after_a_repeat_reports_no_armed_tokens` `src/engine/properties.rs:733` |
| r2 C1 | the collector appends only at fire sites, never at a removal | append sites `src/engine/gestures.rs:203`, `:210`, `:299`, `:365`, `:409`, `:437` - six sites in five functions (`press` x2, `release`, `other_key_down`, `on_timer`, `fire_closed_windows`). The cut's list (rev 3) named `press` `:196`/`:199`, `other_key_down` `:346`, `on_timer` `:377`, `fire_closed_windows` `:401`, `release` `:285` at the parent; those lines moved, the functions did not |
| r2 C2 | pairing by key and press number, not by index; the `tap_double_tap` two-key case stays green | `GestureCheck::examine` `src/engine/testing.rs:1279`; the claim is chosen by `min_by_key((press number, arming number))` `:1325-1328`; the two-key case `src/engine/properties.rs:610` |
| r2 O2 | the already-fired branch has an owner: mutation P3 | the already-fired message `src/engine/testing.rs:1367-1381` (and `:1348-1359` for the candidate path) |

### 4.3 Out of scope by ruling (do not re-open)

| Item | Status |
|---|---|
| FU-W1 | the stale INFO-rule comment at `src/logging/writer.rs:229-231` (the comment still says `[INFO]` when only `hook_late` is non-zero; lane 1 made it warn on `longest_callback >= SLOW_CALLBACK` too). Untouched by this lane, as ruled. |
| FU-S1 | three scans keep their own line-based `non_test_lines`: `src/hook/keyboard_hook_callback.rs:1656`, `src/system/system_function.rs:362`, `src/hook/watchdog/mod.rs:2816` (all three anchors verified on HEAD). Not migrated. |
| FU-O1 | the claim-by-key ambiguity with a multi-key gesture group sharing a key with a single-key gesture binding in one timer step. Ruled unreachable in this lane's nine configs; to be settled in lane 3 with one synthetic config. Note written to `<orch>/p3-3.2-seq-chord-matching/notes-from-lane-2.md` (verified present). |
| FU-P1, FU-S2, FU-S3 | also follow-ups (`impl.md` section 11) |

## 5. The nine deviations from the cut (`impl.md` section 4), with the place to confirm or refute

| # | Deviation (as reported) | Confirm / refute here | My check |
|---|---|---|---|
| **1** | **C1's planted cases: the parent's behaviour differs from the cut's prediction.** The cut predicts all four planted installer calls stay green on the parent. Two do. The block-comment case is **already red on the parent** (the parent's `code_of` keeps block-comment text as code, so a call after a comment is never missed, and a call *inside* a block comment is a false red on the parent). The nested-`tests/` case makes the **parent panic** rather than report (the parent's flat `read_dir(tests)` hands the directory entry to `read_to_string`, which fails). | the parent's lexer: `git show 51ad7d8:src/scan.rs` - `code_of` handles only `"` strings and `//` comments, no block comments, so block-comment text stays "code"; the parent's installer scan: `git show 51ad7d8:src/hook/installer.rs` line 541 `read_to_string(&path).expect("read an integration test")` over a flat `read_dir(root.join("tests"))` - reading a directory gives the observed `Os { code: 5, kind: PermissionDenied }`. HEAD's equivalents: `src/scan.rs:118` (`code_lines`), `src/scan.rs:41` + `src/hook/installer.rs:537` (`integration_sources`) | **CONFIRMED by reading the parent source.** The two plants that stay green on the parent are the `'"'` char literal and the multi-line string; the two that differ are the after-block-comment case (red on the parent at `vk_name.rs:344`) and the nested-file case (parent panics at `installer.rs:541:55`, HEAD reports it under `integration tests that reach a hook`). This is the deviation the brief flags as mattering most: the C1 red-first is **not** "four reds on the parent"; it is "two reds on the parent, two already-red/panicking on the parent", so a parent-replay of C1 does not by itself prove the lexer fix |
| **2** | C4's `answer` red is **E0599**, not the predicted E0425 | `answer` is an associated function of `MainThreadHandle`, not a free function: `src/hook/main_thread.rs:643` `fn answer<T>(answer: Receiver<T>) -> Result<T, MainThreadError>` inside `impl MainThreadHandle` (`:600`). E0599 is the right diagnostic for that shape | CONFIRMED by shape |
| **3** | C3's flag mutation uses `MSG_WAIT_FOR_MULTIPLE_OBJECTS_EX_FLAGS(0)`, because `MWMO_DEFAULT` is not a name in `windows` 0.62.2; the flag type in the code is spelled `MSG_WAIT_FOR_MULTIPLE_OBJECTS_EX_FLAGS` rather than the cut's `MSGWAIT_FLAGS` | the flag type at `src/platform/message_loop.rs:13` and the import list `:9-15`; the call `:42`; the executor's use `src/core/executor/mod.rs:778` | CONFIRMED (the cut's sketch name differs from the code) |
| **4** | C10's `unsafe` plant could not be a literal `unsafe {}` block (it does not compile under `#![forbid(unsafe_code)]`); the token was planted as the raw identifier `let r#unsafe = 0;` | the module attribute `src/engine/mod.rs:251`; the scan's token list `:2112-2119` (`"unsafe"` is a plain substring test) and the single allowed line `:2120` | CONFIRMED by reading the attribute and the scan; the specific compile error of the literal plant is **UNVERIFIED** (I did not plant it) |
| **5** | C8's P1 names press `0x00A1/4` in config `gestures`, seed 26, where the cut predicts `0x00A0/7`; the message kind is the predicted still-waits one | the message text is produced in `src/engine/testing.rs:1367-1381` (`still_waits`) / `:1348-1359` (`already_fired`) / `:1364-1372` (`unresolved`); the press/arming numbers come from the engine's `seq` (`src/engine/gestures.rs:154-157`, `:488-499`) | The red **text** with those values is UNVERIFIED (needs the mutation re-run); the message kinds and their code sites are confirmed |
| **6** | C8's two-key test pins the press numbers through the check's **verdict**, not the numbers themselves; the optional revision-2 reproduction (append at the removal, pair by index) was **not** reproduced | `src/engine/properties.rs:610` `two_keys_released_inside_their_windows_fire_once_each` asserts `last.fired == [marker_action(0), marker_action(3)]` and `last.consumed == [(0x0014, 4), (0x00A0, 3)]` - so the consumed pair *is* asserted in the step, while the press numbering itself is internal to `GestureCheck` (`src/engine/testing.rs:1253`, `next_no` `:1261`) | CONFIRMED by reading the test: the consumed pair is asserted; the press-number chain is not directly observable. The cut itself calls the revision-2 reproduction evidence, not a gate (`cut.md` section 8.3.4) |
| **7** | **C12's ordering test's `Recorder` reports `FakeInstaller::keyboard_counts()`, not a call count** (`take_calls()` clears the record and `src/hook/installer.rs` is outside the touch set). Both recorders report `[0]` | `src/core/app.rs:592-601` (`Recorder` struct and its `Drop`), the send at `:599` `self.installer.keyboard_counts()`; the fake's `keyboard_counts` `src/hook/installer.rs:270` (returns the counts of installed keyboard hooks after each install/uninstall), vs `take_calls` `:262`; the test `the_guard_removes_the_hooks_before_the_later_guards_drop` `:604` asserts `counts == &[0]` | CONFIRMED. This is the second deviation the brief flags: the test proves *the guard's unhook had already happened and left no hook installed*, and the ordering follows from the declaration order (the guard is declared last, so it drops first), but it does **not** count unhook calls. For the tester: read `src/hook/installer.rs:270-310` to see what `keyboard_counts()` records |
| **8** | Anchors moved: on HEAD `DelayTimer::arm` is at `:504` (cut: `:491`), `plan` `:487` (cut `:474`), `Arming` `:463`, `DelayTimer` `:455`, `wait_for_work` `:777`, the two Delay tests `:1107` and `:1143` | see section 4.1, ruling M2 | CONFIRMED by grep on HEAD and by `git show 51ad7d8:src/core/executor/mod.rs` |
| **9** | The 4.57 s at 64 seeds was measured on the **C6 tree**, not on the parent; the cut's own parent measurement is 4.37 s | timings table in `impl.md` section 3 | UNVERIFIED (a timing claim; only the tester can re-measure) |

Verbatim red texts `impl.md` reports for the rows a checker will want to compare (copy them from `impl.md` section 2
rather than from here, so the comparison is against the report itself):

- C2, on the parent: `only_the_message_loop_and_the_watchdog_wait` -> `2 waits outside the message loop and the watchdog:` with `src/core/executor/mod.rs:736` and `src/hook/main_thread.rs:824`, plus `src/platform/message_loop.rs names the wait 0 times, not once`; `both_loops_wait_for_all_input_including_queued_input` -> `src/hook/main_thread.rs waits once through the helper: []`; `the_main_loop_waits_once_and_never_sleeps` -> `MainThread::run waits or sleeps of its own: ["                MsgWaitForMultipleObjectsEx("]`.
- C3: `the WM_CLOSE posted behind a WAKE was not dispatched within 1 s`.
- C4: `error[E0599]: no method named send found for reference &MainThreadHandle` and `error[E0599]: no associated function or constant named answer found for struct MainThreadHandle`.
- C6: `the press-symmetry properties run 1152 scripts; roadmap item 3.4 asks for at least 10000`.
- C8: P1 the still-waits kind of `a press fires at most one of its Tap, Hold and DoubleTap (KS-25)`; P2 the `unresolved` kind; P3 the `already fired` kind; M-REP `only [PressKey(VIRTUAL_KEY(37))] may fire on one`.
- C9: `scenario: up LShift at +0 ms: Windows got a lone key-up of LShift`.
- C10: five lines `src/engine/keys.rs:90: names <token>`.
- C11: `no attempt had every median below 5ms:` (three attempts) and the pure test's `assertion left == right failed: arm(At(Instant { ... }), Instant { ... })`.
- C12: `error[E0433]: cannot find type HookGuard in this scope` at four sites.

## 6. The bench brief (M-B1)

From `impl.md` section 8. The bench is an **ignored** test (`src/bench.rs:1736`), is **counted apart** and is never a
pass. The developer did not run it; the tester runs it (`answers.md` Q5: no owner presence required).

Commands (one Markdown table per run into `KS_BENCH_OUT`, `src/bench.rs:10-13`):

```
$env:KS_BENCH_OUT='<orch>/p3-3.4-groundwork/bench-p.md'; $env:KS_BENCH_LABEL='P'
cargo test --release --locked --lib bench::latency_bench -- --ignored --exact --test-threads=1
```

the same for `H` (label `H`, output `bench-h.md`), **three runs on P and three on H in one session**, plus one
further run per side with `$env:KS_BENCH_LOAD='1'` for R8.

| Row | Rule (from `impl.md` section 8; the CLAUDE.md D10/D13/D14 rules) |
|---|---|
| R7 | H p50 <= P p50 + 20 us; p99 <= 1.5 x P p99 + 50 us |
| R8 (`KS_BENCH_LOAD=1`) | the same rule as R7 |
| R13 | H R13 p50 <= H R7 p50 + 20 us |
| R14 | H R14 p50 <= H R14c p50 + 300 ns; p99 reported, not gated |
| R14c | the reference of R14 |
| R15 | evidence only |
| R12 | the reference of R16: reported, no regression against P |
| R16 | H R16 p50 <= H R12 p50 + 20 us, **with R12 in the same run**; p99 reported, not gated |
| R11's witness term | reported, unchanged |
| R19 family | p99 <= 100 us on H; p50 against this lane's own parent by D10's R4 rule; **a row that did not exercise the title path is NOT MEASURED and excluded from every gate**, and the tester reports that status explicitly instead of skipping it |
| every other row | no regression |

The R19w `NOT MEASURED` rule in the code: `src/bench.rs:889-906` (`r19w_row`) sets the row's `what` to
`"NOT MEASURED, the foreground window has no title: ..."` when `main.foreground_title()` is `None`. The lane adds no
row and no bound (`impl.md` section 8 last paragraph); `src/bench.rs` itself is **unchanged** by this lane.

Rows that must not regress: **every** row in the bench, not only the listed ones (the R19 family of p3-3.5-budget-bench
included). The listed rows are the gated ones.

## 7. Manual checks

| Check | Who | What |
|---|---|---|
| **M-C1** | owner, later batch | start the daemon, type, `swch off` / `swch on`, run a `Sequence` with a `Delay`, a `Launch` and an `OpenUrl`: nothing hangs, the macros run, the keys stay normal. No agent can run this (the daemon and hooks are off limits) |
| **M-B1** | tester | the bench of section 6: three runs on P and three on H in one session, with the comparison table; R19 status reported explicitly, `NOT MEASURED` rows excluded from every gate |
| **M-B2** | tester | 20 consecutive runs of `cargo test --locked --lib core::executor::tests::a_delay_ends_within_a_few_ms_of_its_deadline -- --exact` on HEAD, listed in `test_r1.md`. The test is `src/core/executor/mod.rs:1107` |
| **M-B3** | tester | the three gates on HEAD: `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo test --locked`, plus `mdbook build book -d C:\projects\tmp\ks-orch\p3-3.4-groundwork\book` as a link check. The lane edits no book page, so the book build is a regression check only |

The lane adds **no** ignored test. The ignored tests that exist on HEAD (all pre-existing, none run by agents):
`src/bench.rs:1736` (the bench), `src/core/executor/mod.rs:2124`, `:2139`, `src/hook/ipc_server.rs:410`,
`src/hook/keyboard_hook_callback.rs:1774`, `src/platform/desktop.rs:58`, `src/platform/focus.rs:186`,
`src/platform/foreground.rs:488`, `src/system/registry.rs:479` (9 in all, verified by grep).

## 8. Measurements to re-check

| Claim | Value | Source | My verification |
|---|---|---|---|
| `engine::properties` on HEAD | 14 tests, **20.02 s** under `--test-threads=1` (dev profile) | `impl.md` section 3 | UNVERIFIED (I did not run the suite). The 14 tests are consistent with the tree: `src/engine/properties.rs` has 14 `#[test]` (grep) |
| `engine::properties` on the parent | 7 tests, **4.37 s** | `impl.md` section 3 (the cut's own measurement, section 4) | UNVERIFIED; the 7 tests are consistent with the parent tree (`git show 51ad7d8:src/engine/properties.rs` has 7 `#[test]`) |
| intermediate trees | C6 (64 seeds) 4.57 s, C7 (556 seeds) 16.27 s, C8 (556 + KS-25) 13 tests 17.67 s | `impl.md` section 3 | UNVERIFIED |
| the lib holds **1,048** tests in all | 1,048 | `impl.md` section 3 | **RECONCILED statically**: 1,040 `#[test]` occurrences under `src/` on HEAD, of which one is the string literal `"    #[test]"` at `src/hook/installer.rs:466` (a fixture, not a test) -> 1,039 real, plus 9 in `build.rs` (compiled into the lib harness through `src/lib.rs:27-30`) = **1,048**. Parent: 1,013 occurrences, minus the same string literal, plus 9 = 1,021 |
| scripts under the KS-25 check | **10,584** | `impl.md` section 3 | RECONCILED arithmetically: symmetry 2 properties x 9 configs x 556 seeds = 10,008, plus the KS-25 property's own 9 x 64 = 576 -> 10,584. The oracle is wired at `src/engine/properties.rs:523` and used by `:562` (Strict), `:582` (FocusWhole), `:604` (the dedicated KS-25 property) |
| maxima over the checked scripts | 3 marker fires, 3 consumed identities, 3 gone records, surplus 0; the 8-fires bound `MAX_GESTURE_FIRES` never reached | `impl.md` section 2 (C8) | UNVERIFIED (needs temporary instrumentation). The bound is `src/engine/testing.rs:1247`, checked at `:1292` |
| P3's real values | `vk = 0x0014`, press number `5`, marker `Text(<12 chars>)` | `impl.md` section 2 (C8) | UNVERIFIED (needs the mutation re-run) |
| C9 adds 9 x 16 = 144 short D10 scripts | 144 | `impl.md` section 3 | consistent with the tree: `src/engine/properties.rs:779-812` loops over `CONFIGS` (9) and `0..16u64` |
| `core::app::tests` | 9 passed, 0 failed | `impl.md` section 3 | consistent: `src/core/app.rs` has 9 `#[test]` (grep) |
| every `engine::` test concurrently | 6.64 s (measured on the C8 tree) | `impl.md` section 3 | UNVERIFIED |
| the whole suite | not run by the developer | `impl.md` section 13 | the tester's job (M-B3) |

## 9. What is deliberately not in this lane

| Not in the lane | Evidence |
|---|---|
| no book edit | `git diff --stat 51ad7d8..d692b65 -- book` is empty; the book-sync list lives in `impl.md` section 10 for the phase sync |
| no new dependency, no new Cargo feature | `git diff --stat 51ad7d8..d692b65 -- Cargo.toml Cargo.lock` is empty |
| no ignored test added | the 9 `#[ignore]` on HEAD are all pre-existing (none in the diff; the diff's only `ignore` hits are prose in comments) |
| no change to the hook callback path | `src/hook/keyboard_hook_callback.rs` has **no diff**; the callback still names no `log::` outside its tests (the migrated scan at `src/logging/mod.rs:365-380` enforces it) |
| no config change | `src/config/` has no diff; no `default_config.ron` change |
| no change to `src/hook/installer.rs`'s Win32 code | the diff there is the **test module only** (`src/hook/installer.rs:347-560`); the `#[cfg(not(test))]` block at `:60` is untouched |
| no new module cycle, no new injection path, no new hook or raw-input registration | `impl.md` section 7; `src/platform/message_loop.rs` imports only `windows` |

## 10. Invariants in play (the reviewer's R-codes and the KS ids this lane touches)

| Invariant | Where it lives here | Note |
|---|---|---|
| R10 message loop and shutdown | `src/platform/message_loop.rs:34`, `:49`; `src/hook/main_thread.rs:810`, `:822`; `src/core/executor/mod.rs:777`, `:760` | one wait and one pump per loop; the watchdog keeps its own wait and ranged pump (`src/hook/watchdog/mod.rs:735`, and its two test-only waits at `:2610`, `:2622`) - that is follow-up FU-S2, not a defect of this lane |
| R3 shared state / thread ownership | `HookGuard` is a local of `App::run` (`src/core/app.rs:292`), its `Drop` runs on the main thread (the installing thread, KS-01); the message-loop helpers are stateless; the engine's new state is `#[cfg(test)]` only (`src/engine/gestures.rs:154-157`) | no new shared state, no `static mut`, no new lock |
| R4 atomic orderings | not touched by this lane | the lane adds no atomic |
| R1 hook callback hot path | the callback file has no diff; the wait/pump helpers run on the main loop and the executor thread, not in the callback | `impl.md` section 7 |
| KS-25 (a press fires at most one of its Tap, Hold and DoubleTap) | the oracle `src/engine/testing.rs:368`, `:1253`, `:1279`; the engine-side collector `src/engine/gestures.rs:154-157`, `:488`, `:496`, `src/engine/mod.rs:707`, `:715`; the property `src/engine/properties.rs:599`; the two-key case `:610` | the collector is `#[cfg(test)]`; lane 3 rewrites `gestures.rs` and inherits it (notes-from-lane-2.md) |
| KS-08 (hook timeout) | the FU-1 guard exists because a panic left the hook installed with no pumping thread (`src/core/app.rs:69-76` comment, `:77-110` the guard) | |
| D10 (roadmap item 2.5, the swallowed repeat with no record) | the scripted property `src/engine/properties.rs:779`; the production site `src/engine/mod.rs:960` -> `src/engine/keys.rs:244`; the state `LastDown::RepeatSuppressed` `src/engine/keys.rs:70` | |
| roadmap 3.4 / FU-1 / R-7 | FU-1 `src/core/app.rs:77`, `:292`; R-7 doc `src/core/executor/mod.rs:291-300` | the roadmap rows close at the phase book sync |

## 11. Not covered

- I did not run the test suite, the bench, `cargo fmt --check`, `cargo clippy`, `mdbook build`, or any ignored
  test; I ran `cargo check --all-targets --locked` only (exit 0). Every timing in section 8 is therefore reported,
  not reproduced.
- I did not replay any mutation (C1's plants, C3's M-FLAG, C8's P1/P2/P3/M-REP, C9's X4, C10's five names, C11's
  M-TICK, C12's removed guard). The red texts in section 5 are quoted from `impl.md`, not re-observed.
- I did not read `cut.md` beyond its headings, the revision tables, the acceptance mapping (section 11), the manual
  checks (section 12), the follow-ups (section 14) and the readiness checklist (section 16). `cut.md` sections 7-10
  (the design detail and the red-first ledger) were read only through `impl.md`'s account of them.
- I did not read `critique.md`, `critique_r2.md`, `critique_r3.md` in full - only the ruling tables in
  `rulings.md` that summarise them.
- I did not read the properties' generator in full (`src/engine/properties.rs:1-100`, the `SplitMix64` and the
  `DELAYS_MS`/`KEYS` tables), the marker rewrite helper `with_markers` (`:316-350`), or the scenario harness
  `src/engine/scenarios.rs` (240 tests, untouched by the lane).
- I did not audit the `windows` crate sources in the cargo registry; the import path of `WAIT_EVENT`/`HANDLE` was
  checked only against the call sites and `Cargo.toml`'s feature list (`Win32_Foundation` is present).
- I did not check the parent tree's behaviour of any test other than by reading its source (the counts and the
  `code_of`/`read_dir` facts cited in section 5).
- I did not check `book/src/*` for the book-sync anchors' current line numbers beyond the eight roadmap lines
  (verified: `book/src/roadmap.md:760`, `:1008`, `:1020`, `:1021`, `:1025`, `:1035`, `:1040`, `:1043`; the book is
  unchanged by the lane, so the numbers `impl.md` cites at `51ad7d8` still hold).
