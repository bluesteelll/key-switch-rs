# Merge record: p3-3.4-groundwork (lane 2 of Phase 3)

- **Verdict:** ACCEPT by `ks-results-analyst` on 2026-12-06; report: `results.md` (384 lines, on disk).
- **Branch:** `refactor/core-groundwork`, HEAD `79335bc` - 14 commits above `51ad7d8`: the cut's twelve (C1-C12,
  `ef819b2`..`d692b65`) plus two test-only commits by the tester, `cfd2c5e` (the `NoAnswer` and `Busy` error-path
  tests) and `79335bc` (a time bound on the main loop's twin test).
- **Merge:** `git merge --no-ff` into `master` -> merge commit `ad578082cf0479dab67212c5b1b358ce0ed35e9f`.
  No conflicts; 16 files, +1909 / -248; new `src/platform/message_loop.rs`.
- **Gate on the merge commit (run by the orchestrator):** `cargo fmt --check` exit 0;
  `cargo clippy --all-targets --locked -- -D warnings` exit 0;
  `cargo test --locked` 1041 lib passed / 0 failed / 9 ignored, plus 7 `ipc_roundtrip` passed.
  The parent had 1021 lib tests running; +29 `#[test]`, none removed, none newly ignored.
- **Push:** `git push origin master` -> `51ad7d8..ad57808`; `origin/master` = `ad57808`.
- **Checks that ran:** three critique rounds on the cut, one review round (`review_r1.md`, APPROVED 0/0/1) and one
  delta review (`review_r1b.md`, APPROVED 0/0/0), the tester's gate with a full red-first replay, ten of the tester's own
  mutations, the bench (three runs per side plus one `KS_BENCH_LOAD=1` run per side; every row inside its rule;
  R19w MEASURED), 20 consecutive runs of the Delay deadline test, and a book build.
- **Manual checks:** M-C1 is the owner's, in a later batch, and was not run. No agent ran the daemon, `swch`, a hook,
  input injection or a registry write.

## What this merge does not do

- It **does not close roadmap item 3.4 as a whole**: the counting-allocator clause and `CompiledBindings` stay open by
  the cut's ruling and belong to lanes 12 (`p3-3.4-compiled-bindings`) and 13 (`p3-3.4-zero-alloc`).

## Follow-ups carried forward

See `<orch>/phase-3/follow-ups.md` for the full list with owners. Open after this merge: FU-W1, FU-S1, FU-O1, FU-B1,
FU-B2, FU-G1. Closed inside this lane: FU-E1 (`cfd2c5e`) and FU-T1 (`79335bc`).

## What lane 3 inherits

- `src/platform/message_loop.rs`: the shared wait and pump used by `MainThread::run` and the executor loop; the
  watchdog keeps its own ranged pump.
- `src/scan.rs`: the lexical scan helper, `code_lines` yielding exactly one entry per source line. Lane 3's scans
  should use it.
- The `#[cfg(test)]` collector in `Gestures` and the harness press-number chain; the property net at 556 seeds with
  the KS-25 check on 10,584 scripts (`engine::properties` runs about 20 s under `--test-threads=1`).
- The purity scan over `src/engine/*.rs` that replaces the roadmap's literal `rg` acceptance line.
- Notes: `<orch>/p3-3.2-seq-chord-matching/notes-from-lane-1.md` (R19w) and `notes-from-lane-2.md` (FU-O1).
