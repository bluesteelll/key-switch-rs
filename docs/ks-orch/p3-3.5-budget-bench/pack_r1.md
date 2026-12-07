# Context pack r1: p3-3.5-budget-bench (verify round 1)

Branch `perf/budget-bench`, HEAD `d8daabbd767f010b33d846acab8ccb2a89b3ede7`, parent master `7b107c08e252f2faff12e3460de4c98fecf92fe5`.
Checkout read: `C:\projects\switch-rs` (read-only). Lane dir: `C:\projects\tmp\ks-orch\p3-3.5-budget-bench`.
Facts only; each with file:line. Nothing here is a verdict.

## 1. Scope and delta

`
$ git log --oneline master..HEAD
d8daabb logging: the counters module names the over-budget counters
617a818 docs: the fifty-binding bench rows and the over-budget counters
f6ac25c hook: count the callbacks that ran past the 100 us budget
d537ede logging: the over-budget counters count the callbacks past the budget
9665892 test: a callback of 100 us or more is over the budget
a538404 bench: rows R17f and R17p, the cost of a foreground read and a post
a576176 bench: rows R19, R19b, R19c and R19w, the fifty-binding key path
1a09e81 bench: the fifty-binding budget config, in one place
160487f test: the fifty-binding budget config has the documented shape

$ git diff --stat master...HEAD
 CHANGELOG.md                       |  19 ++
 README.md                          |  13 +-
 book/src/build-and-run.md          |   2 +-
 book/src/config/errors.md          |   2 +-
 book/src/glossary.md               |   2 +-
 src/bench.rs                       | 637 ++++++++++++++++++++++++++++++++++++-
 src/hook/keyboard_hook_callback.rs |  50 ++-
 src/hook/main_thread.rs            |  15 +-
 src/logging/counters.rs            | 124 ++++++--
 src/logging/writer.rs              |   8 +-
 10 files changed, 831 insertions(+), 41 deletions(-)
`

Per-commit file counts (from `git log --stat master..HEAD`):
- `160487f` (red) 1 file, +161 — `src/bench.rs` tests only.
- `1a09e81` 1 file, +198/-1 — `src/bench.rs` (the config).
- `a576176` 2 files, +157/-1 — `src/bench.rs` plus one more file (header rows and imports).
- `a538404` 1 file, +130 — `src/bench.rs` (R17f, R17p).
- `9665892` (red) 1 file, +38 — `src/logging/counters.rs` tests only.
- `d537ede` 2 files, +65/-19 — `src/logging/counters.rs` + `src/logging/writer.rs`.
- `f6ac25c` 2 files, +43/-11 — `src/hook/keyboard_hook_callback.rs` + `src/hook/main_thread.rs`.
- `617a818` 5 files, +32/-6 — the five doc files.
- `d8daabb` 1 file, +7/-3 — `src/logging/counters.rs` module doc only.

No dependency change: `Cargo.toml` and `Cargo.lock` are absent from `git diff --name-only master...HEAD`.
No `SendInput` and no new hook: the added `unsafe` lines in the diff are all in `src/bench.rs` (test-only file; `src/lib.rs:15-17` gates `mod bench;` behind `#[cfg(test)]`).

## 2. File map

