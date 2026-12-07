# Tester: p3-3.5-budget-bench / roadmap 3.5 "Hot-path budget" (HEAD 9f6858a vs parent 7b107c0)

Verdict: GREEN

Lane: `perf/budget-bench`, cut from master `7b107c08e252f2faff12e3460de4c98fecf92fe5`.
Developer's HEAD `d8daabbd767f010b33d846acab8ccb2a89b3ede7`; branch HEAD after the tester's two
`Tests:` commits `9f6858a`. The diff `d8daabb..9f6858a` touches only two `#[cfg(test)] mod tests`
blocks (`src/bench.rs` +24, `src/hook/keyboard_hook_callback.rs` +131); no product code changed, so
the bench numbers of `d8daabb` are the numbers of the branch HEAD.

## Gate (HEAD)

Both HEADs, in the lane tree `C:\projects\switch-rs`, exactly the gate commands:

| Command | `d8daabb` (developer's HEAD) | `9f6858a` (branch HEAD) |
|---|---|---|
| `cargo fmt --check` | OK (exit 0) | OK (exit 0) |
| `cargo clippy --all-targets --locked -- -D warnings` | OK (exit 0, no warning) | OK (exit 0, no warning) |
| `cargo test --locked --no-fail-fast` | OK | OK |
| `cargo build --release --locked` | OK (exit 0) | OK (exit 0) |

`d8daabb`:

```
     Running unittests src\lib.rs
running 1019 tests
test result: ok. 1010 passed; 0 failed; 9 ignored; 0 measured; 0 filtered out; finished in 3.34s
     Running unittests src\bin\swch.rs
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests\ipc_roundtrip.rs
running 7 tests
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.00s
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

`9f6858a`:

```
     Running unittests src\lib.rs
running 1021 tests
test result: ok. 1012 passed; 0 failed; 9 ignored; 0 measured; 0 filtered out; finished in 3.38s
     Running unittests src\bin\swch.rs
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests\ipc_roundtrip.rs
running 7 tests
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.01s
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

Counts, kept apart: **1017 passed, 0 failed, 9 ignored** on `d8daabb` (1010 lib + 7 ipc_roundtrip);
**1019 passed, 0 failed, 9 ignored** on `9f6858a` (1012 lib + 7 ipc_roundtrip). The two
`running 0 tests` targets are the `swch` binary's own target (no tests by design, not a filtered run)
and the doc-test target; the lib target ran 1021 tests.

The 9 ignored, none added by the lane, none run (no `--ignored`, no `--include-ignored`):

- `system::registry.rs:479` - manual: set the input language hot key, then restore it (writes a registry value; not run).
- `platform::foreground.rs:488` - manual: focus a Notepad window within 5 s.
- `platform::focus.rs:186` - manual: click into a Save As dialog's File name box.
- `platform::desktop.rs:58` - manual: run at the unlocked desktop.
- `hook::ipc_server.rs:410` - manual: hold the daemon's pipe for 60 s.
- `hook::keyboard_hook_callback.rs:1774` - manual: injects vk 0xE8 into the live input stream.
- `core::executor::mod.rs:1986` - manual: opens a URL through a real executor thread.
- `core::executor::mod.rs:2001` - manual: types a phrase through a real executor thread.
- `bench.rs:1736` - bench: the latency bench (counted apart, never a pass).

Test-count delta against the baseline (master, 1006 passed / 9 ignored): the lane adds 4 tests and
renames 1 (`a_dropped_paste_is_reported_last_and_warns` -> `..._and_warns`), verified by diffing the
test lists of the two trees: parent 1013 tests in release, HEAD 1017 (the two `debug_hold` tests are
`#[cfg(debug_assertions)]` and are absent in a release listing).

## Red-first replay

Both red commits of the pack, replayed in scratch worktrees with their own `CARGO_TARGET_DIR`
(`<lane>/target-wt/replay`), and, as the parent itself, with the red commit's test file copied onto
master `7b107c0` (`git checkout <red> -- src/<file>`).

| Test | On the red commit | On the parent 7b107c0 + that test file | On HEAD | Note |
|---|---|---|---|---|
| `bench::tests::the_budget_config_has_fifty_bindings_of_the_documented_kinds` | compile-red at `160487f`: `error[E0425]: cannot find function \`budget_bindings\` in this scope` (x2), `... \`budget_title_bindings\` ...` (x1), `could not compile \`key-switch-rs\` (lib test) due to 3 previous errors`, exit 101 | same 3 errors, exit 101 | ok | compile-red, carried by M3 |
| `bench::tests::the_title_budget_config_differs_only_in_four_title_conditions` | compile-red at `160487f` (same 3 errors) | same 3 errors, exit 101 | ok | compile-red, carried by M5 |
| `logging::counters::tests::a_callback_of_the_budget_is_over_it` | compile-red at `9665892`: `error[E0425]: cannot find function \`over_budget\` in this scope` (x4), `error[E0599]: no variant, associated function, or constant named \`CallbackOverBudget\` found for enum` (x3) and `... \`CallbackOverBudgetWithAction\` ...` (x2), `could not compile ... due to 9 previous errors`, exit 101 | same 9 errors (plus the 3 bench ones still staged), exit 101 | ok | compile-red, carried by M1 |
| `logging::counters::tests::the_over_budget_counters_are_named_and_do_not_warn` | compile-red at `9665892` (same 9 errors) | same, exit 101 | ok | compile-red, carried by M6 |

Green on HEAD, targeted (so that no `running 0 tests` hides):

```
$ cargo test --locked --lib bench::tests::
running 3 tests
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 1018 filtered out; finished in 0.00s
$ cargo test --locked --lib logging::counters::tests::
running 12 tests
test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 1009 filtered out; finished in 0.00s
```

Both reds are compile-red (the API under test does not exist on the parent), so they prove nothing about
behaviour on their own: each is carried by a mutation below (M1, M3, M5, M6).

## Mutations

Seven mutations of my own, one at a time, in a scratch worktree at HEAD with its own
`CARGO_TARGET_DIR` (`<lane>/target-wt/mut`). Each was reverted with `git checkout -- .` and
`git diff --exit-code` came back clean ("REVERTED-CLEAN" for all seven).

| # | File:line | Mutation | Must be caught by | Result |
|---|---|---|---|---|
| M1 | `src/logging/counters.rs:171` | `over_budget`: `ran >= CALLBACK_BUDGET` -> `ran > CALLBACK_BUDGET` | `logging::counters::tests::a_callback_of_the_budget_is_over_it` | caught (panicked at counters.rs:538) |
| M2 | `src/hook/keyboard_hook_callback.rs:464-469` | the two over-budget counters swapped: a callback that ran an action counts in `callback_over_budget` and one that did not in `..._with_action` | `hook::keyboard_hook_callback::tests::an_over_budget_callback_is_counted_by_whether_it_ran_an_action` (tester's) | caught (panicked at keyboard_hook_callback.rs:1838) |
| M3 | `src/bench.rs:322` (BUDGET_CONFIG) | one sequence binding fewer (49 instead of 50) | `bench::tests::the_budget_config_has_fifty_bindings_of_the_documented_kinds` | caught (`left: 49, right: 50`, bench.rs:2057) |
| M4 | `src/bench.rs:896` (`r19w_row`) | the NOT MEASURED rule inverted (`let title_read = !...`) | `bench::tests::r19w_is_not_measured_when_the_foreground_window_has_no_title` (tester's) | caught (panicked at bench.rs:2154) |
| M5 | `src/bench.rs:400` (BUDGET_TITLE_CONFIG) | a fifth title clause, so five bindings differ | `bench::tests::the_title_budget_config_differs_only_in_four_title_conditions` | caught (`left: 5, right: 4`, bench.rs:2118) |
| M6 | `src/logging/counters.rs:128` (`warns`) | `CallbackOverBudget` made a warning counter | `logging::counters::tests::the_over_budget_counters_are_named_and_do_not_warn` | caught (`assertion failed: !Counter::CallbackOverBudget.warns()`, counters.rs:553) |
| M7 | `src/hook/keyboard_hook_callback.rs:464` | the counter bumped on every callback, not only over the budget | `hook::keyboard_hook_callback::tests::an_over_budget_callback_is_counted_by_whether_it_ran_an_action` (tester's) | caught (`a callback that ran an action is not counted in callback_over_budget: left: 3, right: 2`) |

Three of these mutations (M2, M4, M7) are **not caught by the lane's own tests**. That is the gap the
tester closed:

- M2 (the split of the two counters): with the lane's own test files only (the two test files restored
  to `d8daabb`) and the mutation applied, the whole lib suite is green -
  `running 1019 tests` / `test result: ok. 1010 passed; 0 failed; 9 ignored`. The lane's split of
  `callback_over_budget` and `callback_over_budget_with_action` was unpinned by any test.
- M4 (the NOT MEASURED rule of R19w): same, green with the lane's own tests
  (`1010 passed; 0 failed; 9 ignored`), so the rule ruling I3 asks for was unpinned.
- M7 (the "one atomic RMW only for a callback of 100 us or more" cost claim): unpinned as well.

The three gaps are closed by the tester's two `Tests:` commits (see below); each of the three mutations
is red under them and green without them.

## Acceptance

The lane spec (`spec.md` "Acceptance"), the pack's pins and roadmap 3.5's acceptance line
(`book/src/roadmap.md:770`, "The callback stays under 100 us with 50 bindings"):

| Criterion | Evidence | Status |
|---|---|---|
| Roadmap 3.5 (c): "The callback stays under 100 us with 50 bindings" | bench rows R19/R19b/R19c/R19w, median p99 0.4 / 0.8 / 0.6 / 0.7 us against the bound of 100 us, in the tester's session (3 runs each) | verified (bench, counted apart) |
| Roadmap 3.5 (a): "100 presses in one window cause one name query" | done in `3befec7` (item 2.3), `hook::keyboard_hook_callback::tests::a_hundred_conditional_presses_in_one_window_query_its_process_once` (pre-existing, green) | verified (out of this lane) |
| Roadmap 3.5 (b): `TitleEquals("КАЛЬКУЛЯТОР")` matches | done in `4177540` (Workstream A, pre-existing tests green) | verified (out of this lane) |
| Bench: "R19, R19b, R19c and R19w have p99 <= 100 us on HEAD (median of 3 runs' p99, tester session)" | see the bench table; the floor row R1's p99 in the same session is 0.1 us, so the machine was quiet | verified |
| "The cut states R19's first-run figure as its probe" | the developer's probe `bench-dev-probe.md` (median p99 0.4/0.6/0.6/1.2 us) and the tester's three runs | verified |
| "R19e, R17f and R17p are reported as evidence" | R19e p50 0.125 us (mean of 1000 events per sample), R17f p50 0.002 us, R17p p50 1.0 us - reported below, no gate | verified (evidence) |
| "No existing row R1-R18 regresses under the D10/D14/L3/D13 rules, parent and HEAD, 3 runs each" | the comparison table below | verified |
| Unit: "`over_budget` at 99, 100 and 101 us" | `logging::counters::tests::a_callback_of_the_budget_is_over_it` ok (99 us false, 100 us true, 101 us true, ZERO false) | verified |
| Unit: "`counters::summary` names the new counter(s) and does not warn on them" | `logging::counters::tests::the_over_budget_counters_are_named_and_do_not_warn` ok; `the_summary_names_every_counter_once_one_is_non_zero` and the blanket `warns` assertion in `hook_late_alone_is_reported_at_info_and_with_another_count_at_warn` ok | verified |
| Unit (scan): `logging::tests::the_functions_on_the_hook_path_log_nothing` and the callback file's no-`log::` scan stay green | both in the default run, green (`1012 passed; 0 failed`); the new call is a `counters::bump`, not a `log::` | verified |
| Review: "the bench still installs no hook and injects nothing (`src/bench.rs:14-18` stays true)" | the diff adds no hook installation, no `SendInput` and no registry write; the `SendInput(` call sites stay at the 6 pre-existing ones (`system/system_function.rs:138`, `core/windows_actions.rs:346`, `data/sequence.rs:158,188,294`, `hook/keyboard_hook_callback.rs:385`); the R17p row posts to the bench's own message-only window | verified |
| Manual (owner, later batch): "after a week of daily use, read the counters lines of `daemon.log` for the new counter(s) next to `longest_callback_us`" | no `#[ignore = "manual:"]` test was added by the lane; the check is a reading of the owner's own log | **manual, not verified** (two readings, the owner's batch) |
| Gate green (fmt, clippy -D warnings, test) | the gate table above | verified |
| Pin: the R19 family bound, the statistic and the sample count are unchanged | the bound is 100 us, the statistic the median of 3 p99s, the sample count 3 | verified |
| Pin: R19 and R19w stay identically constructed (cut D6, so that p3-3.2's gate compares like with like) | both rows go through `r19_unbound_key` (`src/bench.rs:841-850`) with the same `[WM_KEYDOWN, WM_KEYUP].iter().cycle().take(events)`; only the bindings differ | verified by reading; **no automated test pins it** - a note for p3-3.2, not a lane defect |
| Pin: the hook-path cost is one `Duration` comparison and one atomic RMW only for a callback of 100 us or more | `src/hook/keyboard_hook_callback.rs:461-470`; pinned by the tester's M7 mutation, which the new test catches | verified (by the tester's test) |
| Pin: the two over-budget counters are INFO (evidence, not a verdict) | `warns` false for both (`src/logging/counters.rs:129-130`), the blanket assertion and M6 | verified |
| Pin: the scan tests stay green; no new `unsafe`, no new dependency, no new `SendInput` | the gate is green; `Cargo.toml`/`Cargo.lock` are absent from `git diff --name-only master...HEAD`; the added `unsafe` lines are in the test-only `src/bench.rs` | verified |
| Pin: the NOT MEASURED rule for a titleless foreground (ruling I3) | `r19w_row` reports NOT MEASURED when the title cannot be read; the tester's new test pins it (M4) | verified (by the tester's test) |
| Pin: no test installs a hook, injects input, writes the registry, touches the production pipe name or a real `config.ron` | see Hygiene below | verified |

## Bench (counted apart, never a pass)

Command, exactly as CLAUDE.md documents it, in a scratch worktree with its own `CARGO_TARGET_DIR`:

```powershell
$env:KS_BENCH_OUT='<lane>/bench-tester-parent.md'; $env:KS_BENCH_LABEL='p3-3.5 tester parent 7b107c0 run <n>'
cargo test --release --locked --manifest-path <lane>/wt/bench-parent/Cargo.toml --lib bench::latency_bench -- --ignored --exact --test-threads=1
```

One session for the parent (three runs, 12.07 s / 12.15 s / 11.16 s) and one for HEAD (three runs,
11.42 s / 11.59 s / 11.41 s), the machine otherwise idle. Every run:
`test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1012 filtered out`.
Raw tables: `bench-tester-parent.md`, `bench-tester-head.md` in the lane dir. The bench ran on
`d8daabb`; the branch HEAD `9f6858a` differs from it only inside two `#[cfg(test)] mod tests` blocks.

### The gated rows (HEAD, three runs)

| Row | p50 run 1 / 2 / 3 (us) | p99 run 1 / 2 / 3 (us) | median p99 | bound | verdict |
|---|---|---|---|---|---|
| R19 | 0.3 / 0.3 / 0.3 | 0.4 / 0.4 / 0.4 | **0.4** | <= 100 us | ok |
| R19b | 0.4 / 0.4 / 0.5 | 0.5 / 0.8 / 1.2 | **0.8** | <= 100 us | ok |
| R19c | 0.4 / 0.4 / 0.4 | 0.4 / 0.6 / 0.7 | **0.6** | <= 100 us | ok |
| R19w | 0.2 / 0.2 / 0.3 | 0.7 / 0.7 / 0.7 | **0.7** | <= 100 us | ok |

Machine reference from the same session (rulings M2): the floor row **R1** has p99 0.1 / 0.1 / 0.1 us
(p50 0.0, mean 0.047/0.047/0.048) - the same as the parent's R1 (p99 0.1 x3), so the machine was quiet
and the R19 family is two orders of magnitude inside the bound. **No breach**, so no attribution is
needed.

R19w's row text in all three HEAD runs is "keyboard_hook_callback, unbound A down and up, 50 bindings
and four title conditions" - **not** the NOT MEASURED variant: the foreground window had a title, so the
row measured the title path and counts towards the gate. The developer's open point stands: R19w's mean
(0.409 us here) is above R19's (0.250 us), and the p50 of both rows lands on the key-up half, because
the title is read on a key-down only.

### The evidence rows (HEAD, three runs)

| Row | p50 run 1 / 2 / 3 (us) | p99 run 1 / 2 / 3 (us) |
|---|---|---|
| R19e (engine alone, 50 bindings, mean of 1000 events) | 0.125 / 0.123 / 0.124 | 0.241 / 0.169 / 0.221 |
| R17f (`GetForegroundWindow`) | 0.002 / 0.002 / 0.002 | 0.002 / 0.004 / 0.002 |
| R17p (`PostMessageW` to the bench's own window) | 1.0 / 1.0 / 1.0 | 1.3 / 2.0 / 1.0 |

### The existing rows, parent 7b107c0 vs HEAD d8daabb (3 runs each)

Median of the three p50s, largest p99 of the three; the rule of each row's own cut.

| Row | parent p50 / p99 max | HEAD p50 / p99 max | rule | verdict |
|---|---|---|---|---|
| R1 | 0.0 / 0.1 | 0.0 / 0.1 | D10: p50 <= 1.25x + 0.1 us | ok |
| R2 | 0.1 / 0.2 | 0.1 / 0.1 | D10 | ok |
| R3 | 0.1 / 0.1 | 0.1 / 0.1 | D10 | ok |
| R4 | 0.2 / 1.2 | 0.2 / 0.6 | D10: p50 <= 1.25x + 0.5 us (0.75); p99 <= 1.5x + 2 us (3.8) | ok |
| R5 | 0.2 / 0.3 | 0.2 / 0.3 | D10: p50 <= master's | ok (equal) |
| R6/5 | 163.8 / 478.2 | 147.9 / 696.9 | D10: p50 <= 1 ms and <= master + 0.5 ms | ok |
| R6/20 | 287.7 / 960.5 | 255.0 / 621.5 | D10 | ok |
| R6/50 | 353.4 / 642.5 | 325.6 / 721.9 | D10 | ok |
| R6/200 | 319.3 / 660.5 | 302.6 / 3347.5 | D10 | ok (p50; the p99 max is one late sample of a 10-sample row) |
| R7 | 8.4 / 43.1 | 9.4 / 25.4 | D10: p50 <= master + 20 us (28.4); p99 <= 1.5x + 50 us (114.7) | ok |
| R8 | not run | not run | opt-in (`KS_BENCH_LOAD=1`); the lane touches neither the main loop, the priority nor the executor | n/a |
| R9 | 0.1 / 0.3 | 0.1 / 0.2 | D14: no regression against the parent; HEAD R9 <= HEAD R12 + 2 us (2.1) | ok |
| R10 | 0.3 / 0.6 | 0.3 / 0.4 | D14: HEAD p50 <= parent + 0.5 us | ok |
| R11 (the witness) | 0.6 / 5.4 | 0.6 / 7.4 | D14/D11: HEAD p50 <= parent + 0.5 us; the 2.3 reference is R11 p50 5.4 us; the witness term (R11 - R12) is 0.5 on both trees | ok (p50 equal; see note 2) |
| R12 | 0.1 / 0.3 | 0.1 / 0.2 | D14: p50 <= 1.05x + 0.1 ns; p99 <= 1.5x + 2 us | ok |
| R12m | 0.6 / 9.6 | 0.6 / 0.6 | D13: p50 <= parent + 1 x R17a + R17t + 0.1 us | ok |
| R12m2 | 1.0 / 1.8 | 1.0 / 1.1 | D13: p50 <= parent + 2 x R17a + R17t + 0.1 us | ok |
| R13 | 11.3 / 51.2 | 10.1 / 23.8 | D14: HEAD R13 p50 <= HEAD R7 p50 + 20 us (29.4) | ok |
| R14 | 0.2 / 3.1 | 0.2 / 1.6 | the watchdog rule: p50 <= R14c p50 + 300 ns (0.5) | ok |
| R14c | 0.2 / 4.9 | 0.2 / 2.9 | the control of R14 | ok |
| R15 | 2.4 / 4.2 | 2.5 / 2.9 | evidence, no bound | ok (evidence) |
| R16 | 1.5 / 7.8 | 1.5 / 3.7 | L3: HEAD R16 p50 <= HEAD R12 p50 + 20 us (20.1); the D13 P/N/H rule does not apply (this lane adds work, it does not remove any) | ok |
| R17t | 0.001 / 0.001 | 0.001 / 0.001 | evidence | ok (evidence) |
| R17a | 0.412 / 0.914 | 0.411 / 0.923 | evidence | ok (evidence) |
| R18 | 3.5 / 5.5 | 3.4 / 4.7 | D13: p50 <= 8 x R17a p50 + 0.5 us (3.79) | ok |
| R17c, R17g | 0.008 / 0.015, 0.292 / 0.788 | 0.008 / 0.011, 0.292 / 0.753 | evidence rows of item 2.3 | ok (evidence) |
| R27, R27l, R28 | 2.9 / 12.9, 2.8 / 11.5, 2.1 / 11.6 | 2.8 / 20.1, 2.7 / 7.4, 2.1 / 7.6 | no gate (later lanes' rows); "compared with the same spirit" | ok (p50 equal or lower; see note 3) |

**No existing row R1-R18 regressed** under D10, D14, the watchdog rule, L3 and D13.

## Failures

None. No red test, no uncaught mutation, no breach of a bench bound.

## Tests added by the tester (`Tests:` commits)

- `b5f391b` "Tests: the over-budget counters are split by whether an action ran" - test code only:
  - `src/hook/keyboard_hook_callback.rs`: `an_over_budget_callback_is_counted_by_whether_it_ran_an_action`
    (plus the helpers `slow_bindings`, `SLOW_BINDINGS` and `NoBindingsAtEnd`). The callback walks
    100,000 bindings, so it runs 2.6-3.0 ms - 26x over the 100 us budget - and the test can tell the two
    counters apart. It closes the gap M2.
  - `src/bench.rs`: `r19w_is_not_measured_when_the_foreground_window_has_no_title`. The main thread's
    foreground cache holds no window in a test, so the title cannot be read and the row must say NOT
    MEASURED. It closes the gap M4.
- `9f6858a` "Tests: a callback inside the budget is counted nowhere" - test code only: the same test
  gains a third scenario, a callback over an empty binding list that stays inside the budget and must
  move neither counter. It closes the gap M7.

Both commits touch only `#[cfg(test)] mod tests` blocks and end with the
`Co-Authored-By: Claude MiniMax-M3.1-Flash 5.5 <noreply@anthropic.com>` trailer. The lane branch is
clean at `9f6858a`; `git diff --exit-code` is empty.

## Hygiene

- No hook is installed and nothing is injected by any test: the bench's rows call the extern callback
  with no hook installed (`src/bench.rs:14-18` unchanged), and the `SendInput(` call sites stay at the
  six pre-existing ones. The tester's new tests call the extern callback the same way the bench does.
- No test writes the registry: `RegSetValue`/`RegCreateKey` appear nowhere under `src`; the one
  registry-writing test (`system::registry.rs:479`) is `#[ignore = "manual: ..."]` and was not run.
- The production pipe name is untouched by the tests: `tests/ipc_roundtrip.rs:29` uses
  `unique_pipe_name`, never `key-switch-rs.sock`.
- No test writes a real `config.ron`: the lane's configs are RON strings loaded with `from_ron_str`.
- Never run: the daemon, `swch`, `cargo run`, `cargo test -- --ignored`, `--include-ignored`.
- Scratch worktrees and their target directories are gone: `git worktree list` shows only
  `C:/projects/switch-rs 9f6858a [perf/budget-bench]`, and `<lane>/wt` and `<lane>/target-wt` were
  removed after the runs.

## Notes

1. The developer's open points stand and are confirmed by the tester's runs: the p50 of the R19 family
   lands on the key-up half (the title is read on a key-down only), so p3-3.2's gate "H R19w p50 <=
   H R19 p50 + 0.1 us" compares two key-up tails; the counters line now appears on roughly a third of
   the minutes; the field counts are not a measurement of the fifty-binding budget (the daemon runs the
   owner's own config); `mdbook` is not installed on this machine, so the book was not built and its
   links were not checked (the lane's doc changes are text in existing pages, no new page and no
   changed anchor).
2. R11's largest p99 is 7.4 us on HEAD against 5.4 us on the parent. The p50 is 0.6 us on both trees
   (D14's bound is on the p50, and the 2.3 lane's 5.4 us reference is an R11 *p50*), and the p99 rule
   (1.5 x parent + 2 us = 10.1 us) holds. The 7.4 us is one sample of 2000 in one of the three runs (the
   other two: 0.6 and 0.6; the parent had the same kind of outlier at 5.4). The lane adds one
   `Duration` comparison (nanoseconds) to that path. Reported as noise, not as a defect.
3. R27's largest p99 is 20.1 us on HEAD against 12.9 us on the parent, while its p50 is 2.8 against
   2.9 us; R27 has no gate (it is a later lane's row) and fires a slow action, so its tail is the
   executor's queue. Noise.
4. The pre-existing real-clock test `core::executor::tests::a_delay_ends_within_a_few_ms_of_its_deadline`
   failed once during this round, while two release builds were running in parallel; it passed on the
   idle machine (five runs) and is not the lane's code. A pre-existing timing test under load.
5. The tester's new test walks 100,000 bindings, which costs about 40 ms and 40 MB per run and makes the
   callback 26x over the budget. It is a test-only trick to create the condition the counter exists
   for; the test asserts the callback really was over the budget, so it fails loudly instead of passing
   vacuously if a future engine change makes the walk cheap.
6. The lane's own test suite did not pin three of the lane's claims (the counter split, the NOT
   MEASURED rule and the "only over-budget callbacks are counted" cost). The tester's `Tests:`
   commits pin all three. The reviewer should look at the new test in
   `src/hook/keyboard_hook_callback.rs`: it drives the process-wide hook under `GLOBAL_HOOK`, which
   every other test that calls the callback also holds, so the two counts it reads are its own.
