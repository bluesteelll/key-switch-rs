# Implementation: p3-3.5-budget-bench round 1

Branch `perf/budget-bench`, cut from master `7b107c0`. HEAD `d8daabb`.
Lane: 1 of 8 of Phase 3, size S. Cut: `cut.md`; rulings: `rulings.md`;
critique: `critique.md`. Nothing was merged and nothing was pushed.

## Items

- **roadmap 3.5, the fifty-binding bench rows** - `src/bench.rs:322-520`
  (`BUDGET_CONFIG`, `BUDGET_TITLE_CONFIG`, the four auto-blockers, the
  builders), `src/bench.rs:841-930` (R19, R19b, R19c, R19w, R19e),
  `src/bench.rs:935-1010` (R17f, R17p), `src/bench.rs:1868-1935` (the
  driver entries), `src/bench.rs:22-60` (the header's row list) - red-first
  `bench::tests::the_budget_config_has_fifty_bindings_of_the_documented_kinds`
  and `bench::tests::the_title_budget_config_differs_only_in_four_title_conditions`:
  red `error[E0425]: cannot find function \`budget_bindings\` in this scope`
  (`src/bench.rs:1584:24`, `:1628:20`) and
  `error[E0425]: cannot find function \`budget_title_bindings\` in this scope`
  (`:1629:21`) -> green (2 passed).
- **roadmap 3.5, the over-budget counter** - `src/logging/counters.rs:23`
  (`SLOTS` 13 -> 15), `:79-86` (the two variants), `:100-106` (`ALL`),
  `:118-127` (`warns`), `:146-152` (`Display`), `:200-203` (`slot`),
  `:163-172` (`CALLBACK_BUDGET`, `over_budget`) - red-first
  `logging::counters::tests::a_callback_of_the_budget_is_over_it` and
  `logging::counters::tests::the_over_budget_counters_are_named_and_do_not_warn`:
  red `error[E0425]: cannot find function \`over_budget\` in this scope`
  (`src/logging/counters.rs:489:18`) and `error[E0599]: no variant, associated
  function, or constant named \`CallbackOverBudget\` found for enum\`
  (`:498:22`) -> green (12 passed).
- **roadmap 3.5, the hook path** - `src/hook/keyboard_hook_callback.rs:312-341`
  (`carry_out` returns whether an action ran here), `:343-360`
  (`dispatch` returns whether a fast action ran here), `:455-470` (the
  callback counts the over-budget callbacks), `src/hook/main_thread.rs:866`
  (the main loop's carry-out ignores the result) - green, no new test: the
  threshold, the names and the quietness are pinned by the counters' own
  tests, as the cut's commit 7 says; no test can provoke a 100 us callback
  deterministically.

## Remarks

- **I1 (the composition test's kind counts could not pass)** - RESOLVED at
  `src/bench.rs:1988-2008` and `:2055-2097`: the shape is stated once, in
  `BUDGET_SHAPE` (42 combos, 4 chords, 4 sequences, of which 4 are
  auto-blockers, 8 carry a `when:` and 8 are deferred), and the test asserts
  the total from the parts (`BUDGET_SHAPE.total()`), so the numbers cannot
  add up to less than the fifty the acceptance line names. Pinned by
  `bench::tests::the_budget_config_has_fifty_bindings_of_the_documented_kinds`.
- **I2 (the title count was false for both configs)** - RESOLVED at
  `src/bench.rs:2099-2146`: the test compares the two binding lists and
  asserts the *difference* (exactly four bindings differ, each of them a
  chord or a sequence whose base condition is `Always` and whose new
  condition mentions a title), not an absolute count of title conditions.
  Pinned by `bench::tests::the_title_budget_config_differs_only_in_four_title_conditions`.
- **I3 (R19w could pass without measuring)** - RESOLVED at
  `src/bench.rs:888-912` and `src/hook/main_thread.rs:777-786`: the probe
  reads the title through the main thread's foreground cache, the same
  source the engine reads (`HookEnv::foreground_title` ->
  `ForegroundCache::read_title`), and a row whose foreground window has no
  title is reported as **NOT MEASURED**, so it cannot pass without having
  measured the title path. On the owner's machine the title was read in
  every probe run, so the row was measured.
- **I4 (the counter was turned into a gate)** - RESOLVED at
  `src/logging/counters.rs:79-86` (the variant says "ran no action on the
  hook thread", not "the decision path alone", and says a preempted
  callback lands there too), at `book/src/config/errors.md:272` (the page
  says a count is evidence and not a verdict, that the daemon runs the
  owner's own config and so the counts are not a measurement of the
  fifty-binding budget, and that the line appears on roughly a third of the
  minutes on the owner's machine), and at `README.md:888-904`,
  `book/src/build-and-run.md:147`, `book/src/glossary.md:135`.
- **M1 (the writer's three hard-coded lines were in no commit)** - RESOLVED
  at `src/logging/writer.rs:360`, `:384`, `:399` (the expected lines carry
  the two new fields) and `:496` (the counts array grows to 15); the commit
  that adds the counters is the commit that changes the line's format.
- **M2 (the decision rule for a failing probe)** - RESOLVED: the probe is
  `bench-dev-probe.md`. On HEAD the median p99 of the three runs is
  0.4 us (R19), 0.6 us (R19b), 0.6 us (R19c) and 1.2 us (R19w) against
  the bound of 100 us, on an idle machine. **No breach**, so the bound, the
  statistic and the sample count are unchanged.

## Deviations from the cut

Each of the first six is authorised by `rulings.md`; the rest are noted
with the reason.

1. **The composition test's kind counts (I1).** The cut's numbers
   (44 combos + 4 chords + 4 sequences = 52) cannot hold. The shape is
   stated once and the total is asserted from the parts. Authorised by the
   ruling's I1.
2. **The second test pins the difference, not an absolute count (I2).** The
   cut's "exactly four bindings whose condition mentions a title" is false
   for the base config (six). Authorised by the ruling's I2.
3. **R19w reports NOT MEASURED, and the probe reads the cache (I3).** The
   cut's weaker "a note in the row's text" is replaced by the bench's
   existing NOT MEASURED pattern, and the probe reads the title through the
   main thread's foreground cache. Authorised by the ruling's I3.
   * Consequence: `MainState::foreground` is `pub(super)` (visible only
     inside `crate::hook`), so the bench cannot reach the cache itself.
     `MainThread` grows one `#[cfg(test)]` accessor for it
     (`src/hook/main_thread.rs:777-786`), beside `refresh_foreground`. It
     is test-only, so the shipped daemon is unchanged.
4. **The counter is described as evidence, never a verdict (I4).** The
   variant's doc, the config reference, the README and the other two
   pages say so, and the config reference says the field count is not a
   measurement of the fifty-binding budget and that the line now appears on
   roughly a third of the minutes. Authorised by the ruling's I4.
5. **The writer's three tests are in the counters commit (M1).** Authorised
   by the ruling's M1.
6. **The probe follows the ruling's decision rule (M2).** Three runs, all
   p99 values and p50 values recorded, the load recorded, no bound
   changed. Authorised by the ruling's M2.
7. **R19e has no commit in the cut's plan.** The cut's D1 allocates the row
   and its touch set counts seven rows, but section 6 names no commit for
   it. It went into the evidence-rows commit (4) with R17f and R17p, since
   it is an evidence row (the engine alone, batch-timed) and not a key-path
   row.
8. **The R19w driver entry is a function call.** The cut wants the R19
   family "in the same `rows.extend([...])` block". It is there, in that
   order, but the R19w entry is `r19w_row(&main, 2_000)` (`src/bench.rs:895`)
   rather than a literal `Row`, because its text depends on the probe,
   which has to be taken right before that row: R16 runs for about four
   minutes before it, and the foreground window can change in between.
9. **`a_dropped_paste_is_reported_last_and_warns` was renamed.** With the
   two new counters after it, the dropped paste is no longer the last
   column, so the name would lie. The test is now
   `a_dropped_paste_is_reported_and_warns` (`src/logging/counters.rs:420`)
   and states both properties: the paste keeps its place, and the two new
   counters come after it. No assertion was weakened.
10. **The header's lines for R17f and R17p landed in commit 3**, with the
    other header lines, one commit before the rows themselves. The cut
    wanted them with the rows; the effect is only that commit 3's header
    names two rows that arrive in commit 4.
11. **The commit trailer names the model that ran.** CLAUDE.md's convention
    says `Opus` for the developer role; the brief says to name the model
    actually run on. The commits carry
    `Co-Authored-By: Claude MiniMax-M3.1-Flash 5.5 <noreply@anthropic.com>`.
12. **Commit 1 was written twice.** The first version was not
    `cargo fmt --check` clean (the formatter reflowed it). Since the
    branch was never pushed, the commit was redone with `git reset --soft`
    before any other commit was made; the history below is the final one.

## Unsafe / atomics added

- No new `unsafe` block, no new Win32 call and no new `SendInput` path.
- `src/logging/counters.rs:170` - `over_budget(ran)`: a pure comparison
  (`ran >= CALLBACK_BUDGET`), no state.
- `src/logging/counters.rs:23` - `SLOTS` 13 -> 15: two more
  `AtomicU64` slots in the existing `Counters`, bumped by the existing
  `Counters::bump`, whose ordering is unchanged: `fetch_add(1,
  Ordering::AcqRel)`, the house default for an RMW (`src/logging/counters.rs:213`).
  The new counters publish no other data, so the pairing argument is the
  same as for the thirteen existing ones: they are read by the log writer
  with `swap(0, Ordering::AcqRel)` in `Counters::take`, which is the
  pairing store.
- `src/hook/keyboard_hook_callback.rs:464` - the callback does one
  `Duration` comparison per callback (the run time is already computed) and
  one `counters::bump` only for a callback of 100 us or more. No
  allocation, no lock, no Win32 call, no timer, no wake-up, no `log::`.
- The bench rows use the existing Win32 calls of `src/bench.rs`
  (`GetForegroundWindow`, `PostMessageW`, `RegisterClassW`,
  `CreateWindowExW`, `PeekMessageW`, `DispatchMessageW`, `DestroyWindow`,
  `UnregisterClassW`); the new ones carry the usual SAFETY comments. No
  hook is installed, nothing is injected and no registry is written, so
  `src/bench.rs:14-18` stays true.

## Gates

Per commit, on the lane branch:

- `cargo fmt --check`: pass on every commit (the first version of commit
  1 was not, which is why it was rewritten; see deviation 12).
- `cargo check --all-targets --locked`: pass.
- `cargo clippy --all-targets --locked -- -D warnings`: pass, no warning.
- `cargo test --locked --lib bench::`: 2 passed, 1 ignored (the bench
  itself).
- `cargo test --locked --lib logging::`: 57 passed, 0 failed.
- `cargo test --locked --lib hook::`: 207 passed, 0 failed, 2 ignored.
- `cargo test --locked --lib core::`: 120 passed, 0 failed, 2 ignored.
- The full `cargo test --locked` run is the tester's.
- The latency bench (an ignored test, counted apart and never a pass):
  three runs on HEAD `617a818` and three on `a538404`, in
  `bench-dev-probe.md`. The bench file itself was `cargo fmt --check`
  clean and `clippy -D warnings` clean.

## Manual checks (the owner, later batch)

- No `#[ignore = "manual: ..."]` test was added by this lane; the two
  checks of the cut's section 9 are readings of the daemon's own
  `daemon.log`, not tests.
- Check 1: after about a week of daily use, read the
  `counters since the last report:` lines of
  `%LOCALAPPDATA%\key-switch-rs\daemon.log`, count the lines with
  `callback_over_budget>0` and `callback_over_budget_with_action>0`, and
  read `longest_callback_us` on the same lines. A count in the first
  means a callback of 100 us or more ran no action on the hook thread; a
  count in the second means one did, and the action's own cost is inside
  the measured time. The numbers are evidence for acceptance (c), not a
  verdict on it: the daemon runs the owner's own config, not a
  fifty-binding one, and a callback the OS preempted counts in the first
  bucket too.
- Check 2: on a machine where nothing is typed, the same reading. The
  owner's own log shows a callback of 100 us or more in 22 of 74 reported
  minutes with two bindings, so a non-zero count is expected and is not by
  itself a defect.

## Docs

- `CHANGELOG.md` - under `## [Unreleased]`: **Added** the fifty-binding
  bench rows (R19, R19b, R19c, R19w, R19e) and the evidence rows R17f and
  R17p, and the two counters, citing roadmap 3.5; **Changed** the counters
  line carries two more fields and is written at `[INFO]` when one of them
  is the only count that is not 0.
- `book/src/config/errors.md:272` - the counters line gains the two
  fields; the description names the two counters, the INFO rule, that a
  count is evidence and not a verdict, that the field count is not a
  measurement of the fifty-binding budget, and that the line now appears on
  roughly a third of the minutes on the owner's machine.
- `book/src/build-and-run.md:147` - the same line; "one of the twelve
  counts" becomes "one of the fifteen counts" (the twelve was already
  stale, there were thirteen).