### `src/logging/counters.rs` (the counter, the pure helper, the threshold)
- `:1-18` — module doc, rewritten by `d8daabb`: names `CALLBACK_BUDGET`, the two counter names, "one comparison per callback, and one atomic RMW only for a callback that passed the budget", and the INFO rule ("information when only `hook_late` or the two over-budget counters are (roadmap items 2.5 and 3.5)").
- `:23` — `const SLOTS: usize = 15;` (was 13).
- `:79-86` — the two new variants: `CallbackOverBudget` (doc: "ran 100 us or more, the budget of the hot path (roadmap item 3.5), and ran no action on the hook thread. A callback the OS preempted lands here too, so a count is evidence and never a verdict on the decision path.") and `CallbackOverBudgetWithAction` ("ran 100 us or more and ran an action on the hook thread: the action's own cost is inside the measured time").
- `:91` — `pub const ALL: [Counter; SLOTS]`; the two new entries are the last two, `:105-106`.
- `:114` — `pub fn warns(self) -> bool`; the false arms for `HookLate`, `CallbackOverBudget`, `CallbackOverBudgetWithAction` are `:128-130`.
- `:135` — `impl fmt::Display for Counter`; the two new arms are `:151-152` (`"callback_over_budget"`, `"callback_over_budget_with_action"`).
- `:160` — `pub const SLOW_CALLBACK` (unchanged, 5 ms).
- `:165` — `pub const CALLBACK_BUDGET: Duration = Duration::from_micros(100);` (new).
- `:167-172` — `pub fn over_budget(ran: Duration) -> bool { ran >= CALLBACK_BUDGET }` (new, pure, no state).
- `:200` — `fn slot(&self, counter: Counter) -> &AtomicU64`; the two new arms are `:215-216` (`counts[13]`, `counts[14]`).
- `:221-224` — `pub fn bump`: `self.slot(counter).fetch_add(1, Ordering::AcqRel);` with the comment "AcqRel, the house default for an RMW".
- `:295-317` — `pub fn summary(snapshot) -> Option<Report>`: returns `None` only when every count is 0 and no callback reached `SLOW_CALLBACK`; `warns` is `slow || any(count > 0 && counter.warns())` (so an over-budget count alone produces a line at INFO).
- Tests touched: `:359` `the_summary_names_every_counter_once_one_is_non_zero` (expected string carries the two fields); `:373` `hook_late_alone_is_reported_at_info_and_with_another_count_at_warn`, whose blanket assertion is `:408-415` (`for counter in Counter::ALL { let quiet = matches!(counter, HookLate | CallbackOverBudget | CallbackOverBudgetWithAction); assert_eq!(counter.warns(), !quiet, ...) }`); `:420` `a_dropped_paste_is_reported_and_warns` (renamed; asserts the paste keeps its place, the two new counters come after it, and it still warns); `:447` `take_returns_the_counts_and_resets_them` (counts array now 15 wide); `:481` `a_slow_callback_alone_is_reported_and_a_fast_one_is_not`; `:534` `a_callback_of_the_budget_is_over_it` (new: 99 us false, 100 us true, 101 us true, ZERO false); `:544` `the_over_budget_counters_are_named_and_do_not_warn` (new: the two `Display` names, both `warns()` false, the summary names the counter and `!report.warns`); `:572` `counter_names_are_snake_case` (the name list grew to 15).

### `src/hook/keyboard_hook_callback.rs` (the hook path)
- `:46-49` — module doc item 9 added by `f6ac25c`: "counts a callback of 100 us or more, the budget of the hot path (roadmap item 3.5), in `callback_over_budget` or `callback_over_budget_with_action`: one comparison per callback and one atomic RMW only for a callback that passed the budget".
- `:312-341` — `pub(super) fn carry_out(hook, decision) -> bool` (was `()`): returns whether the menu mask key or a fast action ran on this thread. Doc: "A slow action is queued for the executor and runs there, so it does not count".
- `:343-360` — `fn dispatch(hook, action) -> bool` (was `()`): `true` when a fast action ran here, `false` when the action was queued for the executor.
- `:415` — `keyboard_hook_callback`. `:460` — `counters::record_callback(ran);`. `:461-470` — the new block: `if counters::over_budget(ran) { counters::bump(if ran_action { Counter::CallbackOverBudgetWithAction } else { Counter::CallbackOverBudget }); }`. The `ran_action` value comes from `decide_event`/`carry_out` at `:451-458` (`None => (false, false)`).
- `:502` — `fn late_callback` (unchanged).

### `src/hook/main_thread.rs` (the caller and the test-only probe accessor)
- `:776-786` — new `#[cfg(test)]` accessor (attribute at `:783`): `pub(crate) fn foreground_title(&self) -> Option<String> { with_main(|main| main.foreground.read_title()).flatten() }`. Doc names it "the same source the engine reads, so that a probe and the engine cannot disagree about the title" and "The bench's title probe is the only reader".
- `:864-866` — the main loop's timer drain: `let _ = carry_out(hook, decision);` with the comment "Not a hook callback: the main thread's timer drain is not counted in the over-budget counters."
- `:773-775` — `pub(crate) fn refresh_foreground()` (unchanged; the bench calls it at `src/bench.rs:1795`).

### `src/logging/writer.rs` (the three hard-coded counters lines)
- `:360` — the expected `[WARN] counters since the last report: ...` line, now with `callback_over_budget=0 callback_over_budget_with_action=0` before `longest_callback_us=0`.
- `:371` `a_report_whose_only_count_is_hook_late_is_written_at_info`; its expected line at `:384` carries the two new fields at 0 and keeps `[INFO]`.
- `:389` `a_flush_reports_a_slow_callback`; its expected line at `:399` carries the two new fields at 0 and `longest_callback_us=7000`.
- `:496` — the counts array in the dropped-line test grew to 15: `[0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]`.

