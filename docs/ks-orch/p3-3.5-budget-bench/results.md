# Results analysis: p3-3.5-budget-bench / roadmap item 3.5 "Hot-path budget"

**Analyst:** KS Results Analyst (MCode port)  
**Date:** 2026-12-06  
**Repository:** `C:\projects\switch-rs` (read-only for this role)  
**Branch:** `perf/budget-bench`  
**HEAD examined:** `9f6858a246101e69343a149050da6350cb881d0b` ("Tests: a callback inside the budget is counted nowhere")  
**Baseline:** `master` = `7b107c08e252f2faff12e3460de4c98fecf92fe5` = `origin/master`; `git merge-base master HEAD` = `7b107c0`, so the branch is a direct descendant of master and **nothing is merged or pushed yet**.

## VERDICT: ACCEPT

**Summary.** The lane delivers what roadmap item 3.5 still owed: the fifty-binding hot-path bench rows (R19, R19b, R19c, R19w, plus the evidence rows R19e, R17f, R17p) and the field counter for the 100 us budget, split by whether the callback ran an action on the hook thread. The acceptance line "the callback stays under 100 us with 50 bindings" is met with room to spare (median p99 0.4 / 0.8 / 0.6 / 0.7 us against a 100 us bound, floor row R1 at 0.1 us in the same session). I re-ran the gate myself on HEAD: `cargo fmt --check` exit 0, `cargo clippy --all-targets --locked -- -D warnings` exit 0, `cargo test --locked` 1019 passed / 0 failed / 9 ignored. The hook path gains exactly one `Duration` comparison and one atomic RMW only past the budget; no allocation, lock, Win32 call, timer, wake-up or `log::`. The architect's five binding requirements (I1-I4, M1) and the M2 decision rule are all resolved in the tree, each pinned by a test that the tester proved red under a mutation. The three open minors are real but do not affect behaviour; two are one-line doc fixes and one is a test-hygiene improvement.

## Quality gate (own run)

Run in `C:\projects\switch-rs` at HEAD `9f6858a`, working tree clean (`git status --short` empty, `git diff --stat` empty) before and after.

| Check | Result |
|---|---|
| `cargo fmt --check` | **OK** (exit 0, no output) |
| `cargo clippy --all-targets --locked -- -D warnings` | **OK** (exit 0, no warning, no error) |
| `cargo test --locked` | **OK** (exit 0) |
| `cargo test --locked -- --list --ignored` | 9 entries listed, **none run** |
| `cargo doc --no-deps --locked` | exit 0, 4 warnings - all pre-existing, none in a file this lane touched (see below) |
| `mdbook build book -d <orch>/p3-3.5-budget-bench/book` | **OK** (exit 0, mdbook v0.5.4); output outside the repo |
| `git diff --stat master...HEAD` | 10 files, +986 / -41 |
| `git status --short` | empty (the tree is clean) |

**`cargo test --locked`, verbatim summary lines from my run:**