- `book/src/glossary.md:135` - "Thirteen atomic counts" becomes "Fifteen
  atomic counts"; the two new counters are described; the INFO rule names
  the quiet counters.
- `README.md:888-904` - the two new counters and the INFO rule.
- `src/config/default_config.ron`: unchanged (no config change in this
  lane).
- The book was not built: `mdbook` is not installed on this machine
  (`mdbook --version` is not a command). The changes are text in existing
  pages, with no new page and no changed anchor.

## Commits

- `160487f` test: the fifty-binding budget config has the documented shape (red)
- `1a09e81` bench: the fifty-binding budget config, in one place
- `a576176` bench: rows R19, R19b, R19c and R19w, the fifty-binding key path
- `a538404` bench: rows R17f and R17p, the cost of a foreground read and a post
- `9665892` test: a callback of 100 us or more is over the budget (red)
- `d537ede` logging: the over-budget counters count the callbacks past the budget
- `f6ac25c` hook: count the callbacks that ran past the 100 us budget
- `617a818` docs: the fifty-binding bench rows and the over-budget counters
- `d8daabb` logging: the counters module names the over-budget counters

## Open points

1. **The p50 of the R19 family rows lands on the key-up half.** R19 and
   R19w time the key-down and the key-up alternately, and the key-up is the
   cheaper half (the title is read on a key-down only), so the p50 of both
   rows is the slowest key-up sample. The p50s of R19 and R19w are
   therefore equal within the noise, and the gate of
   p3-3.2-seq-chord-matching ("H R19w p50 <= H R19 p50 + 0.1 us") compares
   the two rows' key-up tails: it holds before the title read is removed
   and after it. The construction is the cut's (D6) and the ruling
   confirmed it, so the lane did not change it; the orchestrator and
   p3-3.2 should know it before they read that gate as evidence that the
   before-match title read is gone. The title read shows in the mean
   (0.43 against 0.28 us on HEAD) and in the max.
2. **The counters line now appears on roughly a third of the minutes.** A
   minute with one over-budget callback writes a line, where the line was
   written before only for a non-zero count or a callback of 5 ms or more.
   The owner's own log shows 22 of 74 minutes with a callback of 100 us or
   more, so the number of lines grows. The line stays at [INFO] unless
   another count warns. This is a user-visible change of the log's rhythm
   and is in the changelog and in the config reference.
3. **The field counts are not a measurement of the fifty-binding budget.**
   The daemon runs the owner's config, not a fifty-binding one; only the
   bench measures the budget, and the R19 family gates on p99 <= 100 us.
   The book page and the README say so.
4. **The bench was not run on the parent.** The three probe runs are on
   HEAD (`617a818`, `a538404`); the parent-versus-HEAD comparison over
   the whole table is the tester's, with the D10/D14/L3/D13 rules.
5. **`mdbook` is not installed on this machine**, so the book was not
   built and its links were not checked.
6. **The bench file's line endings.** `cargo fmt` rewrote `src/bench.rs`
   with LF; git stores LF anyway (`core.autocrlf=true`), and the diff of
   the commit is only the new lines.