### `src/bench.rs` (the rows and the config; test-only file)
- `:14-18` — the standing claim: "No test installs a hook here or injects input: the adapter rows call the extern callback the way the dispatcher would, with no hook installed...; the loop rows send `WM_NULL` to a message-only window of this process."
- `:130-155` — the header's row list for the new rows: R19 `:130-132`, R19b `:133-135`, R19c `:136-139`, R19w `:140-145` (mentions the foreground cache and NOT MEASURED), R19e `:146-149`, R17f `:150-151`, R17p `:152-154`.
- `:191-192` — the new imports `use crate::data::binding::{Binding, BlockerMode};` and `use crate::data::condition::Condition;` (`:193` `KeyCombination`).
- `:312-321` — the doc of `BUDGET_CONFIG` ("46 + 4 = 50"; "No binding sets `block_original_combo`, so the loader adds no blocker of its own and reads no registry").
- `:322-398` — `BUDGET_CONFIG`: 46 RON bindings (2 template, 20 plain `keys`, 8 `keys` with `when:`, 8 deferred Tap/Hold/DoubleTap, 4 chords, 4 sequences).
- `:400-474` — `BUDGET_TITLE_CONFIG`: the same 46 with four `when: TitleContains("no-such-title")` clauses — chord F9+F10 (`:461`), chord F13+F14 (`:463`), sequence Ctrl+U/Ctrl+V (`:468`), sequence Ctrl+Y/Ctrl+Z (`:470`).
- `:476-489` — `fn budget_blockers()`: four `Binding::new_auto_blocker(hotkey, BlockerMode::Swallow)` for Ctrl+Alt+Delete, Alt+Tab, Ctrl+Shift+Escape, Ctrl+Esc.
- `:491-494` — `fn budget_bindings()`; `:496-499` — `fn budget_title_bindings()`; `:501-508` — `fn budget_bindings_of(ron)`: `from_ron_str(ron).expect("invariant: the bench configs load")`, then `extend(budget_blockers())`, then `sort_by_specificity(&mut bindings)`.
- `:841-850` — `fn r19_unbound_key(bindings, events)`: `get_hook().update_bindings(bindings)`, then `[WM_KEYDOWN, WM_KEYUP].iter().cycle().take(events)`, each timed.
- `:857-868` — `fn r19b_conditional_key_down(events)`: F5 key-down timed, F5 key-up untimed, `fast_actions_run()` drained after every sample.
- `:875-887` — `fn r19c_chord_key_down(events)`: one untimed F9 down/up before the samples (starts the chord), then F9 key-down timed and key-up untimed.
- `:889-907` — `fn r19w_row(main, events) -> Row`: `let title_read = main.foreground_title().is_some();` (`:896`), then `r19_unbound_key(budget_title_bindings(), events)`; the `what` text is the normal sentence when `title_read` and `"NOT MEASURED, the foreground window has no title: ..."` when not (`:900-904`).
- `:914-930` — `fn r19e_engine(samples, events)`: `Engine::on_key` over the typing script, 1000 events per sample, a fresh `Engine` per sample, the sample being `begun.elapsed() / divisor`.
- `:935-945` — `fn foreground_window() -> Option<HWND>` (one `GetForegroundWindow`, SAFETY comment).
- `:947-954` — `fn r17f_foreground_window(count) -> (Vec<Duration>, bool)`: `per_call(count, 1000, ...)`, the flag is `before && reads()`.
- `:957-960` — `const R17P_MESSAGE: u32 = WM_APP + 0x17;` and `const R17P_CLASS: PCWSTR = w!("ks-bench-r17p");`.
- `:963-975` — `unsafe extern "system" fn r17p_proc`, passing the message to `DefWindowProcW`.
- `:979-1035` — `fn r17p_post_message(count)`: registers the class, creates an `HWND_MESSAGE` window, times one `PostMessageW` per sample, drains with `PeekMessageW`/`DispatchMessageW` outside the timing, then `DestroyWindow` + `UnregisterClassW`.
- Driver: `:1795` `main.refresh_foreground();`, `:1796` `rows.extend([` — the R19 family sits inside that block, after the refresh: R19 `:1870-1874`, R19b `:1875-1879`, R19c `:1880-1884`, `r19w_row(&main, 2_000)` `:1885`, R19e `:1886-1890`. The R17f/R17p calls are at `:1898-1899`; their rows are R17f `:1919-1927` and R17p `:1928-1932` (after the existing R17c `:1901-1909` and R17g `:1910-1918`).
- Tests (new `#[cfg(test)] mod tests`, `:1978-2138`): `struct BudgetShape` `:1988-1997`; `const BUDGET_SHAPE` `:1999-2006` (combos 42, chords 4, sequences 4, auto_blockers 4, conditional 8, deferred 8); `impl BudgetShape { fn total() }` `:2008-2014` (`combos + chords + sequences`); `of_kind` `:2016-2018`; `is_combo`/`is_chord`/`is_sequence` `:2020-2030`; `trigger_key_groups` `:2034-2043`; `mentions_title` `:2045-2052`; `the_budget_config_has_fifty_bindings_of_the_documented_kinds` `:2055-2096`; `the_title_budget_config_differs_only_in_four_title_conditions` `:2099-2137`.

