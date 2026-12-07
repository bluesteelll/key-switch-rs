# Orchestrator answers to the architect's questions (p3-3.4-groundwork, 2026-12-06)

The cut is `CUT READY`. None of the five questions blocks the lane; all five are answered here and are binding
for the critic, the developer, the tester and the reviewer. The architect's recommendations are accepted in all five
cases; the reasoning is recorded so a later round does not re-open them.

| # | Question | Ruling | Why |
|---|---|---|---|
| Q1 | The KS-25 oracle needs a `#[cfg(test)]` record-identity accessor in `gestures.rs`, which lane B (`p3-3.2-seq-chord-matching`) later rewrites | **Accepted as recommended.** The accessor is six lines, `#[cfg(test)]` only, and adds nothing to the production path. Lane 3 runs after this lane is merged, so the one hunk of conflict is resolved in lane 3's favour. | An exact oracle is worth more than a window heuristic that produces false reds; the cut's neutrality test pins its soundness. |
| Q2 | `engine::properties` grows from 4.37 s to about 15 s under `--test-threads=1` | **Accepted as recommended.** 556 seeds is the floor for the 10,000-script acceptance line; the growth is test-only and off the key path. | The roadmap acceptance says "at least 10,000 generated scripts"; the added time buys the safety net the five engine-changing lanes after this one depend on. The developer states the measured parent and HEAD times in `impl.md`. |
| Q3 | Roadmap acceptance `book/src/roadmap.md:760` (`rg "Mutex\|thread::\|unsafe" src/engine`) cannot pass literally | **Accepted as recommended.** This lane does not edit the book. The purity scan replaces the acceptance line in the code; the phase book sync rewrites the roadmap row to name the scan. | `CLAUDE.md` gives the book to the doc-writer; the lane's own acceptance list already says the scan "replaces roadmap acceptance A1". |
| Q4 | The stale INFO-rule comment at `src/logging/writer.rs:228-230` (lane 1 Minor) | **Accepted as recommended: it stays a follow-up, FU-W1.** Not folded into this lane. | The lane's scope is already twelve commits; a comment-only fix in `logging/writer.rs` widens the touch set for no behaviour. It rides with the next lane that touches `src/logging/writer.rs`, or with the book sync. |
| Q5 | Who runs the bench | **The tester runs it, exactly as in lane 1:** 3 runs on the parent and 3 runs on HEAD, one session, the commands of `CLAUDE.md`; the developer only lists the commands in `impl.md`. No owner presence is required. | The bench is an ignored library test (`cargo test --release --locked --lib bench::latency_bench -- --ignored --exact --test-threads=1`): no hook, no injection, no daemon. Lane 1's tester ran it this way and the results analyst accepted the numbers. The tester records whether the machine was busy; if the owner is doing heavy work at that moment and a row looks noisy, the tester repeats the run and reports both. |

## What the critic must check first

1. The one item the cut itself marks unverified: the `windows` 0.62 import path of `WAIT_EVENT` / `WAIT_OBJECT_0` /
   `WAIT_FAILED` for the shared helper. Verify it against the existing call sites and the crate sources in the cargo
   registry, or require the developer to copy it from the call sites and say so.
2. The soundness of the KS-25 oracle (record identity plus "every gesture fire consumes a distinct press record"), including
   the DoubleTap case the architect says a window-based count would get wrong.
3. The 10,000-script floor (556 seeds) and the added test time.
4. The clipboard closing mode, the watchdog's ranged pump and main's E5 awake-stretch check through the shared
   wait-and-pump helper: no second wait, no sleep, `WM_QUIT` still ends in the restore.
5. The bench plan: R7, R8 (`KS_BENCH_LOAD=1`), R13, R14 and R14c, R15, R16, parent against HEAD, and no regression in
   the R19 family of lane 1.
6. The commit map C1-C12: one coherent item per commit, red-first, `README.md` with C2, `CHANGELOG.md` with C12, no
   book edit, no new dependency.
