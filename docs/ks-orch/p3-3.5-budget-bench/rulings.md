# Rulings: p3-3.5-budget-bench (lane 1 of Phase 3)

Written by the orchestrator on 2026-12-06 before the developer starts, as docs/WORKFLOW.md requires.
Inputs: cut.md (CUT READY, four questions), critique.md (CHANGES_REQUESTED: Critical 0, Important 4, Minor 2).
Baseline: master 7b107c0, gate green (C:\projects\tmp\ks-orch\baseline-gate.txt), rustc 1.100.1.

## The cut's questions (section 12)

1. **Two counters or one - two.** `callback_over_budget` and `callback_over_budget_with_action`, split by whether the
   callback ran an action on its own thread. No bench can measure an action's cost, so the split is what makes the
   field evidence readable.
2. **R19w's construction - keep the rows identical to R19.** The scope's "key-down only" wording would need a p50 of
   R19's key-down alone, which no row reports, and the central allocation has no id left for a third row.
3. **The optional rows R8-ABAB and R16m - deferred, as recommended.** R8-ABAB needs `KS_BENCH_LOAD=1`, which loads
   every core on the machine the owner works on, to settle a confound no lane gates on; R16m adds about four minutes
   for new feature 6. Both become open evidence rows in the Phase 3 book sync.
4. **The two non-config book pages that print the counters line - the lane edits them.** `book/src/build-and-run.md:147`
   ("twelve counts") and `book/src/glossary.md:135` ("Thirteen atomic counts") become stale the moment the counters
   are added, and the drift would be this lane's own. The developer updates those two mentions in the commit that adds
   the counters; every other non-config page stays with the Phase 3 book sync.

## The critique's findings

I1, I2, I3, I4 and M1 are **accepted as requirements**. The developer implements the critic's "What is needed" for each
one. These are the only changes to the cut's commit plan that are authorised here; each goes into impl.md under
"Deviations from the cut".

- **I1 (composition test cannot pass).** The kind counts are 42 Combos, 4 Chords, 4 Sequences, 4 auto-blockers,
  8 conditional, 8 deferred, and they add up to 50. State them once, in one place, and make the test assert the total
  from the parts.
- **I2 (title count).** The second test pins the *difference* between `BUDGET_CONFIG` and `BUDGET_TITLE_CONFIG`:
  exactly four bindings differ, each is a chord or a sequence, each gained a title condition. Not an absolute count of
  title conditions.
- **I3 (R19w can pass without measuring).** A row that did not exercise the title path is reported as **NOT MEASURED**
  and excluded from the p99 gate and from p3-3.2's comparison, following the R17c/R17g pattern already in
  `src/bench.rs`. The probe reads the title through the same source the engine reads (the main thread's foreground
  cache), so "the title was read" and "the engine read a title" cannot diverge. The cut states what the tester reports
  when the title cannot be read.
- **I4 (the counter as a gate).** The counter is evidence, never a verdict (plan D3). The description of
  `callback_over_budget` is "no action ran on the hook thread" (a preempted callback lands there too), not "the
  decision path alone". The manual check asks for the number of over-budget callbacks per reporting minute next to the
  same machine's `longest_callback_us` history, and its expectation is phrased so that a stall reads as a stall. The
  book page says that the field count is not a measurement of the 50-binding budget, which only the bench measures, and
  that the counters line now appears on roughly a third of the minutes on the owner's machine.
- **M1 (writer tests).** The commit that adds the counters also updates the three hard-coded counters lines in
  `src/logging/writer.rs` (`:360`, `:384`, `:399`).

## M2: the decision rule for a failing probe

- The acceptance line stays as the spec states it: R19, R19b, R19c and R19w have **p99 <= 100 us** on HEAD, as the
  median of 3 runs' p99 in the tester's session. The bench stays counted apart from the gate.
- **Probe outcome.** The developer runs the probe three times and records all three p99 values, the p50 values and
  whether the machine was under load in `bench-dev-probe.md`. If the median p99 exceeds 100 us, the developer reports
  it as an open point in impl.md and does **not** change the bound, the statistic or the sample count to make it pass.
- **Attribution.** The tester reports, for every R19 row, the three p99 values, the p50 values and, from the same
  session, the p99 of an existing floor row (R1) as the machine's reference. A breach that the floor row's p99 explains
  is reported as machine noise, not a defect, and goes into the Phase 3 book sync as evidence; a breach the floor does
  not explain is a defect and the verdict is RED.

## Not decided here

- The lane does not merge and does not push. The merge step is a separate brief after an ACCEPT verdict.
- The uiAccess plan revision (running in parallel) does not touch this lane: the bench rows and the counter are
  independent of the deployment.