### `CHANGELOG.md`
- `:12` `## [Unreleased]`, `:14` `### Added`, `:345-350` the bench rows entry, `:351-358` the two counters entry, `:359` `### Changed`, `:361-367` the counters-line entry (two more fields, `[INFO]` when one of them is the only count that is not 0, "the line appears on roughly a third of the minutes on the owner's machine").

### `README.md`
- `:891-904` — the counters paragraph: the two new counters named, "Neither warns: a count is evidence, not a verdict, and a callback the OS preempted counts in the first one too", and the INFO rule extended to the three non-warning counters.

### `book/src/config/errors.md`
- `:272` — the counters line gains `callback_over_budget=N callback_over_budget_with_action=N` before `longest_callback_us=N`; the description names both counters, "Neither of the two warns: a count is evidence and not a verdict, and a callback the OS preempted counts in the first one too", "The daemon runs the owner's own config, not the fifty-binding config of the acceptance line, so these counts are not a measurement of that budget: only the bench measures it", and "on the owner's machine the line appears on roughly a third of the minutes".

### `book/src/build-and-run.md`
- `:147` — the same line; "one of the twelve counts" became "one of the fifteen counts"; the INFO rule now names the three non-warning counters.

### `book/src/glossary.md`
- `:135` — "Thirteen atomic counts" became "Fifteen atomic counts"; the two new counters described ("neither warns, since a count is evidence and not a verdict"); the INFO rule names `hook_late` and the two over-budget counters.

## 3. Gates, red-first chain, and what the tester owes

### The gate commands (CLAUDE.md:81-91)
- `cargo fmt --check`
- `cargo clippy --all-targets --locked -- -D warnings`
- `cargo test --locked`
- bench (counted apart, never a pass): `$env:KS_BENCH_OUT='<file>'; cargo test --release --locked --lib bench::latency_bench -- --ignored --exact --test-threads=1` (CLAUDE.md:87; `src/bench.rs:6-12`).

The developer's per-commit gate (impl.md "Gates"): `cargo fmt --check`, `cargo check --all-targets --locked`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo test --locked --lib bench::` (2 passed, 1 ignored), `cargo test --locked --lib logging::` (57 passed), `cargo test --locked --lib hook::` (207 passed, 2 ignored), `cargo test --locked --lib core::` (120 passed, 2 ignored). These counts are the developer's report; this pack did not re-run them.
The full `cargo test --locked` is the tester's (impl.md "Gates").
Baseline on master 7b107c0 (`C:\projects\tmp\ks-orch\baseline-gate.txt`): fmt clean; clippy no warning/error; `cargo test --locked` lib 1006 passed / 0 failed / 9 ignored, ipc_roundtrip 7 passed; rustc 1.100.1.

