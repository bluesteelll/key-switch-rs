# Lane spec: p3-release-sign-install - the signed release: the signing route, the install and the release artefacts

Branch: chore/release-sign-install

Roadmap "Project infrastructure" rows (book/src/roadmap.md :891-894 at 7b107c0): the release on a `v*` tag (:892) and "Code signing, winget, Scoop" (:894). The code-signing row is **split** by this lane (plan_revision section 1.7): the uiAccess signature is a **mandatory prerequisite** of the deployment (Phase 3, this lane), and the SmartScreen/distribution half stays a later decision the owner makes. The signing route is fixed by the owner on 2026-12-06 (`<orch>/OWNER-DECISIONS.md`): a **self-signed certificate created and imported by the owner on his own machine**; the orchestrator prepares the exact commands, the owner runs them. The agents never create, import or change a certificate, never install under Program Files, never run the daemon and never inject input (`CLAUDE.md` "Safety rules for agents"). Evidence: `<orch>/phase-3/uiaccess/research.md` section 4 (the self-signed route, step by step) and `<orch>/phase-3/uiaccess/impact.md` section 5 (the owner's seven steps); the plan: `<orch>/phase-3/uiaccess/plan_revision.md` sections 1.7, 1.9, 2 (lane 11 of 13) and 4.2 (D1-D9).

The canonical command sequence lives in `<orch>/phase-3/uiaccess/owner-steps.md` (the owner's working copy, with the placeholders named and every UNVERIFIED item marked as an observation). **This lane writes the public version of it into the book** (`book/src/build-and-run.md`) and adds the release packaging. The book and the owner's steps must agree command for command; the cut cross-checks them.

1. `book/src/build-and-run.md` gains a section "Signing and installing the release daemon" with the exact, ready-to-run PowerShell commands, in this order: create the self-signed code-signing certificate; export it and import it into `Cert:\LocalMachine\Root` (the machine's Trusted Root store, the store the documented uiAccess check names); sign the release daemon with `signtool` (`/fd SHA256`, a thumbprint, and the timestamp pair `/tr <url> /td SHA256`); verify with `signtool verify /pa /v` and `Get-AuthenticodeSignature`; install both executables into `C:\Program Files\key-switch-rs\` and set the ACL so the interactive user cannot write the folder; the first-run check (no UAC prompt, the daemon's integrity line, the decisive elevated-window check); the config location (`%APPDATA%\key-switch-rs\config.ron`) and the autostart task.
   Every command names its placeholders (`$thumbprint`, `$installDir`, `$signedExe`, `$timestampUrl`), says what it does and how the owner confirms it worked. The items the research marks **UNVERIFIED** are written as observations the owner records, not as assumptions:
   - whether the TrustedPublisher store is also needed (no source names it);
   - the failure mode when a requirement is missing (unsigned, or in a writable directory): does the daemon start, at which integrity level, which dialog, which exit code;
   - the exact error when a uiAccess binary is started through `CreateProcess`;
   - whether a non-elevated `swch` can create the Task Scheduler task without administrator rights.
2. A new `scripts/release.ps1` stages the release **without** signing and without installing: it takes an input folder (the signed binaries) and an output folder, copies `config.example.ron` from `src/config/default_config.ron`, copies README.md, LICENSE and CHANGELOG.md, writes `SHA256SUMS.txt` (`Get-FileHash -Algorithm SHA256`, one line per file: the lowercase hex hash, two spaces, the file name), and zips the result. The script never calls `signtool`, never touches a certificate store and never needs the daemon.
3. The release artefacts per roadmap :892: a zip with **both** executables, `config.example.ron`, README, LICENSE and CHANGELOG, and `SHA256SUMS.txt`; the release notes come from the CHANGELOG. The signed binaries are the owner's output of step 1 - the script consumes them, it does not produce them.
4. The roadmap rows: the code-signing row (:894) is split into "Code signing for uiAccess" (mandatory, done in this lane) and "Public-trust signing, winget, Scoop" (the owner decides later; its acceptance "SmartScreen does not warn" is **not** met by a self-signed certificate). The release row (:892) gets its status; its Windows Sandbox acceptance needs the root certificate inside the sandbox, which is an owner step.
5. The version row (:891) is **not** this lane: the VERSIONINFO resource and the git hash stay a chore of the release after Phase 3 (plan_revision section 1.4). This lane records that in the roadmap row.
6. The CHANGELOG entry for the deployment: the release notes must say that the artefacts are signed with a self-signed certificate that **only the owner's machine trusts** - a reader on another machine gets no SmartScreen reputation (plan_revision section 1.7).

Acceptance:
- Unit/CI: `scripts/release.ps1` is run against a staging folder of dummy files; the zip contains exactly the six expected members (`key-switch-rs.exe`, `swch.exe`, `config.example.ron`, `README.md`, `LICENSE`, `CHANGELOG.md`) plus `SHA256SUMS.txt`, and every line of `SHA256SUMS.txt` matches `Get-FileHash` of the corresponding member. The script is refused a second run over an existing output folder without `-Force`, so a release cannot silently mix two builds.
- Unit (scan): the script contains no `signtool` call, no certificate cmdlet and no reference to a certificate store - the signing stays the owner's.
- Unit (doc): the book's signing section and `<orch>/phase-3/uiaccess/owner-steps.md` name the same stores (`Cert:\LocalMachine\Root`), the same switches (`/fd SHA256`, `/sha1`, `/tr`, `/td SHA256`, `/pa`) and the same install folder. A scan test compares the two files' command lines, so the two copies cannot drift.
- Gate green.
- Manual (owner only; the agents never sign, install or run the daemon):
  - **D1**: the signed daemon starts with no UAC prompt and logs 0x3000 / "not elevated";
  - **D2** (the decisive check): the hook sees keys typed into an elevated window (Task Manager started with "Run as administrator"), and does not with the debug daemon;
  - **D3**: `signtool verify /pa /v` succeeds on the installed executable and fails after one byte is changed;
  - **D4**: `Get-AuthenticodeSignature` reports `Status = Valid` with the owner's certificate as the signer;
  - **D5**: the first run creates `%APPDATA%\key-switch-rs\config.ron` and a Notepad edit takes effect;
  - **D6**: `swch status`, `swch off` and `swch on` answer from a normal console, with no console window;
  - **D7**: after signing in again the daemon runs with no UAC prompt and no window;
  - **D8a/D8b** (evidence): the unsigned release binary from a temp folder, and `Start-Process` (CreateProcess) on the signed binary - the exact behaviour is recorded, not assumed.
- The full command-by-command sequence is in `<orch>/phase-3/uiaccess/owner-steps.md`.

Latency: none. The lane touches no runtime code; the release artefacts are built once, by hand, outside the daemon's life.

Docs: CHANGELOG `[Unreleased]`: Added: "the release artefacts are signed with a self-signed certificate that only the owner's machine trusts" and the release packaging. README.md: the release section (:404-410, :923-927). `book/src/build-and-run.md`: the new "Signing and installing the release daemon" section and the release section. Book-sync list in impl.md with file:line: `book/src/roadmap.md` :891-894 (the split rows and the release row's status), `:980` (open question 3, decided); `book/src/gaps.md` :240` (the release-packaging row closes when the zip exists); `book/src/config/known-issues.md` if the release leaves a residual.

---
