# Lane reports archive

This folder travels with the repository and holds the lane reports of the programme: the cut, the
critiques, the orchestrator's rulings, the implementation notes, the review and test reports, the
verdicts and the bench tables of each lane, with the Phase 3 plan documents. CLAUDE.md names `<orch>` as
the working place for lane reports; this is the copy that survives a lost machine.

## State: frozen on 2026-12-07 (owner decision)

Development was frozen by the owner on 2026-12-07 at `master` = `a3eea5a`. The repository was clean and
pushed at that commit; the only commit after it is this archive with the note in `docs/HANDOFF.md`.

**Merged (Phase 3, lanes 1 to 4).**

| # | Lane | Merge |
|---|---|---|
| 1 | `p3-3.5-budget-bench` | `51ad7d8` |
| 2 | `p3-3.4-groundwork` | `ad57808` |
| 3 | `p3-3.2-seq-chord-matching` | `f6eeaa8` |
| 4 | `p3-3.1-input-module` | `4f90245`, documentation follow-up `a3eea5a` |

The three gates were green on `4f90245`: fmt, clippy with `-D warnings`, 1102 library tests passed with
12 ignored, 7 `ipc_roundtrip` tests, and the book build. `a3eea5a` changed documentation only.

**Not merged: lane 5 `p3-3.1-held-modifiers`.** There is no branch and no code. The design is finished
to the cut's own verdict: `p3-3.1-held-modifiers/cut.md` carries Revision 2 and Revision 3, which answer
the two critique rounds (`critique.md`, `critique_r2.md`) and the orchestrator's rulings (`rulings.md`,
`rulings_r2.md`), and ends with **CUT READY**. Revision 3 was written on 2026-12-07 and has not been
through a critique: the rulings require a third, delta-scoped round against it. After that come the
implementation on branch `fix/held-modifiers`, the review, the tester, the verdict and the merge.

**Not started: lanes 6 to 13** of `phase-3/uiaccess/plan_revision.md` section 2 (the deployment block,
the launch lane, the compiled bindings and the zero-alloc engine). Their specs are archived here:
`p3-deploy-manifest/`, `p3-3.4-config-location/`, `p3-4.2-background-mode/`, `p3-3.3-launch-de-elevate/`,
`p3-4.5-autostart/`, `p3-release-sign-install/`, `p3-3.4-compiled-bindings/`, `p3-3.4-zero-alloc/`.

## What this archive holds and what it does not

- **Held:** every Markdown report of the Phase 3 lanes and of the plan (`phase-3/`), the lane specs,
  `OWNER-DECISIONS.md` and `baseline-gate.txt`, copied from `<orch>` and checked by SHA-256.
- **Not held:** generated output (`book/`, `book-*/`, `target-wt/`) and the lanes' helper files (`.ps1`,
  `.py`, `.log`, the `.txt` mutation lists). They stay in `<orch>` on the machine that produced them.
- The reports of Phases 0 to 2 were archived earlier; their folders are unchanged.

## Open points

- `phase-3/follow-ups.md` lists the open follow-ups; FU-I2, FU-O3 and FU-O4 wait for an owner decision.
- No manual check of Phases 1 to 3 has been run by the owner, and Checkpoints 1 and 2 have no record of
  being run (`docs/HANDOFF.md`).