### The red-first chain (cut section 6, impl.md "Items"; the two red commits verified against the commits themselves)
1. **RED `160487f`** "test: the fifty-binding budget config has the documented shape". In that commit `src/bench.rs:1584` calls `budget_bindings()`, `:1628` calls `budget_bindings()`, `:1629` calls `budget_title_bindings()`; none of the three is defined in that commit (checked with `git show 160487f:src/bench.rs`). Predicted errors (impl.md): `error[E0425]: cannot find function 'budget_bindings' in this scope` at `src/bench.rs:1584:24` and `:1628:20`, `error[E0425]: cannot find function 'budget_title_bindings' in this scope` at `:1629:21`.
2. **GREEN `1a09e81`** "bench: the fifty-binding budget config, in one place" adds `BUDGET_CONFIG`/`BUDGET_TITLE_CONFIG` and the three builders (`src/bench.rs:322-508` at HEAD); the two tests go green (impl.md: "2 passed").
3. **GREEN `a576176`** "bench: rows R19, R19b, R19c and R19w" adds the four row functions and the driver entries.
4. **GREEN `a538404`** "bench: rows R17f and R17p".
5. **RED `9665892`** "test: a callback of 100 us or more is over the budget". In that commit `src/logging/counters.rs:489-492` call `over_budget(...)` (no definition in the commit) and `:498`/`:502`/`:505`/`:506`/`:509`/`:512` name `Counter::CallbackOverBudget` / `CallbackOverBudgetWithAction` (no such variants in the enum at that commit). Predicted errors (impl.md): `error[E0425]: cannot find function 'over_budget' in this scope` at `src/logging/counters.rs:489:18`, and `error[E0599]: no variant, associated function, or constant named 'CallbackOverBudget' found for enum` at `:498:22`.
6. **GREEN `d537ede`** "logging: the over-budget counters count the callbacks past the budget" adds the variants, `SLOTS` 15, `ALL`, `warns`, the Display arms, `CALLBACK_BUDGET`, `over_budget`, `slot`, and the writer's three expected lines (`src/logging/writer.rs:360`, `:384`, `:399`, `:496`).
7. **GREEN `f6ac25c`** "hook: count the callbacks that ran past the 100 us budget" (`carry_out`/`dispatch` return a bool; the callback bumps the counter; `main_thread.rs:866` ignores the result). No new test in this commit (impl.md: "green, no new test").
8. **GREEN `617a818`** "docs: ..." the five doc files.
9. **GREEN `d8daabb`** "logging: the counters module names the over-budget counters" — a module-doc-only change to `src/logging/counters.rs` (+7/-3).

### What the tester owes (not done by the developer)
- The developer's probe ran **HEAD only**: three runs on `617a818` and three on `a538404` (`bench-dev-probe.md`). There is **no parent run**: `bench-dev-probe.md` and impl.md open point 4 say the parent-versus-HEAD comparison is the tester's.
- The tester owes three runs on the parent **master 7b107c0** and three runs on **HEAD d8daabb** (CLAUDE.md:94 "Every lane runs it on its parent and on HEAD (3 runs each)").
- No existing row R1-R18 may regress under the comparison rules (CLAUDE.md:95-99): D10 (R1-R8, `docs/ks-orch/p2-2.2-timers/cut.md:194`), D14 (R9-R13, `docs/ks-orch/p2-2.3-control-window/cut.md:405-414`), the watchdog rule (R14 p50 <= R14c p50 + 300 ns; `docs/ks-orch/p2-2.4-watchdog/cut.md`), D13 (R16, R17t, R17a, R18; `docs/ks-orch/p2-2.5-latency-trim/cut.md:842-854`). "a breach is a defect unless the cut justified the extra work" (CLAUDE.md:99).
- The R19 family's own gate (spec.md "Acceptance"; cut section 7): R19, R19b, R19c, R19w p99 <= 100 us on HEAD, as the median of 3 runs' p99, in the tester's session. R19e, R17f, R17p are evidence with no gate.
- The ruling's attribution rule (rulings.md "M2"): for every R19 row the tester reports the three p99 values, the three p50 values and, from the same session, the p99 of an existing floor row (R1). A breach the floor row's p99 explains is machine noise; a breach the floor does not explain is a defect.

### The developer's probe numbers (`bench-dev-probe.md`)
- Median p99 of three runs on `617a818`: R19 0.400 us, R19b 0.600 us, R19c 0.600 us, R19w 1.200 us (bound 100 us). p50s: R19 0.300/0.300/0.300, R19b 0.400 x3, R19c 0.400 x3, R19w 0.200/0.600/0.300.
- Earlier set on `a538404` (before the counter): median p99 R19 0.400, R19b 0.500, R19c 0.400, R19w 0.700.
- Evidence rows on `617a818`: R19e p50 0.124-0.125 us, p99 0.198-0.244; R17f p50 0.002 us, p99 0.002-0.004; R17p p50 and p99 1.000.
- Load before each run: 2.9/1.0/1.1, 2.6/0.3/1.0, 3.1/0.7/1.9 percent CPU (idle).
- Mean: R19w 0.430/0.425/0.565 against R19 0.277/0.250/0.252 us on HEAD.

