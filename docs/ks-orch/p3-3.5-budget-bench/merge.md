# Merge record: p3-3.5-budget-bench (lane 1 of Phase 3)

- **Verdict:** ACCEPT by `ks-results-analyst` on 2026-12-06; report: `results.md` (232 lines, on disk).
- **Branch:** `perf/budget-bench`, HEAD `9f6858a` (11 commits above `7b107c0`).
- **Merge:** `git merge --no-ff` into `master` -> merge commit `51ad7d86cc5f17d53909a2f34613b2612d47338b`
  ("Merge branch 'perf/budget-bench': the hot-path budget counters and the fifty-binding bench rows").
  No conflicts; 10 files, +986 / -41.
- **Gate on the merge commit (run by the orchestrator):** `cargo fmt --check` exit 0;
  `cargo clippy --all-targets --locked -- -D warnings` exit 0;
  `cargo test --locked` 1012 lib passed / 0 failed / 9 ignored, plus 7 `ipc_roundtrip` passed.
  Master before the merge had 1006 lib tests; the count rose, none was weakened or newly ignored.
- **Push:** `git push origin master` -> `7b107c0..51ad7d8`; `origin/master` = `51ad7d8`.
- **Manual checks:** none in this lane (no ignored test needs the daemon); nothing was run that installs a hook or injects input.

## Follow-ups carried forward (not blockers)

1. `src/logging/writer.rs:228-230` - a stale comment about the INFO rule (reviewer Minor). Offered to lane 2
   `p3-3.4-groundwork` as a one-line fix if it does not widen that lane's scope; otherwise a follow-up commit.
2. `book/src/architecture.md:370` - "twelve counts" is now fifteen counters. The analyst assigned it to the book sync
   (doc-writer), not to a lane.
3. The tester's 100 000-binding test depends on CPU speed. The analyst measured a 26-30x margin in the dev profile
   (`ran=2.618 ms` / `2.9936 ms`), so it is test hygiene, not a flake risk; direction: a pure counter-selection helper.
4. `p3-3.2-seq-chord-matching`: the inherited gate "R19w p50 <= R19 p50 + 0.1 us" is vacuous as built (both medians land
   on the key-up half). See `<orch>/p3-3.2-seq-chord-matching/notes-from-lane-1.md`; R19w may be NOT MEASURED.

## What lane 2 inherits

- New counters in `src/logging/counters.rs` (`callback_over_budget`, `callback_over_budget_with_action`) and the
  hook-path budget check in `src/hook/keyboard_hook_callback.rs`.
- The bench rows R19, R19b, R19c, R19w (plus the evidence rows R19e, R17f, R17p) in `src/bench.rs`; lane 2's bench
  acceptance must not regress them.
- Line anchors of the Phase 3 specs were computed at `252daef` and some were re-checked at `7b107c0`; lane 1 moved
  lines in `keyboard_hook_callback.rs`, `main_thread.rs`, `logging/counters.rs` and `logging/writer.rs`. Re-anchor at
  `51ad7d8`.
