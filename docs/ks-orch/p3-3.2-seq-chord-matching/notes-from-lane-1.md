# Notes for the p3-3.2-seq-chord-matching cut, from lane 1 (p3-3.5-budget-bench)

Written by the orchestrator on 2026-12-06 from review_r1.md and impl.md of lane 1. Lane 1 merged the
rows R19, R19b, R19c, R19w, R19e and the two over-budget counters; its acceptance was p99 <= 100 us for the
R19 family (measured 0.4 / 0.8 / 0.6 / 0.7 us median p99 on an idle machine, floor row R1 0.1 us).

## The gate this lane is meant to carry is vacuous as built

The Phase 3 plan hands p3-3.2 the gate "H R19w p50 <= H R19 p50 + 0.1 us" (plan_draft.md section 4: 3.2's
title-`when:` row is bench's R19w). Lane 1 built R19 and R19w identically (unbound A key-down and key-up,
the same config apart from the four title clauses), which is what makes the two comparable - but the p50 of
both rows lands on the **key-up half** of the samples, so the comparison measures key-up tails and not the
title read that a chord's or a sequence's `when:` forces on an unrelated key-down. The developer's own open
point and the reviewer's open question say the same.

The cut of p3-3.2 must therefore decide what it gates on, and say so:
- a key-down-only row needs a new row id from the plan's central allocation (section 4), which has none left
  for this lane; or
- a different statistic on the existing rows (the mean of the key-down samples, or p99); or
- a change of the row construction, which lane 1 owns and which would need a ruling.

Do not accept the gate on the p50 of R19w versus R19 as it stands.

## The row can be excluded by the machine, not only by a defect

R19w reports **NOT MEASURED** when the foreground window has no title or belongs to the bench's own process
(the ruling I3 of lane 1, following the R17c/R17g pattern), and a NOT MEASURED row is excluded from the p99
gate and from this lane's comparison. The tester must therefore run the bench with a foreground window that
has a title, and must report the row's status, or the gate is skipped silently.

## What lane 1 left for the book sync

- `book/src/architecture.md:370` still says "twelve counts" (there are fifteen now).
- `src/logging/writer.rs:228-230` still describes the old INFO rule of the counters line (review M1, Minor).