## 4. Pins: what may move, what may not

### May move (the lane is allowed to change these)
- The counters line's format and its INFO rule: two more fields; a line is now written when one of the two over-budget counters is non-zero (`src/logging/counters.rs:295-317`; `src/logging/writer.rs:360`, `:384`, `:399`). The number of counters: 13 -> 15 (`src/logging/counters.rs:23`).
- The composition test's kind numbers: the cut's "44 combos + 4 chords + 4 sequences" was replaced by one `BUDGET_SHAPE` (`src/bench.rs:1999-2006`: 42/4/4, the total asserted from the parts at `:2057-2060`) — authorised by rulings.md I1.
- The title test's assertion: the difference between the two configs instead of an absolute count (`src/bench.rs:2099-2137`) — authorised by rulings.md I2.
- R19w's NOT MEASURED behaviour and the foreground-cache probe (`src/bench.rs:896`, `:900-904`; `src/hook/main_thread.rs:783-786`) — authorised by rulings.md I3.
- The counter's wording ("no action ran on the hook thread", not "the decision path alone") and the docs' "evidence, not a verdict" (`src/logging/counters.rs:79-86`; `book/src/config/errors.md:272`; `README.md:891-904`) — authorised by rulings.md I4.
- The writer's three expected lines moved into the counters commit (M1) — authorised by rulings.md M1.
- The commit trailer: `Co-Authored-By: Claude MiniMax-M3.1-Flash 5.5 <noreply@anthropic.com>` (impl.md deviation 11) — the branch's convention differs from CLAUDE.md's "Opus for every role except the tester".

