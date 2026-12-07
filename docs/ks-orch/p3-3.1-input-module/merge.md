# Merge: lane p3-3.1-input-module (roadmap item 3.1, builder half of KS-36)

Verdict: ACCEPT (`results.md`, 348 lines). Merged and pushed by the orchestrator on 2026-12-06.

## What was merged

- Branch `fix/input-module`, 15 commits C1-C15 over `master` `fc97949`, HEAD `5c67875`.
- Merge commit `4f902452d49b041f7f8ce8570a8039e3a4e7d83a`, `git merge --no-ff`, 28 files, +2575/-794.
- Follow-up commit on `master` `a3eea5aa2694955a343c398de15fff7a8fc0abaf`: 7 files, +7/-7, documentation only.
- Pushed: `fc97949..a3eea5a  master -> master`. `master` = `origin/master` = `a3eea5a`.
- No tag, no release, no branch deletion, no force, no GitHub setting.

## Gate, measured by the orchestrator

| Tree | fmt | clippy -D warnings | cargo test --locked | mdbook build | release build |
|---|---|---|---|---|---|
| merge commit `4f90245` | exit 0 | exit 0 | lib 1102 passed / 0 failed / 12 ignored; ipc 7 passed; swch 0; doc 0 | exit 0 | exit 0 |
| final tree `a3eea5a` | exit 0 | exit 0 | lib 1102 passed / 0 failed / 12 ignored; ipc 7 passed; swch 0; doc 0 | exit 0 | not repeated (docs only) |

The book builds wrote to `<lane>/book-merge` and `<lane>/book-merge-final`; the only warning is the known mdbook-mermaid 0.5.0-vs-0.5.4 preprocessor warning.

## The follow-up commit a3eea5a

1. R1-M3: row 34 of `book/src/config/known-issues.md` links the merge commit `4f90245`, as the legend of that page promises, instead of naming the branch.
2. The six facts lines of the pages this lane edited now name the merge of roadmap item 3.1: `architecture.md`, `build-and-run.md`, `glossary.md`, `config/keys.md`, `config/errors.md`, `config/actions.md`. Each says that the code links into the files this lane changed are permalinks to `6381f59`, where the production code is byte-identical to the merge.
3. Not changed, by the results checklist: the 148 permalinks at `blob/6381f59/`, the header of `known-issues.md` ("as of `6381f59`"), `book/src/audit.md:680`, and `CHANGELOG.md` (checked line by line, nothing false).

## Lane record

| Stage | Report | Verdict |
|---|---|---|
| Cut | `cut.md` (936 lines, then Revision 4 and Revision 5), `rulings.md`, `critique.md`, `critique_r2.md`, `critique_r3.md` | CUT READY after three critique rounds; Revision 4 added D17, Revision 5 corrected three statements of D17 |
| Implementation | `impl.md` (sections 1-15) | C1-C9, then fix round 1 (C10-C13) and fix round 2 (C14-C15) |
| Context packs | `pack_r1.md`, `pack_r2.md` | 539 and 600 lines |
| Review round 1 | `review_r1.md` (611 lines) | CHANGES REQUESTED (0 / 2 / 4) |
| Test round 1 | `test_r1.md` (483 lines) | RED: mutation M10 uncaught; gate, red-firsts and bench green |
| Fix round 1 | C10 `52ba547`, C11 `3edcd0f`, C12 `6381f59`, C13 `dfaf7b5` | D17 implemented; M10 pinned |
| Review round 2 | `review_r2.md` (264 lines) | APPROVED (0 / 0 / 4) |
| Test round 2 | `test_r2.md` (685 lines) | RED: M9 and M11 uncaught, M12b bypassed the pin; gate and bench green |
| Fix round 2 | C14 `0a2819a`, C15 `5c67875` | OS-prefix term pinned, pin strengthened, R2-M1 and R2-M2 closed |
| Test round 3 | `test_r3.md` (244 lines) | GREEN, nine mutations caught, no findings |
| Results | `results.md` (348 lines) | ACCEPT |

## Bench (counted apart, never a pass)

Round 1 on `d38260a` against P `1130882`, six runs per tree: `H R22 p50 0.000 us <= P R22 p50 0.050 us + H R21 p50 0.000 us`. Round 2 on `dfaf7b5`, four runs per tree: `H R22 p50 0.000 us <= P R22 p50 0.100 us + H R21 p50 0.000 us`; R21v P 0.276 / H 0.279 us. No row breached its rule; R9 and R16 cannot be evaluated in this lane (FU-I8). C14 and C15 changed no production statement (the tester's hunk classification: 0 production hunks of 12), so the round-2 measurement stands for `5c67875`.

## Manual checks for the owner (never run by an agent)

The lane's M1-M8 and MC6 from `impl.md`, of which M4 is the one that matters for KS-36 (the app-level half: `PressKey("Up")` in an RDP or Hyper-V window with NumLock on, `PressKey("RAlt")` as AltGr), and the twelve ignored tests (eleven manual, one bench), of which only `platform::input::tests::the_menu_mask_key_is_inserted_into_the_input_stream` is this lane's. None of them was run by any agent; none counts as a pass.

## Follow-ups

Closed in this lane: FU-S1 (C2 `eae9dff`, pinned by C12 `6381f59` and C15 `5c67875`).
Open, with their owners, in `<orch>/phase-3/follow-ups.md`: FU-I1, FU-I2, FU-I3, FU-I4, FU-I5, FU-I7, FU-I8 (lane 4), FU-W1, FU-B1 (book sync), FU-B2, FU-O3 and FU-O4 (owner decisions).

## Not verified

The daemon was never started, no hook was installed, no input was injected and no registry value was written by any agent in this lane. `MapVirtualKeyW` was measured on one Windows build (10.0.26300) and two layouts; no CI run of the branch exists. The mask-retry loop of `carry_out` is unpinned by ruling (an equivalent mutation on the current call graph), and the watchdog pin checks the shape of the three scans, not the value of their ranges. Print Screen gets no extended flag (Q10) and Pause goes out with `wScan` `0x1D` (FU-I5, M7). The held-modifier half of roadmap item 3.1 is lane 5.