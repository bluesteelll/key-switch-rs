# Owner decisions for this run (2026-12-06, MCode orchestrator)

- **Scope:** everything to release - Phase 3 (8 lanes), Phase 4, the new features after stabilisation, the release pipeline, Checkpoint 3.
- **Push:** push to `origin master` after each lane's ACCEPT (merge --no-ff, gate green on the merge commit), as the project's git flow prescribes. Authorised by the owner on 2026-12-06.
- **uiAccess:** deployment with `uiAccess="true"`; signing route = a **self-signed certificate created and imported by the owner on this machine**. The orchestrator prepares the exact commands; the owner runs them. Agents never create, import or change certificates, never install under Program Files, never run the daemon.
- **Owner answers of 2026-10-25 stay binding** (docs/HANDOFF.md): Q1 (b), Q2 yes, Q3, Q5-Q7, Q8 (a), Q9 yes (Breaking), Q10 no v0.2.0.
- **Paths on this machine:** `<repo>` = C:\projects\switch-rs (master 7b107c0), `<orch>` = C:\projects\tmp\ks-orch. The D:/projects/key-switch-rs literals in CLAUDE.md describe another machine.
- **Toolchain:** cargo 1.100.1, rustc 1.100.1, x86_64-pc-windows-msvc (newer than the 1.99.1 of the hand-off; watch for new clippy lints).
- **Safety:** the owner uses this machine. No agent runs the daemon or swch, installs a hook, injects input or writes the registry. Manual checks stay with the owner.

## Owner answers of 2026-12-06 (questionnaire ask_cc535340e039da37d63a2820)

- **Model routing:** only `ks-architect`, `ks-architecture-critic`, `ks-developer` and `ks-code-reviewer` run on `minimax/MiniMax-M4` (explicit `model` in the task call; the agent's `config.yaml` `model:` does not reach child tasks). Every other role - `ks-tester`, `ks-results-analyst`, `ks-project-analyst`, `ks-researcher`, `ks-doc-writer` - stays on the default model. Lane 1 was produced on `MiniMax-M3.1-Flash`; its commit trailers are accurate and are not to be rewritten.
- **mdbook:** install it with `cargo install mdbook` (owner approved, 2026-12-06), so the book can be built and its links checked.
- **Signing certificate:** validity **10 years**, signatures carry an **RFC 3161 timestamp** (so the signature outlives the certificate's expiry).
- **Private key:** the certificate is created with an **exportable private key**, and the key is kept as **one password-protected `.pfx`**; the owner creates, imports and stores it. The orchestrator prepares the commands, the owner runs them.