```
     Running unittests src\lib.rs
running 1021 tests
test result: ok. 1012 passed; 0 failed; 9 ignored; 0 measured; 0 filtered out; finished in 3.37s

     Running unittests src\bin\swch.rs
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests\ipc_roundtrip.rs
running 7 tests
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.00s

   Doc-tests key_switch_rs
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

**Counts.** 1019 passed (1012 lib + 7 `ipc_roundtrip`), 0 failed, 9 ignored. The two `running 0 tests` targets are the `swch` binary's own target (no tests by design) and the doc-test target; they are not filtered runs. The `swch` binary target carries no test harness by design (`build_script::tests::daemon_bin_builds_no_test_or_bench_harness` is green).

**Test count against master.** Master is the baseline at 1006 passed / 9 ignored (the tester's measurement, `test_r1.md`). HEAD is 1019 passed / 9 ignored: the count **rose by 13** and the ignored set is unchanged - the same nine tests, none of them new, none of them newly ignored, and every one of them carries a `manual:` or `bench:` reason:

| Ignored test | Reason |
|---|---|
| `bench::latency_bench` | `bench:` (counted apart, never a pass) |
| `core::executor::tests::the_win32_runner_opens_a_url` | `manual:` |
| `core::executor::tests::the_win32_runner_types_a_text` | `manual:` |
| `hook::ipc_server::tests::hold_the_daemon_pipe_name_for_a_manual_start` | `manual:` |
| `hook::keyboard_hook_callback::tests::the_menu_mask_key_is_inserted_into_the_input_stream` | `manual:` |
| `platform::desktop::tests::input_is_on_this_desktop_while_a_human_uses_it` | `manual:` |
| `platform::focus::tests::a_save_as_dialog_reads_as_a_dialog_with_a_focused_control` | `manual:` |
| `platform::foreground::tests::the_foreground_cache_names_the_focused_notepad` | `manual:` |
| `system::registry::tests::live_registry_with_the_language_hotkey_not_assigned_has_no_combination` | `manual:` |

**The four rustdoc warnings are pre-existing.** They are `ConfigError::Missing` linked from a public doc in `src/config/loader.rs` (twice), `ComboSent`/`press_combo` from `src/core/windows_actions.rs`, and one unclosed HTML tag. None of those files is in `git diff --name-only master...HEAD`, and the lane added no doc link of its own.

**Safety.** No daemon, no `swch`, no `cargo run`, no `cargo test --release`, no ignored test run, no hook installed, no input injected, no registry write. Git was used read-only (`log`, `diff`, `show`, `status`, `rev-parse`, `merge-base`). The bench (an ignored test, and a release-only build) was **not** re-run by me - see the bench section for why the project's rules put it outside the gate and outside this analyst's hands.

## Acceptance criteria

### A. Roadmap item 3.5 (`book/src/roadmap.md:762-772`)

| # | Criterion | Evidence | Status |
|---|---|---|---|
| A1 | "100 presses in one window cause one name query" | done in item 2.3 (`3befec7`); `hook::keyboard_hook_callback::tests::a_hundred_conditional_presses_in_one_window_query_its_process_once` (`src/hook/keyboard_hook_callback.rs:767`), green in my run | verified (pre-existing, out of this lane) |
| A2 | `TitleEquals("КАЛЬКУЛЯТОР")` matches a window titled "Калькулятор" | Workstream A (`4177540`); `engine::scenarios::when_title_equals_and_app_equals_ignore_case_beyond_ascii` (`src/engine/scenarios.rs:293`) and `data::condition::tests::equals_conditions_fold_case_like_title_contains`, green in my run | verified (pre-existing, out of this lane) |
| A3 | "The callback stays under 100 us with 50 bindings" | the lane's own work: rows R19 / R19b / R19c / R19w (`src/bench.rs:1871`, `:1876`, `:1881`, `r19w_row` `:899`) over `BUDGET_CONFIG` (`src/bench.rs:322`: 46 bindings in the RON + 4 auto-blockers built in code = 50, pinned by `bench::tests::the_budget_config_has_fifty_bindings_of_the_documented_kinds`, `src/bench.rs:2055`); median p99 **0.4 / 0.8 / 0.6 / 0.7 us** against the 100 us bound, 3 runs each, idle machine, floor row R1 p99 0.1 us in the same session (`bench-tester-head.md`) | verified (bench - counted apart, never a pass) |

### B. The lane spec (`spec.md` "Acceptance") and the rulings

| # | Criterion | Evidence | Status |
|---|---|---|---|
| B1 | R19, R19b, R19c and R19w have p99 <= 100 us on HEAD (median of 3 runs' p99, tester session) | 0.4 / 0.8 / 0.6 / 0.7 us; the floor row R1 has p99 0.1 us in the same session, so the machine was quiet and rulings M2 needs no attribution | verified |
| B2 | R19e, R17f and R17p are reported as evidence | R19e p50 0.125 us (mean of 1000 events per sample), R17f p50 0.002 us, R17p p50 1.0 us (`bench-tester-head.md`, three runs each) | verified (evidence, no bound) |
| B3 | No existing row R1-R18 regresses under the D10 / D14 / L3 / D13 rules, parent and HEAD, 3 runs each | the tester's comparison table (`bench-tester-parent.md` against `bench-tester-head.md`): every row inside its own rule - R1 p50 0.0, R12 p50 0.1, R16 p50 1.5 against R12's 0.1 + 20 us, R11 p50 0.6 on both trees, R14 p50 0.2 against R14c's 0.2 + 300 ns, R18 p50 3.4 against 8 x R17a + 0.5 us | verified (bench - counted apart) |
| B4 | Unit: `over_budget` at 99, 100 and 101 us | `logging::counters::tests::a_callback_of_the_budget_is_over_it` (`src/logging/counters.rs:534`) - green; 99 us false, 100 us true, 101 us true, zero false | verified |
| B5 | Unit: `counters::summary` names the new counter(s) and does not warn on them | `logging::counters::tests::the_over_budget_counters_are_named_and_do_not_warn` (`src/logging/counters.rs:544`), `the_summary_names_every_counter_once_one_is_non_zero` (`:359`) and the three hard-coded writer lines (`src/logging/writer.rs:360`, `:384`, `:399`) - green | verified |
| B6 | Unit (scan): `logging::tests::the_functions_on_the_hook_path_log_nothing` and the callback file's no-`log::` scan stay green with the new call | `src/logging/mod.rs:405`, green in my run; the new call is `counters::bump`, not `log::` | verified |
| B7 | Review: the bench still installs no hook and injects nothing (`src/bench.rs:14-18` stays true) | the diff adds no `SetWindowsHookEx`, `SetWinEventHook`, `RegisterRawInputDevices` or `SendInput`; the six pre-existing `SendInput(` call sites are unchanged; the R17p row posts to the bench's own message-only window | verified |
| B8 | Manual (owner, later batch): after a week of daily use, read the counters lines of `daemon.log` for the new counter(s) next to `longest_callback_us` | two named checks in `impl.md` ("Manual checks (the owner, later batch)", Check 1 and Check 2) and the phase's Checkpoint 3 item 7 ("record the over-budget counter and `longest_callback_us` lines", `plan_draft.md` section 6). No `#[ignore = "manual: ..."]` test was added, because the check is a reading of the owner's own log, not a test | **manual - the owner's**, not a gate on this lane |
| B9 | Gate green (fmt, clippy `-D warnings`, test) | my own run, section "Quality gate" | verified |

### C. The architect's binding requirements (`rulings.md`: I1-I4, M1 are binding; M2 has a stated rule)

| # | Requirement | Where it is met | Status |
|---|---|---|---|
| I1 | the composition test's kind counts derived from one place, the total asserted from the parts | `BUDGET_SHAPE` (`src/bench.rs:1999-2014`): 42 combos + 4 chords + 4 sequences = 50, of which 4 are auto-blockers, 8 conditional, 8 deferred; the test asserts `bindings.len() == BUDGET_SHAPE.total()` (`:2055-2086`) | resolved - the tester's mutation M3 (49 bindings) is caught |
| I2 | the second test pins the difference between the two configs, not an absolute count | `src/bench.rs:2099-2137`: exactly four bindings differ, each with an `Always` base condition, each naming a title, each a chord or a sequence | resolved - mutation M5 (a fifth title clause) is caught |
| I3 | a row that did not exercise the title path is reported NOT MEASURED and excluded; the probe reads the title through the same source the engine reads | `r19w_row` (`src/bench.rs:896-906`) probes `MainThread::foreground_title` (`src/hook/main_thread.rs:783-786`, `#[cfg(test)]`), which calls the same `ForegroundCache::read_title` the engine's `HookEnv::foreground_title` calls | resolved - mutation M4 (inverted rule) is caught by `bench::tests::r19w_is_not_measured_when_the_foreground_window_has_no_title` (`src/bench.rs:2139`) |
| I4 | the counter is evidence, never a verdict; the field count is not a measurement of the fifty-binding budget | the variant's doc names "no action ran on the hook thread" and says a preempted callback lands there too (`src/logging/counters.rs:79-86`); `warns` is false for both (`:128-130`); `book/src/config/errors.md:272`, `README.md:888-904`, `book/src/build-and-run.md:147`, `book/src/glossary.md:135` all say "evidence, not a verdict" | resolved - mutation M6 is caught |
| M1 | the writer's three hard-coded counters lines ride with the counters commit | `src/logging/writer.rs:360`, `:384`, `:399` carry the two new fields and the counts array grows to 15 (`:496`), all in commit `d537ede` | resolved |
| M2 | the decision rule for a failing probe: three runs, every p99 and p50, the load, and no change of bound, statistic or sample count | `bench-dev-probe.md`: three runs on `617a818` and three on `a538404`, the CPU load before each run (0.3-3.1 %), median p99 0.4 / 0.6 / 0.6 / 1.2 us - **no breach**, so the bound, the statistic and the sample count are unchanged | resolved |

**No acceptance bullet is without evidence: 0 FAIL rows across A, B and C.**

## Issues claimed closed

| KS-ID | Regression test | Fails on old code? | Status |
|---|---|---|---|
| none | - | - | The lane claims no KS-ID, and the roadmap's own audit column for item 3.5 reads "none; unverified KS-28 was fixed in Workstream A" (`book/src/roadmap.md:707`). `KS-28` is not touched by this lane. |

**Known issue 80** (the foreground race of `TargetWindow::for_action`) is the lane's only audit-adjacent item, and the phase plan's D4 keeps it **declared**: "R17f measures it and a manual check counts misses". The lane delivered exactly the lane-A half - the `R17f` evidence row (one `GetForegroundWindow`, 2 ns at the median) - and attempted no fix, because a fix would cost a `GetForegroundWindow` per `AppEquals` key-down for every user and would break "the hook path never queries a process" (CLAUDE.md principle 5). The manual half of D4 (the AutoHotkey `WinActivate` + `Send` check, N = 50) is assigned by the plan to the Phase 3 book sync and the roadmap's manual-check list, not to this lane; it is listed below as a follow-up.

## Bench result against the bounds

The bench is **counted apart from the gate and never a pass** (CLAUDE.md). I did not re-run it: it is an ignored test that needs a release build, and this brief forbids `cargo test --release` on this machine because the release daemon carries a `requireAdministrator` manifest. I judge the tester's numbers against the bounds that `cut.md` and `rulings.md` set.

| Row | median p99 (3 runs, HEAD) | bound | verdict |
|---|---|---|---|
| R19 (unbound A down and up, 50 bindings) | **0.4 us** | <= 100 us | ok, two orders of magnitude inside |
| R19b (a bound key-down whose winner has a `when:`) | **0.8 us** | <= 100 us | ok |
| R19c (a chord key-down, suppressed, pending) | **0.6 us** | <= 100 us | ok |
| R19w (unbound A down and up, 50 bindings + four title conditions) | **0.7 us** | <= 100 us | ok; the row was **measured**, not NOT MEASURED - its text in all three runs is the measured variant, so the title path was exercised |

The machine reference that rulings M2 requires is present: the floor row **R1** has p99 0.1 us in the same session, the same as the parent's R1, so the machine was quiet and no breach needs an attribution. The developer's own probe (`bench-dev-probe.md`, three runs on `617a818`, three on `a538404`) found the same order of magnitude and recorded the load, as the M2 rule requires.

**The p99 gate of this lane is sound.** The p50 comparison that p3-3.2 is going to inherit is not: R19 and R19w time the key-down and the key-up alternately and the key-up is the cheaper half (the title is read on a key-down only), so **both rows' p50 lands on the key-up tail**. The title read does show - R19w's mean 0.409 us against R19's 0.250 us, and R19w's max is above R19's - but a p50 gate between the two rows would hold before and after the before-match title read is removed. This is the cut's own construction (D6), confirmed by ruling 2, and the phase plan assigns that row to p3-3.2 (`notes-from-lane-1.md` says the same). **It is not a defect of this lane**, and this lane's p99 gate is unaffected; it is a note for the next lane, which must decide what it gates on before it reads the p50 comparison as evidence.

## Invariants

| Area | Status | Notes (file:line) |
|---|---|---|
| Hook callback (passthrough, no blocking/alloc, symmetry) | **OK** | `code < 0` still short-circuits to `CallNextHookEx` (`src/hook/keyboard_hook_callback.rs:420-424`); the sentinel check still runs before any state mutation; every path still ends in `LRESULT(1)` or `CallNextHookEx`. The new work is one `Duration` comparison on the already computed `ran` plus one `counters::bump` **only past the budget** (`src/hook/keyboard_hook_callback.rs:459-470`): no allocation, no lock, no Win32 call, no timer, no wake-up, no `log::`. `carry_out` and `dispatch` now return a `bool` (`src/hook/keyboard_hook_callback.rs:312-341`, `:343-360`) - a flag, not work; the main loop's timer drain ignores it deliberately (`src/hook/main_thread.rs:864-866`), because that drain is not a hook callback. Suppression symmetry is untouched: the diff changes no suppression path. |
| engine purity, matching per owner decisions | **OK (untouched)** | no file under `src/engine/` is in the diff. Exact modifier matching, the repeat defaults, the sided-modifier normalisation and the `keys`-after-match rule are untouched. The bench's config sets no `allow_extra_modifiers` and no `repeat:`, so it exercises the owner decisions as they stand. |
| Thread ownership, sentinel, atomics, SAFETY comments | **OK** | no new hook installation, no new `SendInput` path, no `static mut`, no `RefCell`/`Mutex` on the hook path. The two new counters use the existing `Counters::bump` (`fetch_add(1, Ordering::AcqRel)`, `src/logging/counters.rs:221-224`), paired with `Counters::take`'s `swap(0, AcqRel)` (`:261-267`) - the same pairing as the thirteen existing counts; no `Relaxed`, no `SeqCst`. The only new `unsafe` is in the test-only bench (`GetForegroundWindow`, `GetModuleHandleW`, `RegisterClassW`, `CreateWindowExW`, `DefWindowProcW`, `PostMessageW`): **nine new `unsafe` blocks and nine new `// SAFETY:` comments**, each naming a concrete invariant. The `#[cfg(test)]` accessor `MainThread::foreground_title` (`src/hook/main_thread.rs:783-786`) is compiled out of the shipped daemon. |
| Config reload, IPC | **OK (untouched)** | no file under `src/config/`, `src/ipc.rs` or `src/hook/ipc_server.rs` is in the diff. No config semantics changed, so `src/config/default_config.ron` rightly stays as it is. |
| No key logging | **OK** | the callback file's non-test part names no `log::`; the per-event condition is `logging::counters::bump(..)`, as CLAUDE.md principle 1 requires. The scan test `logging::tests::the_functions_on_the_hook_path_log_nothing` (`src/logging/mod.rs:405`) is green in my run. |

## Review status

- **Code review:** `review_r1.md` - **APPROVED (Critical 0, Important 0, Minor 2)** at `d8daabb`. The reviewer noted that the branch moved under them to `b5f391b` (test code only) and scoped his M2 to that commit; `9f6858a` is test code only as well, so his remarks hold for the HEAD I judged.
- **Critic:** `critique.md` - CHANGES_REQUESTED (Critical 0, Important 4, Minor 2). All four Important findings and the first Minor were turned into binding requirements by `rulings.md`; all five are resolved in the tree (section C above). The second Minor (M2, the probe's decision rule) was answered by the ruling and by `bench-dev-probe.md`.
- **Tester:** `test_r1.md` - **GREEN** at `9f6858a`. Seven mutations, all caught; three of them (the counter split, the NOT MEASURED rule, the "only over-budget callbacks are counted" cost claim) were **not** caught by the lane's own tests and were closed by the tester's two `Tests:` commits. That is the tester doing exactly what the role asks of it, and the gap it found was real.
- **No CONFIRMED Critical or Important item is open** in the review or in the triage.

## Docs and hygiene

| Check | Status |
|---|---|
| `CHANGELOG.md` under `## [Unreleased]` -> `Added` (the rows and the two counters) and `Changed` (the counters line's two new fields and the INFO rule), citing roadmap item 3.5 | **OK** (`CHANGELOG.md:12`, `:14`, `:359` regions) |
| `book/src/config/errors.md:272` - the counters line carries the two new fields, the INFO rule and the "evidence, not a verdict" reading | **OK** |
| `README.md:888-904`, `book/src/build-and-run.md:147`, `book/src/glossary.md:135` | **OK** - the three quiet counters are named and the counts read fifteen |
| `src/config/default_config.ron` | unchanged, correctly: the lane changes no config semantics |
| The book builds | **OK** - `mdbook build book -d <orch>/p3-3.5-budget-bench/book` exit 0 (mdbook v0.5.4). The developer's "mdbook is not installed" open point is stale: the owner installed it on 2026-12-06 (`OWNER-DECISIONS.md`). The only warning is the pre-existing `mdbook-mermaid` preprocessor version note, not the lane's. |
| `book/src/roadmap.md`, `book/src/audit.md` | **not touched by the lane, by design** - both files are updated by the phase's book sync in this project (commits `6b16072`, `2a942a9`, `36e35df`, `9f652c0`), and the lane's spec assigns those pages to the sync. Recorded as a follow-up below, not as a defect. |
| No new dependency | **OK** - `Cargo.toml` and `Cargo.lock` are absent from `git diff --name-only master...HEAD`; `--locked` passes |
| ASCII source | **OK** - the diff adds no non-ASCII byte to any `.rs` file (checked on the added lines only) |
| `Display` arm for every new variant | **OK** - `Counter::CallbackOverBudget` and `Counter::CallbackOverBudgetWithAction` have explicit arms (`src/logging/counters.rs:151-152`), pinned by `counter_names_are_snake_case` (15 names) |
| No `TODO`/`FIXME`/`XXX` added | **OK** (none in the diff) |
| No `unwrap()` added, no print macro added | **OK** (none in the diff) |
| Commit trailers | **OK** - 11 commits, 11 trailers, `Co-Authored-By: Claude MiniMax-M3.1-Flash 5.5 <noreply@anthropic.com>`. The model named is the model that wrote the code; `OWNER-DECISIONS.md` says so explicitly ("Lane 1 was produced on `MiniMax-M3.1-Flash`; its commit trailers are accurate and are not to be rewritten"). **Not a defect.** |
| Branch hygiene | **OK** - the branch is cut from `master` `7b107c0`, `git merge-base master HEAD` = `7b107c0`, no conflict markers in the diff, the working tree is clean, 11 commits of this lane's work only |

## Technical debt

Nothing is lost and nothing is silently dropped. The lane added no `TODO`/`FIXME` and no new limitation that is not written down:

- `src/hook/keyboard_hook_callback.rs:1834-1837` and `:1858-1861` - the tester's new test asserts a wall-clock budget (`assert!(ran >= counters::CALLBACK_BUDGET, ...)`). This is a timing dependence in the default suite; see follow-up F3 below.
- `src/bench.rs:322-520`, `:841-1010` - the fifty-binding config and the new rows are documented in place, with the reasons (no registry read, the blockers built in code, the title conditions on the kinds whose `when:` is asked before their keys are compared).
- The lane's accepted limitations are all in `impl.md` ("Open points" 1-6) and in the phase plan: the p50 landing on the key-up half, the counters line's new rhythm, the field counts not measuring the fifty-binding budget, the missing parent bench run (the tester's job, done), mdbook (now installed), and the bench file's line endings.
- The deferred rows R8-ABAB and R16m are not lost: ruling 3 deferred them explicitly ("Both become open evidence rows in the Phase 3 book sync").

## Problems

**No blocking problem.** The lane meets every acceptance bullet, the gate is green in my own run, and no invariant is broken. The items below are the open minors and the follow-ups; none of them changes the behaviour of the daemon, the bench or the test suite's verdict on any machine I can foresee, so none of them is a reason to send the lane back.

### F1. The writer's own doc comment still states the old INFO rule - **agree, follow-up**
- **Where:** `src/logging/writer.rs:228-230`.
- **What:** the comment still reads "`[INFO]` when only `hook_late` is (roadmap item 2.5), else `[WARN]`", while the code right below it (`:231-241`) writes the line at `[INFO]` whenever `report.warns` is false, and the two new counters do not warn (`src/logging/counters.rs:128-130`). The lane changed the rule and updated it in five other places (the counters module doc, the README, the config reference, the building page, the glossary) but not in the file that owns the behaviour.
- **Impact:** documentation only. A reader of the rustdoc is told the opposite of what the code does.
- **Return to:** `developer` (one-line comment, same commit style as the module-doc fix in `d8daabb`).
- **Re-check condition:** the comment names the three quiet counters (`hook_late`, `callback_over_budget`, `callback_over_budget_with_action`) and roadmap item 3.5.

### F2. `book/src/architecture.md:370` still says "twelve counts" - **agree, follow-up**
- **Where:** `book/src/architecture.md:370` (`COUNTERS | twelve AtomicU64 counts and the longest callback`).
- **What:** there are **fifteen** counts now (`src/logging/counters.rs:23`, `SLOTS = 15`). The word was already stale at thirteen before this lane, and the lane fixed the same drift in `book/src/glossary.md:135` and `book/src/build-and-run.md:147`.
- **Impact:** documentation only.
- **Return to:** `doc-writer` - but not this lane: the cut's touch set and ruling 4 assign `architecture.md` to the Phase 3 book sync, and this lane corrected only the two pages the ruling named.
- **Re-check condition:** the book sync's diff carries "fifteen" there, next to the closure of the other item-3.5 rows.

### F3. The tester's new test asserts a wall-clock budget - **partly agree, follow-up**
- **Where:** `src/hook/keyboard_hook_callback.rs:1810-1885`, the assertions at `:1834-1837` and `:1858-1861`.
- **What:** the claim in the review (M2) is **right about the mechanism** - the test makes the callback slow enough (100 000 bindings) to cross the 100 us budget and then asserts that it really did, so the suite's green depends on the machine being slow enough. The claim is **wrong about the margin**. The reviewer derived 2-4 ns per binding from the *release* bench rows (R19 at 0.3-0.4 us for 50 bindings); the test runs in the **dev** profile, which is unoptimised. The tester's own instrumented run (`mut-newtests2.txt`) measured `ran=2.618 ms` and `ran=2.9936 ms` - a **26x to 30x** margin over the 100 us threshold, not 2x to 4x. A machine would have to be about 26 times faster than this one for the assertion to fail.
- **Impact:** low. The test fails loudly rather than passing vacuously if the walk ever gets cheap, and the third scenario (a callback inside the budget moves neither counter) retries three times so a preempted machine does not make it flaky.
- **Cost worth noting:** the test allocates about 40 MB and takes about 110 ms (my measurement of three runs: 112.1 / 110.1 / 110.6 ms) inside the default suite.
- **Return to:** `developer`, when the context is fresh - the reviewer's direction is still the better shape: pick the counter in a pure helper (for example `Counter::for_over_budget(ran_action)` beside `over_budget`, `src/logging/counters.rs:167-172`) and test the split without a 100 us callback at all.
- **Re-check condition:** the split is pinned by a pure function, and the default suite no longer contains a timing-dependent assertion.

### F4. The roadmap's status line and known issue 80's manual check - **follow-up, doc-writer / Phase 3 book sync**
- **Where:** `book/src/roadmap.md` (item 3.5's "Status after Phase 2" still says the budget "remains"), `book/src/audit.md` (untouched), and the roadmap's manual-check list (no check for known issue 80).
- **What:** the lane's acceptance line (c) is now met, and the plan's D4 wants the R17f evidence recorded and an AutoHotkey `WinActivate` + `Send` check (N = 50) added to the roadmap's manual-check list. Neither the status line nor the check is in this lane's touch set; the plan and the scope report both put them in the book sync ("the closure rows (Sync)", `plan_draft.md` C1 and section 5 item 3).
- **Return to:** `doc-writer`, in the Phase 3 book sync.
- **Re-check condition:** item 3.5's status names the R19 family's gate and its measured figures, and known issue 80's status names R17f and the manual check.

### F5. The orchestrator's post-merge chore - **not the lane's**
- CLAUDE.md principle 1's list of sanctioned hook-path additions should name the counter's one comparison; the bench rules for the R19 family belong in CLAUDE.md and `.claude/agents/tester.md`. The lane's spec assigns this to the orchestrator after the merge.

## Positives

- The hook-path cost is exactly what the cut promised: one comparison on the already computed `ran`, one atomic RMW only past the budget, nothing else (`src/hook/keyboard_hook_callback.rs:459-470`).
- The counter is evidence and never a gate: `warns` is false for both new counters, the summary's rule keeps its shape, and "a count is evidence and not a verdict" reached the counters module doc, the README, the config reference, the building page and the glossary.
- The threshold lives in one place (`CALLBACK_BUDGET`, `over_budget`) and is unit-tested at 99 / 100 / 101 us.
- The bench's config is machine-independent by construction (no `block_original_combo`, the four blockers built in code) and a test tripwires the count at 50.
- R19 and R19w are constructed through the same function (`r19_unbound_key`, `src/bench.rs:841-850`), so the comparison p3-3.2 will read is like for like - with the p50 caveat recorded above.
- The lane's own tests did not pin three of the lane's claims, and the tester found that with three mutations and closed it with two test-only commits. The gap was real and the closure is narrow.
- The developer's report is honest about the things that hurt the lane (the p50 on the key-up half, the log's new rhythm, the field counts not measuring the fifty-binding budget, the rewritten first commit).

## Notes for later lanes

- **For p3-3.2-seq-chord-matching:** the gate it inherited ("H R19w p50 <= H R19 p50 + 0.1 us") compares two key-up tails and would hold before and after the before-match title read is removed. The title read shows in the mean (0.409 against 0.250 us) and in the max. The cut of p3-3.2 must decide what it gates on - a key-down-only row (a new id), a different statistic, or a change of the row construction (a ruling). `notes-from-lane-1.md` says the same; I confirm it from the numbers.
- **For p3-3.2's tester:** R19w is excluded from every gate when the foreground window has no title (the NOT MEASURED rule of ruling I3). The tester must run the bench with a titled foreground window and report the row's status, or the comparison is skipped silently.
- **For every later lane's bench:** the R19 family is now the reference for the fifty-binding key path, and the comparison rule for a later lane is p50 against its own parent (D10's R4 rule), not p99.
- **For the Phase 3 book sync:** F2, F4 and the R8-ABAB / R16m evidence rows all land there.

## Merge readiness

**Yes - the lane is ready for `git merge --no-ff perf/budget-bench` into `master`.**

- `master` = `7b107c0` = `origin/master` = `git merge-base master HEAD`, and the branch is 11 commits ahead of it with no conflict markers in the diff and a clean working tree. The merge is therefore conflict-free by construction, and the merge commit's tree is **identical** to HEAD `9f6858a`'s tree.
- **The gate is green on the merge result as far as I can tell without merging:** the merge changes no file, so the sources, `Cargo.lock` and the test set of the merge result are exactly the ones I ran the gate on at HEAD (fmt exit 0, clippy `-D warnings` exit 0, 1019 passed / 0 failed / 9 ignored). The one thing I cannot assert from here is the merge commit's own build artefact, because I am not allowed to merge or to push; the orchestrator's merge step should run the three gates on the merge commit itself before pushing.
- Nothing in the lane needs the owner, no manual check gates the merge, and no daemon has to run for it.