### Must not move
- **The R19 family bound**: p99 <= 100 us, median of 3 runs' p99, tester session (spec.md "Acceptance"; cut section 7; rulings.md M2: "The acceptance line stays as the spec states it"). The probe found no breach, so the bound, the statistic and the sample count are unchanged (impl.md "M2", deviation 6).
- **R19 versus R19w comparability** (p3-3.2-seq-chord-matching's gate "H R19w p50 <= H R19 p50 + 0.1 us"): the two rows must stay identically constructed — cut D6, rulings.md question 2 ("keep the rows identical to R19"); in the code both rows go through `r19_unbound_key` (`src/bench.rs:841-850`) with the same `[WM_KEYDOWN, WM_KEYUP].iter().cycle().take(events)` construction; only the bindings differ (`budget_bindings()` vs `budget_title_bindings()`).
- **The hook-path cost**: one `Duration` comparison on the already computed `ran`, and one atomic RMW only for a callback of 100 us or more (`src/hook/keyboard_hook_callback.rs:461-470`). No `log::` in `keyboard_hook_callback.rs` outside its tests; the scan lives in `src/logging/mod.rs:334-401` (`only_the_startup_banner_prints_outside_src_bin`, which reads the callback file and fails on any `log::` above the `#[cfg(test)] mod tests` marker) and `src/logging/mod.rs:405` (`the_functions_on_the_hook_path_log_nothing`). No new `unsafe` block in the product code (the only added `unsafe` is in the test-only `src/bench.rs`). No new dependency (`Cargo.toml`/`Cargo.lock` absent from the diff). No new `SendInput` path.
- **The scan tests must stay green**: `src/logging/mod.rs:334` (`only_the_startup_banner_prints_outside_src_bin`, which contains the callback file's no-`log::` scan at `:364-394`) and `src/logging/mod.rs:405` (`the_functions_on_the_hook_path_log_nothing`).
- **The NOT MEASURED rule for a titleless foreground**: a row whose foreground window has no title is reported as NOT MEASURED and excluded from the gate and from p3-3.2's comparison (rulings.md I3; the pattern already in the bench at `src/bench.rs:1919-1927` for R17f and `:1901-1918` for R17c/R17g). The probe reads the title through the same source the engine reads: `main.foreground_title()` -> `with_main(|main| main.foreground.read_title())` (`src/hook/main_thread.rs:783-786`).
- **"Evidence, not a verdict"**: the two counters are INFO (`warns` false, `src/logging/counters.rs:129-130`); the docs say a count is evidence and not a verdict (`src/logging/counters.rs:79-82`; `book/src/config/errors.md:272`; `README.md:891-904`; `book/src/glossary.md:135`); manual check 2's expectation is "a non-zero count is expected and is not by itself a defect" (impl.md "Manual checks").
- **The bench installs no hook and injects nothing**: `src/bench.rs:14-18` unchanged; the diff adds no `SendInput`, no hook installation and no registry write.
- **No existing row R1-R18 may regress** (CLAUDE.md:95-99; D10 / D14 / L3 / D13).

## 5. Open points and the critique's findings as implemented

### Critique findings (critique.md) and the developer's implementation (impl.md "Remarks")
- **I1** (the composition test's kind counts cannot pass) — "RESOLVED at `src/bench.rs:1988-2008` and `:2055-2097`": the shape is stated once in `BUDGET_SHAPE` and the test asserts the total from the parts (`BUDGET_SHAPE.total()`, `src/bench.rs:2008-2014`).
- **I2** (the title count is false for both configs) — "RESOLVED at `src/bench.rs:2099-2146`": the test compares the two binding lists and asserts the difference (exactly four differ, each with an `Always` base condition whose new condition mentions a title, each a chord or a sequence) — `src/bench.rs:2124-2136`.
- **I3** (R19w can pass without measuring) — "RESOLVED at `src/bench.rs:888-912` and `src/hook/main_thread.rs:777-786`": the probe reads the title through the main thread's foreground cache and a titleless foreground yields NOT MEASURED.
- **I4** (the counter turned into a gate) — "RESOLVED at `src/logging/counters.rs:79-86`, `book/src/config/errors.md:272`, `README.md:888-904`, `book/src/build-and-run.md:147`, `book/src/glossary.md:135`".
- **M1** (the writer's three hard-coded lines were in no commit) — "RESOLVED at `src/logging/writer.rs:360`, `:384`, `:399` and `:496`".
- **M2** (no decision rule for a failing probe) — "RESOLVED": the probe is `bench-dev-probe.md`; no breach, so nothing changed. The ruling's rule itself (rulings.md "M2") is the decision rule for the tester.

### Deviations from the cut (impl.md "Deviations", 12 items) — where each lands in the tree
1. The composition test's kind counts (I1) — `src/bench.rs:1988-2014`, `:2055-2096`.
2. The second test pins the difference (I2) — `src/bench.rs:2099-2137`.
3. R19w reports NOT MEASURED; the probe reads the cache (I3) — `src/bench.rs:889-907`, `src/hook/main_thread.rs:776-786` (the `#[cfg(test)]` accessor; the shipped daemon is unchanged because the attribute is `cfg(test)`).
4. The counter is described as evidence (I4) — `src/logging/counters.rs:79-86`, `book/src/config/errors.md:272`, `README.md:891-904`, `book/src/build-and-run.md:147`, `book/src/glossary.md:135`.
5. The writer's three tests are in the counters commit (M1) — `src/logging/writer.rs:360`, `:384`, `:399`, `:496`.
6. The probe follows the ruling's decision rule (M2) — `bench-dev-probe.md`.
7. R19e has no commit in the cut's plan; it went into the evidence-rows commit (4) with R17f and R17p — `src/bench.rs:914-930` (function), `:1886-1890` (driver entry), added by `a538404`.
8. The R19w driver entry is a function call, not a literal `Row`, because its text depends on a probe taken right before that row — `src/bench.rs:1885` (`r19w_row(&main, 2_000)`); the probe is inside the function at `:896`.
9. `a_dropped_paste_is_reported_last_and_warns` was renamed to `a_dropped_paste_is_reported_and_warns` — `src/logging/counters.rs:420-444`; it asserts the paste keeps its place, the two new counters come after it, and it still warns.
10. The header's lines for R17f and R17p landed in commit 3, one commit before the rows themselves — `src/bench.rs:150-154` (header) vs `:947-1035` (rows).
11. The commit trailer names the model that ran (`MiniMax-M3.1-Flash`) instead of CLAUDE.md's "Opus for every role except the tester".
12. Commit 1 was written twice (the first was not `cargo fmt --check` clean); redone with `git reset --soft` before any other commit.

### Open points (impl.md "Open points", 6) as they stand in the tree
1. **The p50 of the R19 family lands on the key-up half.** R19 and R19w time the key-down and the key-up alternately (`src/bench.rs:844-847`: `[WM_KEYDOWN, WM_KEYUP].iter().cycle()`), and the key-up is the cheaper half (the title is read on a key-down only), so the p50 of both rows is the slowest key-up sample; R19's and R19w's p50s are equal within the noise and the p3-3.2 gate compares two key-up tails. The title read shows in the mean (0.430 against 0.277 us on HEAD) and in the max. The construction is cut D6 and the ruling confirmed it, so the lane did not change it.
2. **The counters line now appears on roughly a third of the minutes** (a minute with one over-budget callback writes a line where the line was written before only for a non-zero count or a callback of 5 ms or more). In the changelog (`CHANGELOG.md:361-367`) and in the config reference (`book/src/config/errors.md:272`).
3. **The field counts are not a measurement of the fifty-binding budget** (the daemon runs the owner's config). In the book page and the README.
4. **The bench was not run on the parent** — the three probe runs are on HEAD (`617a818`, `a538404`); the parent-versus-HEAD comparison is the tester's.
5. **`mdbook` is not installed on this machine**, so the book was not built and its links were not checked.
6. **The bench file's line endings**: `cargo fmt` rewrote `src/bench.rs` with LF; git stores LF anyway (`core.autocrlf=true`).

### Manual checks (owner, later batch) — impl.md "Manual checks"; cut section 9
- No `#[ignore = "manual: ..."]` test was added by the lane. The two checks are readings of `%LOCALAPPDATA%\key-switch-rs\daemon.log`: count the `counters since the last report:` lines with `callback_over_budget>0` and `callback_over_budget_with_action>0` and read `longest_callback_us` on the same lines (check 1, about a week of use); the same reading on an idle machine (check 2). Check 2's expectation in impl.md: "The owner's own log shows a callback of 100 us or more in 22 of 74 reported minutes with two bindings, so a non-zero count is expected and is not by itself a defect" (cut section 9's original wording was "No line with `callback_over_budget` above 0" — that is the text I4 changed).

## 6. Facts about the surrounding code the checkers touch
- The engine asks a sequence's and a chord's `when:` before their keys are compared (`src/engine/mod.rs:860`, `:892`); a `keys` binding's `when:` is asked after its keys match (`src/engine/winner.rs:79-84`). The four added title clauses are therefore on chords and sequences (cut section 3.2 table; `src/bench.rs:461`, `:463`, `:468`, `:470`).
- `read_title` returns `None` for a window of this process and for a window with no title (`src/platform/foreground.rs:156-161`).
- `summary` returns `None` only when every count is 0 and no callback reached `SLOW_CALLBACK` (`src/logging/counters.rs:297-300`); the writer reports every 60 s and at exit (`src/logging/mod.rs:49` `REPORT_PERIOD`).
- The counters' pairing read is `Counters::take`, which swaps the counts to 0 (`src/logging/counters.rs:221-224` is `bump`; the take is in the same impl block).

## 7. Not covered
- Not run by this pack: `cargo fmt --check`, `cargo clippy`, `cargo test`, the bench. Every test count in section 3 is the developer's report from impl.md, not a re-run.
- Not read: the full bodies of `src/engine/mod.rs`, `src/engine/winner.rs`, `src/data/condition.rs`, `src/platform/foreground.rs`, `src/config/loader.rs` — cited by line only, from the cut's re-location table and from the code's own references.
- Not read in full: the tail of `critique.md` (the closing of M2 and the final sections were cut by the reader's output cap); `bench-dev-probe-table.md` (the per-run raw tables); `phase-3/plan_draft.md` and `phase-3/scope/3.5-budget.md` (the phase-plan allocation is taken from the cut and the rulings).
- Not checked: the Phase 2 archive cuts `docs/ks-orch/p2-2.2-timers/cut.md` (D10 read at `:179-198`), `docs/ks-orch/p2-2.3-control-window/cut.md` (D14, `:405-414`), `docs/ks-orch/p2-2.4-watchdog/cut.md`, `docs/ks-orch/p2-2.5-latency-trim/cut.md` (D13, `:842-854`) — those line numbers are the cut's and CLAUDE.md's citations, not verified in this pack.
- Not verified: that the nine commits are individually green/red as claimed beyond the two red commits (the two red commits' missing definitions were verified by reading the commit contents; the other commits' gate results are the developer's report).
- Not verified: the bench numbers in `bench-dev-probe-table.md` and the claim that the three probe runs were on an idle machine (the CPU percentages are the developer's own).
- Not read: `book/src/audit.md` (KS-01..KS-42) and `book/src/roadmap.md` beyond `:762-777` (item 3.5 and its acceptance line "The callback stays under 100 us with 50 bindings").
- Not checked: `docs/ks-orch/p3-3.5-budget-bench/` in the repo archive, and `.claude/agents/tester.md` (the cut proposes an orchestrator chore there; the file was not read).
