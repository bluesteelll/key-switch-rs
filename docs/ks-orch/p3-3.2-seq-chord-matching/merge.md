# Merge: lane p3-3.2-seq-chord-matching (roadmap item 3.2)

Verdict: ACCEPT (results.md). Merged and pushed by the orchestrator on 2026-12-06.

## What was merged

- Branch `fix/sequence-chord-matching`, 23 commits over `master` `ad57808`, HEAD `956c2c9`.
- Merge commit `f6eeaa850804bc116987c28ba43f85c56a153c0e`, `git merge --no-ff`, 24 files, +1766/-400.
- Follow-up commit on `master` `fc97949ba1037edf55eb24a41129fa2d460c8156`: 7 files, +9/-9, documentation only.
- Pushed: `ad57808..fc97949  master -> master`. `master` = `origin/master` = `fc97949`.
- No tag, no release, no branch deletion, no force.

## Gate, measured by the orchestrator

| Tree | fmt | clippy -D warnings | cargo test --locked | mdbook build |
|---|---|---|---|---|
| merge commit `f6eeaa8` | exit 0 | exit 0 | lib 1069 passed / 0 failed / 12 ignored; ipc 7 passed; swch 0; doc 0 | exit 0 |
| final tree `fc97949` | exit 0 | exit 0 | lib 1069 passed / 0 failed / 12 ignored; ipc 7 passed; swch 0; doc 0 | exit 0 |

The book build wrote to `<orch>/p3-3.2-seq-chord-matching/book-merge`; the only warning is the known mdbook-mermaid 0.5.0-vs-0.5.4 preprocessor warning.

## The follow-up commit fc97949

1. R1-M3: rows 17, 18 and 19 of `book/src/config/known-issues.md` now link the merge commit `f6eeaa8`, as the legend of that page promises, instead of naming the branch.
2. The five config pages that said their facts describe `00b68d9`, "the head of the lane", now name `f6eeaa8`, the merge of roadmap item 3.2: `kinds.md`, `matching.md`, `structure.md`, `errors.md`, `triggers-conditions.md`. The code permalinks stay at `00b68d9`, where the engine code is byte-identical.
3. `CHANGELOG.md`: the older `### Added` entry no longer says that `allow_extra_modifiers` is a load error on `sequence` and `chord` bindings.

The results analyst's checklist named six "Facts describe commit" lines; five exist. `known-issues.md` has none: its header says "as of `00b68d9`", which stays true, and it was left alone.

## Lane record

| Stage | Report | Verdict |
|---|---|---|
| Cut | `cut.md`, `rulings.md`, `critique.md`, `critique_r2.md`, `critique_r3.md` | CUT READY after three critique rounds |
| Implementation | `impl.md` (393 lines, ends `DONE`) | 16 commits C1-C16, then fix rounds 1 and 2 |
| Context pack | `pack_r1.md` | 611 lines |
| Review round 1 | `review_r1.md` | CHANGES REQUESTED (0 / 2 / 4) |
| Test round 1 | `test_r1.md` | RED on two test-net gaps; gate and bench green |
| Fix round 1 | six commits `6fe2b90`, `5915470`, `da3ff0f`, `0518996`, `425e3bf`, `21b4d63` | all six findings closed except R1-M3 |
| Review round 2 | `review_r2.md` | APPROVED (0 / 0 / 1) |
| Test round 2 | `test_r2.md` | GREEN, nine of nine mutations caught |
| Fix round 2 | `956c2c9` | R2-M1 closed, documentation only |
| Results | `results.md` (625 lines) | ACCEPT |

## Bench (counted apart, never a pass)

Measured by the tester on `9a75363` (H) against `e2ddae7` (P): probe on P passes (R19w key-down mean 2.518 us against R19 0.358 us); on H R19w 0.318 us against R19 0.331 us + 0.1 us; the difference fell inside the larger spread, so the session was rerun (0.320 us against 0.327 us); the R19 family p99 is at most 0.8 us against the 100 us bound; R20 is evidence only. The later commits changed no bench logic, so the verdict stands for the merged tree.

## Manual checks for the owner (never run by an agent)

The three stubs of C15: `m1_scrolllock_then_ctrl_s_switches_the_layout`, `m2_holding_scrolllock_and_typing_x_types_x`, `m3_scrolllock_then_ctrl_shift_s_opens_save_as`. Nine further ignored tests predate this lane. Twelve ignored tests in total, none run.

## Follow-ups

Closed in this lane: FU-O1 (C14 `f60319a`), FU-G1 (C1 `e2ddae7`, measured in `test_r1.md`).
Open, with their owners, in `<orch>/phase-3/follow-ups.md`: FU-W1, FU-S1 (lane 4), FU-B1 (book sync), FU-B2, FU-O3 (owner decision), FU-O4 (owner decision).

## Not verified

The daemon was never started, no hook was installed, no input was injected and no registry value was written, by any agent, in this lane. The `cfgcheck` harness was run by the developer on ten examples in C16; the hook, executor, watchdog and IPC surfaces are untouched by this lane and were not audited.
