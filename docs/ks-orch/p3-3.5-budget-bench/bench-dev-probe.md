# Bench probe: p3-3.5-budget-bench

The developer's probe of the new bound of roadmap item 3.5, as the cut's
section 6 (commit 3) and the M2 ruling ask for.

**Command** (CLAUDE.md, the bench rules; the raw table of every run is in
`bench-dev-probe-table.md`, which the bench appended to):

```powershell
$env:KS_BENCH_OUT='<lane>/bench-dev-probe-table.md'
$env:KS_BENCH_LABEL='p3-3.5 probe on HEAD 617a818, run <n>'
cargo test --release --locked --lib bench::latency_bench -- --ignored --exact --test-threads=1
```

**State measured:** HEAD `617a818` ("docs: the fifty-binding bench rows
and the over-budget counters"), the branch `perf/budget-bench` cut from
master `7b107c0`. Everything the lane adds is in: the fifty-binding
config, the rows R19, R19b, R19c, R19w and R19e, the evidence rows R17f
and R17p, and the over-budget counter's one comparison per callback.

**Machine:** the owner's Windows machine. Load before each run, the
processor's total time over three one-second samples:

| Run | CPU % before the run | Free of other work? |
|---|---|---|
| 1 | 2.9, 1.0, 1.1 | yes, idle |
| 2 | 2.6, 0.3, 1.0 | yes, idle |
| 3 | 3.1, 0.7, 1.9 | yes, idle |

Each run took about 11.4 to 12.2 s. The machine was not under load.

## The gated rows: p99 and p50 of each run, in microseconds

| Row | run 1 p50 | run 1 p99 | run 2 p50 | run 2 p99 | run 3 p50 | run 3 p99 | median p99 |
|---|---|---|---|---|---|---|---|
| R19 | 0.300 | 0.700 | 0.300 | 0.400 | 0.300 | 0.400 | **0.400** |
| R19b | 0.400 | 0.800 | 0.400 | 0.600 | 0.400 | 0.500 | **0.600** |
| R19c | 0.400 | 0.600 | 0.400 | 0.400 | 0.400 | 0.800 | **0.600** |
| R19w | 0.200 | 1.200 | 0.600 | 0.800 | 0.300 | 1.400 | **1.200** |

The bound is p99 <= 100 us. The median of the three p99s is 0.4 us
(R19), 0.6 us (R19b), 0.6 us (R19c) and 1.2 us (R19w): every row is
about two orders of magnitude inside the bound, on an idle machine.
**No breach.** Nothing about the bound, the statistic or the sample
count was changed.

## The evidence rows, same runs

| Row | run 1 p50 | run 1 p99 | run 2 p50 | run 2 p99 | run 3 p50 | run 3 p99 |
|---|---|---|---|---|---|---|
| R19e | 0.124 | 0.244 | 0.125 | 0.233 | 0.124 | 0.198 |
| R17f | 0.002 | 0.002 | 0.002 | 0.004 | 0.002 | 0.003 |
| R17p | 1.000 | 1.000 | 1.000 | 1.000 | 1.000 | 1.000 |

R19e is the engine alone with fifty bindings: 0.125 us per event
(mean of 1000 events per sample). R17f is one `GetForegroundWindow`:
2 ns. R17p is one `PostMessageW` to the bench's own message-only
window: about 1 us.

## A second set of runs, before the counter

The same probe was run three times on `a538404`, the commit that added
the last two rows, before the over-budget counter's one comparison per
callback was in. The numbers move inside the noise, and the bound holds
there too:

| Row | p50 of the three runs | p99 of the three runs | median p99 |
|---|---|---|---|
| R19 | 0.400, 0.200, 0.200 | 0.600, 0.400, 0.400 | 0.400 |
| R19b | 0.500, 0.400, 0.400 | 0.900, 0.500, 0.500 | 0.500 |
| R19c | 0.400, 0.400, 0.400 | 0.400, 0.400, 0.400 | 0.400 |
| R19w | 0.200, 0.200, 0.600 | 0.800, 0.700, 0.700 | 0.700 |

The load before those three runs was 2.0/1.3/1.1, 0.9/1.3/2.3 and
1.4/0.8/1.9 percent: the machine was idle there too.

## What the rows show, and one observation for p3-3.2

The mean of R19w is above the mean of R19 in every run of both sets
(0.430/0.425/0.565 against 0.277/0.250/0.252 us on HEAD): the title read
that the four title conditions force on every key-down costs a few
tenths of a microsecond, and R19w's max is above R19's in two of the
three runs.

**Observation (open point, not a change).** R19 and R19w time the
key-down and the key-up alternately, and the key-up is the cheaper half
(the title is read on a key-down only), so the p50 of both rows lands on
the slowest key-up sample. The p50s of R19 and R19w are therefore equal
within the noise, and the gate of p3-3.2-seq-chord-matching ("H R19w p50
<= H R19 p50 + 0.1 us") compares the two rows' key-up tails: it holds
before the title read is removed and after it. The construction is the
cut's (D6: the two rows are built identically, so that the gate compares
like with like) and the ruling confirmed it; the lane does not change it.
The p99 gate of this lane is unaffected. The orchestrator and p3-3.2
should know it before they read that gate as evidence that the
before-match title read is gone.
