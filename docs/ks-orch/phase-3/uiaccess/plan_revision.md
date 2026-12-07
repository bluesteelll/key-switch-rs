# Phase 3 plan revision: the uiAccess deployment and the self-signed signing route

**Verdict: PLAN REVISION READY** (the owner questions in section 5 are values questions with a recommendation; none of them blocks the lane order, and each can be answered in one batch).

- **Written:** 2026-12-06, by the architect.
- **Tree examined:** `<repo>` = `C:\projects\switch-rs`, branch `master`, HEAD `7b107c0` ("Merge branch 'feat/clipboard-paste'"), working tree clean. Read-only: no edit, no commit, no checkout, no cargo command.
- **Inputs read:** `<orch>/phase-3/uiaccess/research.md` (355 lines), `<orch>/phase-3/uiaccess/impact.md` (766 lines), `<orch>/phase-3/plan_draft.md` (411 lines, pinned at `252daef`), `<orch>/OWNER-DECISIONS.md`, `<orch>/p3-*/spec.md` (8 specs), `<orch>/phase-3/scope/*.md` (5 reports), `docs/HANDOFF.md`, `book/src/roadmap.md`, `book/src/audit.md`, `book/src/gaps.md`, `book/src/build-and-run.md`, `build.rs`, `app.manifest`, `Cargo.toml`, `.github/workflows/ci.yml`, `src/main.rs`, `src/bin/swch.rs`, `src/config/loader.rs`, `src/core/windows_actions.rs`, `src/hook/ipc_server.rs`, `src/system/*.rs`, `src/logging/mod.rs`, `src/platform/foreground.rs`, `.claude/agents/*.md`.
- **Companion artefacts:** `<orch>/phase-3/uiaccess/owner-steps.md` (the owner's commands), `<orch>/p3-deploy-manifest/spec.md`, `<orch>/p3-3.4-config-location/spec.md`, `<orch>/p3-4.2-background-mode/spec.md`, `<orch>/p3-4.5-autostart/spec.md`, `<orch>/p3-release-sign-install/spec.md`, and the rewritten `<orch>/p3-3.3-launch-de-elevate/spec.md`.
- **Nothing under `<repo>/docs/ks-orch/` was touched** (the archived copies stay as they are).
- **Correction (orchestrator, 2026-12-06):** the paragraph this bullet replaces claimed that the bench lane
  `p3-3.5-budget-bench` "merged as `617a818`". That was wrong: `617a818` was the **HEAD of the shared checkout on the
  lane branch `perf/budget-bench`**. `master` and `origin/master` stayed at `7b107c0`; nothing was merged or pushed.
  Check `git rev-parse master`, never `git log -1`, when several agents share one checkout. The line references below
  are anchored at `7b107c0`, as the brief requires. The diff `7b107c0..617a818` touches `CHANGELOG.md`, `README.md`,
  `book/src/build-and-run.md`, `book/src/config/errors.md`, `book/src/glossary.md`, `src/bench.rs`,
  `src/hook/keyboard_hook_callback.rs`, `src/hook/main_thread.rs`, `src/logging/counters.rs` and `src/logging/writer.rs`.
  Every anchor cited here was re-checked on `617a818` and still holds, with one exception: the "elevated" comment in
  `src/hook/keyboard_hook_callback.rs` moved from `:1702` to `:1732` (the deploy spec carries both).

---

## 1. What the uiAccess decision changes in the plan

### 1.1 The shape of the change

The decision (owner, 2026-10-25, `CLAUDE.md` "Owner decisions"; `docs/HANDOFF.md:186`) replaces the daemon's `requireAdministrator` manifest with `uiAccess="true"`, and the signing route is now fixed: **a self-signed certificate created and imported by the owner on his own machine** (`<orch>/OWNER-DECISIONS.md`, 2026-12-06).

That is not a deployment-only change. It moves the daemon's privilege model, it breaks the config-location design, it changes what `swch open` means, it invalidates three build/CI assertions, and it rewrites the acceptance of roadmap item 3.3 and of the code-signing row.

**The phase grows from 8 lanes to 13.** Five lanes are new, one is rewritten, one is edited, and the plan-level artefacts (Checkpoint 3, the manual-check protocol, the release chore) change.

| Change | Lanes | Why |
|---|---|---|
| **New** | `p3-deploy-manifest`, `p3-3.4-config-location`, `p3-4.2-background-mode`, `p3-4.5-autostart`, `p3-release-sign-install` | the manifest and its consequences; roadmap 4.4 (now blocking), 4.2 and 4.5 pulled forward; the signed release |
| **Rewritten** | `p3-3.3-launch-de-elevate` | its baseline (an elevated daemon) and its acceptance ("Medium Mandatory Level") no longer hold |
| **Edited** | `p3-3.1-held-modifiers` | owner Q9 is answered **yes** (Breaking): the AltGr matching line moves into this lane |
| **Unchanged** | `p3-3.5-budget-bench`, `p3-3.4-groundwork`, `p3-3.2-seq-chord-matching`, `p3-3.1-input-module`, `p3-3.4-compiled-bindings`, `p3-3.4-zero-alloc` | none of them touches the manifest, the config path, the console or the pipe |

### 1.2 The privilege model, stated once

This is the correction that changes several acceptance lines, and it is the one place where the two reports disagree (section 6.2). `research.md` section 2.1 (Project Zero 2026-02-12; Microsoft Learn "Security Considerations for Assistive Technologies") gives three cases; the owner's case is the middle one:

| The owner's account | Integrity level | Token | Start prompt | Sees keys in elevated windows |
|---|---|---|---|---|
| administrator | **High (0x3000)** | the caller's **filtered (non-administrator)** token | **none** | **yes** |
| standard user | Medium+0x10 (0x2010) | standard | none | **no** |
| (today: `requireAdministrator`) | High | full administrator | UAC consent | yes |

So **uiAccess is not "medium"**. The daemon keeps the integrity level that makes the hook see elevated windows and loses the administrator rights. Consequences that the plan must carry:

- the owner must **stay in the Administrators group**; with a standard account the daemon sits at 0x2010 and cannot reach elevated windows (so the deployment would solve nothing);
- **no administrator rights**: no HKLM writes, no admin-only APIs, and the daemon cannot write into `C:\Program Files\` - which is why roadmap 4.4 is blocking and not merely nice;
- **the daemon's children inherit the token**: High IL, not elevated. `Launch` children are no longer administrator programs (this is the KS-09 half that the deployment solves by itself);
- **`Launch(elevated: true)` still prompts**: the "runas" verb from a filtered token gives a fully elevated child (admin token, High IL) after a consent prompt - the owner's answer of 2026-10-25;
- the pipe's SDDL needs no change (`src/hook/ipc_server.rs:67-83` already admits a medium client through `(A;;GRGW;;;IU)` and the medium mandatory label), but its **owner** becomes the signed-in user instead of "Administrators", because the SDDL has no `O:` part and Windows takes the owner from the creator's token (`src/hook/ipc_server.rs:62-66`);
- the log folder and the config folder are the **signed-in user's** folders: `%LOCALAPPDATA%\key-switch-rs` for the log (`src/logging/mod.rs:37`, `:184-186`, `src/system/known_folder.rs:18-30`) and, after roadmap 4.4, `%APPDATA%\key-switch-rs\config.ron` for the config.

### 1.3 What breaks in the tree (the touch set of the deployment block)

Every site below was re-read on `7b107c0`; the line numbers are the tree's, not the reports'.

| Site | What it says today | Lane |
|---|---|---|
| `build.rs:34` | `/MANIFESTUAC:level='requireAdministrator' uiAccess='false'` | deploy |
| `build.rs:37-42` | the GNU warning says "start it elevated yourself" | deploy |
| `build.rs:78-108` | three tests pin the link args and the warning text | deploy |
| `build.rs:196-215` | the KS-38 test (the daemon binary gets no libtest harness) | deploy (the reason changes, the rule stays) |
| `app.manifest:16-17`, `:22-25` | `uiAccess="false"` "because uiAccess=\"true\" requires a signed binary installed under a protected directory" | deploy (the file is deleted - section 1.6) |
| `Cargo.toml:19-30` | the `[[bin]] test = false bench = false` comment names the requireAdministrator manifest | deploy |
| `.github/workflows/ci.yml:42-56` | `grep -q requireAdministrator target/release/key-switch-rs.exe` must succeed, the same on `swch.exe` must fail | deploy |
| `.github/workflows/ci.yml:88-97` | the GNU job asserts the warning text | deploy |
| `src/bin/swch.rs:7`, `:61`, `:105-137` | "Launch the daemon elevated via UAC"; `ShellExecuteW` with the verb `"runas"` (`:119`) | deploy |
| `src/config/loader.rs:100-111`, `:159-179`, `:449` | the config lives next to the exe and is written there on first run | 4.4 |
| `src/main.rs:68-89` | the documented resolution order | 4.4 |
| `src/main.rs:47-63` (the `"Press Enter to exit..."` prompt at `:58`) and `src/core/app.rs:142-156` (the `println!` banner) | a console daemon | 4.2 |
| `src/bin/swch.rs:129` (`SW_SHOWNORMAL`) | the daemon gets a console window | 4.2 |
| `src/system/known_folder.rs:18-30` | only `FOLDERID_LocalAppData` | 4.4 (adds `FOLDERID_RoamingAppData`) |
| `src/hook/ipc_server.rs:57-83` | the comments say "an elevated daemon creates every later pipe instance through this entry" | deploy (comments only) |
| `src/system/single_instance.rs:111-112`, `:187` | "an elevated daemon is expected to refuse a non-elevated start" | deploy (comments only; the code already handles both `ERROR_ALREADY_EXISTS` and `ERROR_ACCESS_DENIED`, `:56-62`, `:116-117`) |
| the nine `.claude/agents/*.md` files | "the release daemon runs elevated", "`build.rs` embeds a `requireAdministrator` manifest" (`architect.md:37`, `:78`; `architecture-critic.md:63`, `:173`; `code-reviewer.md:25`, `:85`; `developer.md:32`; `doc-writer.md:45`; `project-analyst.md:48`; `researcher.md:39`; `results-analyst.md:24`, `:37`; `tester.md:26`, `:42`) | deploy (same commit) |
| `README.md:21`, `:765-768`, `:956`, `:1039-1041`; `CHANGELOG.md:21`, `:26`; `book/src/build-and-run.md:13`, `:31-32`, `:37-56`, `:63`, `:295-314`; `book/src/architecture.md:3`, `:614-618`, `:627-631`; `book/src/gaps.md:215`, `:240`, `:302`; `book/src/roadmap.md:894`, `:980` | the documentation surface | deploy + the Phase 3 book sync |

**No hot-path code is touched.** The deployment block adds nothing to the key path: the manifest is a link-time switch, the start verb is a start-time decision, the config path is read once at startup and watched by path (`src/main.rs:80`), the console attribute is a crate attribute, and the task XML is written once. The bench rows of lanes 1-5 therefore stay comparable with the final tip (plan_draft section 3, bench lane).

### 1.4 Roadmap items: pulled forward, raised, unchanged

| Roadmap item | Line at `7b107c0` | Decision | Why |
|---|---|---|---|
| **3.3** `Launch`/`OpenUrl` without elevation | `book/src/roadmap.md:733-741` | **stays, rewritten** | the Explorer route is still right, but the daemon is no longer an administrator; the acceptance "reports `Medium Mandatory Level`" becomes true of *every* process and witnesses nothing. New acceptance: the child's integrity level equals the daemon's (High), it carries **no enabled Administrators group**, it has its own console, `cwd:` is honoured, `elevated: true` prompts and yields an elevated child, and Explorer-unavailable is refused |
| **4.4** config location | `:823-831` | **pulled forward - blocking** | the daemon has no administrator rights, so it cannot write the template into `C:\Program Files\` (`src/config/loader.rs:162-166`, `:449`); a normal editor cannot save there either. The roadmap's own design (`%APPDATA%\key-switch-rs\config.ron`, a `portable` marker for the exe directory) already fits |
| **4.2** background mode | `:801-812` | **pulled forward** | a uiAccess daemon is a background service; 4.5's acceptance ("no window") depends on it, and the console window would sit on the taskbar of a program that now runs at High IL without a UAC prompt |
| **4.5** `swch autostart` | `:833-841` | **pulled forward, its "What" changes** | the "daily use" half of the deployment, and open question 3 (`:980`) said "Decide before 3.3 and **4.5**". `RunLevel=HighestAvailable` now has a different reason (see 1.5) and the task's program must be the CLI, not the daemon (1.5) |
| **4.1** IPC hardening | `:789-799` | **not pulled; priority raised** | the deployment does not need it. Its acceptance ("`tests/ipc_roundtrip.rs` passes in CI **without elevation**") becomes the production case, and KS-40 (a machine-wide pipe name) gets more important because the pipe's owner is now the user. It stays in Phase 4, and the scope of this run (everything to release) covers it there |
| **4.3** IPC v2, **4.6** tray | `:813-821`, `:843-852` | unchanged | not deployment prerequisites. 4.6's "Open config.ron (through 3.3, so without elevation)" qualifier becomes moot |
| **Project infrastructure, VERSIONINFO** | `:891` | unchanged, one decision taken | "Either embed `app.manifest` through `/MANIFESTINPUT` or delete it" - the deployment decides the *second* half now (1.6); the VERSIONINFO row itself stays "before the first release" |
| **Project infrastructure, "Release on a `v*` tag"** | `:892` | partly pulled | the ordering ("After 4.4") now holds inside Phase 3 (lane 7). The artefact must be **signed before it is zipped**, and the Windows Sandbox acceptance needs the certificate trusted inside the sandbox - an owner step, not an agent one |
| **Project infrastructure, "Code signing, winget, Scoop"** | `:894` | **split in two** | see 1.7 |
| **Open question 3** | `:980` | **decided** | the question text is marked decided on 2026-10-25; the revision answers its "Decide before 3.3 and 4.5" |

### 1.5 The autostart question, answered here (it is a technical fork, not an owner question)

Roadmap 4.5 creates a Task Scheduler task. Under uiAccess the task's **program** matters:

- A uiAccess binary "cannot be started via CreateProcess due to security restrictions" (AutoHotkey docs, quoted in `research.md` section 1.4, R9). The Task Scheduler creates its program directly, so a task that runs `key-switch-rs.exe` would either refuse to start it or start it **without** the UI Access flag - silently, with the symptom "the hook no longer sees elevated windows".
- The shell path is the documented one: the flag is applied when the launch goes through the shell (Explorer) and the UAC service, which is what `swch open` does with `ShellExecuteW`.

**Decision: the task runs `swch.exe open`, not the daemon.** `swch.exe` probes the pipe and then calls `ShellExecuteW` with the default verb, exactly like a manual `swch open`. The task keeps `RunLevel=HighestAvailable` (`book/src/roadmap.md:837`): the launcher needs a **full** token so that the UAC service recognises the caller as an administrator - a task running at `LeastPrivilege` would run the launcher with the filtered token, and the uiAccess level of the daemon then depends on a rule this research does not pin down (the Learn wording is "launched by a user who is **not** in the administrators group"). The daemon itself still gets **no** administrator rights; only the one-second launcher does. This is an architect decision with one owner observation attached (probe: the autostarted daemon's log line shows the uiAccess start).

### 1.6 `app.manifest`: deleted

`app.manifest` is **not** passed to the linker today (`build.rs:9`, `book/src/architecture.md:616`), so it is a second, hand-kept copy of the deployment decision that never ships. Its `requestedExecutionLevel` would have to change to `level="asInvoker" uiAccess="true"` (`:22-25`), and the linker switch `build.rs:34` would have to agree with it - two sources of truth for one fact, which is how the current drift started.

**Decision: the lane deletes `app.manifest`** and keeps the single linker switch, which is per-profile by construction (debug embeds nothing, `build.rs:27`). The `supportedOS` block (`app.manifest:28-35`) never shipped and is lost with it; that is recorded as a follow-up row, to be picked up with the VERSIONINFO item (`book/src/roadmap.md:891`) if the owner wants the compatibility GUIDs through `/MANIFESTINPUT`. The scan test in the lane pins the absence, so the file cannot come back with a stale `uiAccess="false"`.

### 1.7 The code-signing row, split

`book/src/roadmap.md:894` today reads: `| Code signing, winget, Scoop | The owner decides | L | SmartScreen does not warn |`. Under the owner's decision it becomes two rows:

| New row | When | Effort | Acceptance |
|---|---|---|---|
| **Code signing for uiAccess** (mandatory prerequisite of the deployment) | before the first release; in Phase 3, lane 11 | S | the release daemon is signed with a certificate that the **local machine** trusts (its root is in `Cert:\LocalMachine\Root`), it is installed under `C:\Program Files\key-switch-rs\`, it starts **without a UAC prompt**, and the hook sees keys typed into an elevated window |
| **Public-trust signing, winget, Scoop** (distribution and reputation) | the owner decides, after the first release | L | **"SmartScreen does not warn" is NOT met by the self-signed route** - a locally trusted certificate carries no reputation. It needs a commercial OV certificate or a cloud signing service (Microsoft Artifact Signing, SignPath for open source) |

The evidence for the split: a self-signed certificate in the machine's Root store satisfies the documented uiAccess check - "signed by a code signing certificate that's trusted by the local machine root certificate store. There was no special requirement for the certificate outside of this, for example it doesn't need to have a special EKU or cross signing by Microsoft" (Project Zero, 2026-02-12, quoted in `research.md` section 1.2) - and AutoHotkey ships exactly this route. SmartScreen's reputation comes from a publicly trusted CA, not from a locally trusted one (`research.md` section 4.2, last row). The row therefore stays open for the distribution half, and the release notes must say that the artefacts are signed with a certificate only the owner's machine trusts.

### 1.8 KS-09, KS-34 and the known issues under the new deployment

| Item | Today | Under uiAccess | Where it lands |
|---|---|---|---|
| **KS-09** "Launched programs inherit the elevated token and console" (`book/src/audit.md:32`, `:331`) | Open: item 3.3 | **half solved by the deployment**: a plain `Launch` child inherits the filtered, non-administrator token, so it is no longer an administrator program. **Not solved**: the console half (KS-34) and the `elevated: true` path, which still prompts. **New**: the child may inherit the UI Access flag as well (UNVERIFIED - `research.md` section 3), and if it does, a program started from `config.ron` can still type into elevated windows | launch lane (item 6 of its spec, rewritten); the audit status line becomes "Partly: item 3.3; the administrator-token half by the uiAccess deployment" |
| **KS-34** "`Launch` is not detached from the daemon's console" (`book/src/audit.md:662`) | Open: item 3.3 | unchanged - the deployment does not touch the console | launch lane (unchanged in substance) |
| Known issue 32 "`Launch` processes and `OpenUrl` handlers inherit the daemon's administrator rights without a UAC prompt" (`book/src/config/known-issues.md:76`) | Open | **closed by the deployment** for the administrator-rights half: the daemon has no administrator rights to inherit. The row stays for the `elevated: true` half and for the UI Access flag inheritance | launch lane's docs list |
| Known issue 85 "a daemon that is not elevated ... may see those keys in raw input but not in its hook (UIPI)" (`book/src/config/known-issues.md:153`) | declared | the deployment removes the premise for the **hook** side (the daemon is at High IL like the elevated windows); the raw-input side is unchanged | deploy lane's docs list (the row is re-worded, not closed) |
| Known issue 79 "a UAC prompt counts as input leaving only ..." (`book/src/config/known-issues.md:147`) | declared | the daemon no longer triggers a UAC prompt at start; `Launch(elevated: true)` and the owner's own prompts still do | unchanged |

### 1.9 The manual-check protocol changes

Under the old deployment the owner could test the elevated-window behaviour with a release build from `target/release`. Under uiAccess he cannot: an unsigned binary in a writable directory does not get the flag (`research.md` section 1.2, R4 and R7). **The elevated-window checks now need the signed Program Files install.**

| Before | After |
|---|---|
| "the release daemon" (any build) | "the **signed** daemon in `C:\Program Files\key-switch-rs\`, started through the shell" for every check that involves an elevated window |
| "the debug daemon" for the rest | unchanged - a debug build embeds no manifest (`build.rs:27`, test `build.rs:101-108`) and stays at medium IL; it remains the daily driver for the engine checks |
| the launch child's IL: "Medium Mandatory Level" | "High Mandatory Level **and** no enabled Administrators group" (section 4, row 7) |

The owner signs and installs from the branch build of any lane (the commands in `<orch>/phase-3/uiaccess/owner-steps.md`), so the deployment block's manual checks can run against the tip of the lane that is in flight.

---

## 2. The revised lane order (13 lanes)

| # | Lane | Branch | Size | Why here |
|---|---|---|---|---|
| 1 | `p3-3.5-budget-bench` | `perf/budget-bench` | S | unchanged (plan_draft section 3): the 50-binding rows must exist before the engine lanes change it. The deployment touches no hot-path code, so its rows stay comparable |
| 2 | `p3-3.4-groundwork` | `refactor/core-groundwork` | M | unchanged: the safety net (the flaky executor test, the 10,000-script net, the scan helper) before the five engine-changing lanes |
| 3 | `p3-3.2-seq-chord-matching` | `fix/sequence-chord-matching` | M | unchanged: the first typing fix, a hard prerequisite of `compiled` |
| 4 | `p3-3.1-input-module` | `fix/input-module` | M | unchanged: the prerequisite of `held`; it goes before the launch lane so that `platform/launch.rs` follows the same module shape |
| 5 | `p3-3.1-held-modifiers` | `fix/held-modifiers` | L | unchanged in position; **edited**: owner Q9 is yes, so the AltGr matching line joins item 6 (Breaking) |
| 6 | **`p3-deploy-manifest`** | `feat/uiaccess-manifest` | M | **new.** It must precede every other deployment lane: they are written against the uiAccess baseline. It also updates the nine agent role files in the same commit, so every later reviewer reads the true premise |
| 7 | **`p3-3.4-config-location`** | `feat/config-location` | M | **new (roadmap 4.4).** Blocking for the Program Files install: without it the daemon cannot write its own config on the first run, and no install can work |
| 8 | **`p3-4.2-background-mode`** | `feat/background-mode` | M | **new (roadmap 4.2).** A uiAccess daemon is a background service; 4.5's "no window" acceptance depends on it. Independent of lane 7 |
| 9 | **`p3-3.3-launch-de-elevate`** | `fix/launch-de-elevate` | M, risk L | **rewritten** (roadmap 3.3). It sits after lanes 6-8 because its baseline (a daemon without administrator rights) and its trust-boundary wording (the config now lives in a user-writable folder, item 4.4 already done) are only true then |
| 10 | **`p3-4.5-autostart`** | `feat/autostart` | M | **new (roadmap 4.5).** Last of the deployment block: it depends on lane 8 ("no window") and on the autostart decision in 1.5 |
| 11 | **`p3-release-sign-install`** | `chore/release-sign-install` | S | **new.** The repository half of the deployment (the documented signing and install route, the release packaging) and the owner's first-run check. It closes the deployment block, so the owner's decisive manual check (the hook sees elevated windows) runs against a complete, installable state |
| 12 | `p3-3.4-compiled-bindings` | `feat/compiled-bindings` | L | unchanged lane, moved from 7 to 12: a hard dependency on `seq` (done at 3), after `held` (5) so the engine's `Decision` shape is settled, and after the launch lane (9), whose `Launch` payload it carries |
| 13 | `p3-3.4-zero-alloc` | `perf/zero-alloc-engine` | L | unchanged lane, moved from 8 to 13: it extends `CompiledBindings` and rewrites the `Decision`, `FastAction` and `Launch` shapes that `held`, `launch` and `compiled` set - so it stays last |

**Every stated dependency of plan_draft section 3 still holds.** The plan's own reasons for the order survive: `bench` first (the rows must exist), `ground` second (the net before the engine changes), `seq` before `held` before `compiled` before `zero`, `input` before `launch`, `launch` before `zero` (the `Arc` payload and the `Decision.fire` type). The only new statements are the deployment block's internal order (manifest -> config location -> background mode -> launch -> autostart -> sign and install), which follows from the dependencies in sections 1.4 and 1.5.

**What was not reordered and why.** The deployment block is *not* moved to the front of the phase. Lanes 1-5 are pure engine work with no dependency on the deployment, they are the ones whose acceptance is fully automated, and putting the deployment first would make the whole phase wait on the owner's certificate schedule. Keeping them first also keeps the bench baseline (`P` = the merge of lane 1) on a tree that differs from the final tip only in non-hot-path files.

**The alternative, and why it was not taken.** impact.md section 4 offers a "phase 3.5" variant (the deployment as a separate track, the original lane order kept). It was rejected: it would leave the launch lane running against the *old* elevated baseline while the manifest is being changed elsewhere, and it would split one coherent deployment across two phases. The self-signed route needs no service, no account and no external dependency - it is one afternoon of owner time - so there is nothing to wait for.

**After lane 13:** the Phase 3 book sync (doc-writer), the orchestrator's chore (the bench-row rules for R19-R26, the CLAUDE.md layout), the closing release chore (version 0.3.0, `CHANGELOG.md`, the signed artefacts, the tag `v0.3.0` - after the owner's go, Q10), then Checkpoint 3.

---

## 3. What stays as it is in the eight existing lanes

| Lane | What stays | What changes |
|---|---|---|
| `p3-3.5-budget-bench` | the whole spec, the R19 family, the over-budget counter | nothing. The deployment adds no per-event work, so the rows stay comparable; the lane's own "bench on the parent and on HEAD" rule is unchanged |
| `p3-3.4-groundwork` | the whole spec | nothing. Its scan helper is reused by the deployment lanes (the `runas` scan, the manifest scan) |
| `p3-3.2-seq-chord-matching` | the whole spec | nothing |
| `p3-3.1-input-module` | the whole spec | nothing. Its `SendInput` shape is unchanged by the deployment |
| `p3-3.1-held-modifiers` | items 1-5, 7-10, the acceptance, the latency statement, the docs list | **item 6 only**: owner Q9 is answered **yes**, so the AltGr matching line ("LCtrl (0x21D) down, RAlt down, Q down does not fire Ctrl+Alt+Q") moves into this lane instead of new feature 2, and the matching half is **Breaking**. The spec's "unless Q9 is yes" branch becomes "Q9 is yes" |
| `p3-3.3-launch-de-elevate` | the Explorer route, the `cwd:`/`elevated:` fields, the console separation, the executor-block measurement, the trust-boundary item | **the baseline, the acceptance and the trust-boundary wording** (see section 1.8 and the rewritten spec) |
| `p3-3.4-compiled-bindings` | the whole spec | nothing except the position (7 -> 12) |
| `p3-3.4-zero-alloc` | the whole spec | nothing except the position (8 -> 13) |

---

## 4. The revised Checkpoint 3 (v0.3.0) and the deployment manual checks

### 4.1 The rows

The plan's rows 1-3 (gate, automated items, bench) are unchanged. Rows 4-8 change as follows.

| # | Row | Change |
|---|---|---|
| 1 | Gate green on the last Phase 3 merge; `cargo test` counts reported apart from the ignored manual and bench tests | unchanged |
| 2 | Automated: `SendInput(` on one line of `src` (input); the engine purity scan and >= 10,000 press-symmetry scripts (ground); `Engine::on_key`/`on_timer` allocate nothing under the counting allocator (zero); **the release daemon embeds the uiAccess manifest and `swch.exe` does not** (deploy) | **one automated item added** |
| 3 | Bench: P = the merge of bench, H = the last merge, one session, 3 runs each: the R19 family p99 <= 100 us; no row regressed beyond the CLAUDE.md rules | unchanged. The deployment block contributes no hot-path work, so the rows of lanes 1-5 stay comparable |
| 4 | **Deployment block (new, manual, owner)** - D1 to D9 in 4.2 | **new** |
| 5 | Manual: `Alt+J -> PressKey("Left")` moves the cursor in Notepad, no menu bar after Alt goes up; `Ctrl+Alt+L -> PressKey("L")` types `l` (3.1; KS-19) | unchanged, but the **precondition** changes: the checks that involve an elevated window need the signed install; the rest run against the debug build |
| 6 | Manual: `( sequence: (steps: ["ScrollLock", "Ctrl+S"]), action: SwitchLanguage )` switches the layout, opens no Save dialog, and `a` typed afterwards gives `a`; holding ScrollLock of `["ScrollLock","ScrollLock"]` and typing `x` types `x` (3.2; KS-15, KS-16) | unchanged |
| 7 | Manual: `Launch(exe: "cmd.exe", args: ["/k", "whoami /groups"])` from the release daemon reports `Medium Mandatory Level` in its own console (3.3; KS-09, KS-34) | **rewritten**: the child reports **High Mandatory Level with no enabled Administrators group** (it inherits the daemon's filtered token), it has its own console, and `elevated: true` shows a UAC prompt and gives an elevated child. See the launch spec's M1-M8 |
| 8 | Manual: 30 minutes of daily typing on the default config with Alt+Tab and one Win+L: CapsLock switches the layout, Shift+CapsLock toggles caps lock, nothing stuck in `osk.exe`, no `[ERROR]` in `daemon.log`; record the over-budget counter and `longest_callback_us` lines | unchanged |
| 9 | Release chore (after the owner's go, Q10): `Cargo.toml` version 0.3.0, `CHANGELOG.md` `## [0.3.0]`, tag `v0.3.0` | **extended**: the artefacts are signed before the zip, the zip carries the signed executables + `config.example.ron` + README + LICENSE + CHANGELOG + `SHA256SUMS.txt`, and the release notes say that the signature is a self-signed certificate that only the owner's machine trusts (section 1.7) |

### 4.2 The deployment manual checks (owner; agents never sign, install or run the daemon)

These replace the deployment-dependent rows of the plan's "manual checks after Phase 3" table. D1-D9 are the new ones; the plan's existing rows 19-26 (the launch lane's M1-M8) are rewritten in the launch spec.

| # | Check | Expected | Lane |
|---|---|---|---|
| **D1** | Start the signed daemon from `C:\Program Files\key-switch-rs\` through the shell (`swch open` from a **non-elevated** console) | **no UAC prompt**; the daemon's log line reports integrity level 0x3000 (High) and `TokenElevation = 0` | deploy |
| **D2** | **the decisive check**: type into an elevated window (Task Manager started with "Run as administrator") and watch the daemon's key counter | the counter moves with the signed install; it does **not** move with the debug (medium) daemon | deploy + sign/install |
| **D3** | `signtool verify /pa /v` on the installed executable, then modify one byte and verify again | "Successfully verified" first, "verification failed" after the byte | sign/install |
| **D4** | `Get-AuthenticodeSignature` on the installed executable | `Status = Valid`, the signer's subject is the owner's certificate | sign/install |
| **D5** | the first run of the installed daemon, then an edit of `%APPDATA%\key-switch-rs\config.ron` saved from a normal Notepad | the file is created on the first run; the edit takes effect (the hot reload) | 4.4 |
| **D6** | `swch open` from a normal console, then `swch status`, `swch off`, `swch on` from the same console | no console window appears; the three commands answer | 4.2 + deploy |
| **D7** | sign out and sign in again | the daemon runs with **no UAC prompt and no window**, and its log shows the uiAccess start line (D1's line) | 4.5 |
| **D8** (evidence, not a gate) | (a) start the **unsigned** release binary from a temp folder; (b) `Start-Process` (CreateProcess) the signed binary | record for each: does it start, at which integrity level, which dialog, which exit code. These are the two UNVERIFIED items of the research (the failure mode when a requirement is missing, and the CreateProcess refusal) | deploy + sign/install |
| **D9** (evidence, not a gate) | from the daemon, `Launch` a child that prints its own integrity level and `TokenElevation` | High (0x3000) and not elevated - and whether the child can type into an elevated window (the UI Access flag inheritance, UNVERIFIED) | launch |

---

## 5. The remaining owner questions (values and scope only)

The plan's Q1-Q3 and Q5-Q10 were answered on 2026-10-25 and are carried unchanged (Q1 (b), Q2 yes, Q3 for `Tap` and `Hold` with `DoubleTap` documented, Q5 prompt, Q6 `Launch` only, Q7 the profile folder, Q8 (a), Q9 yes, Q10 no v0.2.0). Q4 is decided (uiAccess). What follows are the questions the deployment raises. None of them blocks the lane order; they are asked in one batch.

**Q-A. Certificate lifetime and timestamping?**
- (a) 10 years, plus an RFC 3161 timestamp (`/tr <url> /td SHA256`);
- (b) 9999-01-01, no timestamp (the AutoHotkey style);
- (c) 1 year, plus a timestamp.
- **Recommendation: (a).** A timestamp keeps the signature valid after the certificate expires ("Without a time stamp, the signature becomes invalid when the signing certificate expires, and Windows will treat the binary as unsigned" - Microsoft Learn, "Time Stamping Authenticode Signatures", quoted in `research.md` R14), and ten years is not the permanent machine-wide trust anchor that (b) creates. (b) is the only option that needs no network at signing time.
- Evidence: `research.md` section 4.2 (the expiry cliff) and section 4.3 (the alternatives); the timestamp switch pair is documented in the Learn "Time Stamping" page.

**Q-B. Where does the daemon live?**
- (a) `C:\Program Files\key-switch-rs\` (per machine, admin-only writable);
- (b) another secure location from the documented list (the Windows directory, System32 - the two lists differ between Project Zero and the policy page, so they are not worth relying on).
- **Recommendation: (a).** Program Files is the only location both sources agree on, and it is the one the book already names (`book/src/build-and-run.md:312`, `:323`).
- Evidence: `research.md` section 1.3; the secure-location list in the policy page. The folder must be writable only by administrators - the ACL step in the owner's steps.

**Q-C. One signed artefact or two (a uiAccess release and an elevated fallback)?**
- (a) one signed uiAccess release, plus the unsigned debug build for development;
- (b) two signed releases (uiAccess and `requireAdministrator`).
- **Recommendation: (a).** Two releases mean two manifests, two signing runs and two install paths, and the fallback would silently restore the "administrator rights" the deployment gives up. The debug build already covers the "I need an elevated daemon" case during development.
- Evidence: `research.md` (architect question 8, "one signed artefact or two"); impact.md L1's manual acceptance.

**Q-D. Does `swch.exe` get signed as well?**
- (a) yes, both executables;
- (b) the daemon only.
- **Recommendation: (a).** Only the daemon's signature is load-bearing (it is the one that carries the uiAccess manifest), but signing the CLI costs one command and keeps one trust story for the release. The SmartScreen behaviour does not change either way: a locally trusted certificate gives no reputation (section 1.7).
- Evidence: `research.md` section 4.1 step 4 (`/sha1`, `/f`, `/s`); the roadmap's release row (`:892`) ships both executables.

**Q-E. Private-key custody?**
- (a) exportable, with one password-protected `.pfx` backup the owner stores off the machine;
- (b) non-exportable (no backup).
- **Recommendation: (a).** A lost key means a new certificate, a new root import and a re-sign of every artefact; the exposure is bounded by the password and the machine's own disk.
- Evidence: `research.md` section 4.2 ("The private key is lost -> the binary cannot be re-signed") and the AutoHotkey precedent (`EXPORTABLE`).

**Q-F. Does the owner want a publicly trusted certificate for distribution?**
- (a) not now - the self-signed route covers the owner's own machine, and the SmartScreen row stays open;
- (b) a commercial OV certificate (about $129-438 per year in the prices the research read);
- (c) Microsoft Artifact Signing (Public Trust needs the owner to be in the US, Canada, the EU, the UK, Australia, New Zealand, Japan, South Korea, Singapore, Switzerland, Norway or Israel; otherwise only Private Trust, which needs the same local root install);
- (d) SignPath's free open-source plan (the programme page was not readable in the research; approval criteria UNVERIFIED).
- **Recommendation: (a).** The owner's scope is his own machine. The decision is reversible, and the release notes will state the limitation.
- Evidence: `research.md` section 4.3 (the ranked alternatives with their costs and the country eligibility).

**Q-G. Does the owner stay in the Administrators group?**
- (a) yes, unchanged;
- (b) no - run the daemon under a standard account.
- **Recommendation: (a).** Under (b) the daemon runs at Medium+0x10 and cannot reach elevated windows, so the whole deployment would deliver nothing but the absence of a UAC prompt.
- Evidence: `research.md` section 2.1 and the Learn UIAccess overview ("launched by a user who is not in the administrators group, starts as 'medium+' IL and cannot access elevated UI").

**Q-H (architect decision, listed for the owner's information).** The Task Scheduler task runs `swch.exe open` at `RunLevel=HighestAvailable`, not the daemon binary, because a uiAccess binary cannot be started through `CreateProcess` (section 1.5). The daemon still gets no administrator rights. If the owner's observation (D7) shows the autostarted daemon without the flag, the fallback is a task that runs the daemon directly with the flag applied by a different route - the lane's cut decides after the observation.

---

## 6. What I checked, what I took on trust, and where the reports disagree

### 6.1 Checked against the tree at `7b107c0` (read-only)

Every line reference in the two reports that named a source file was re-read and confirmed, unless listed in 6.3: `build.rs:27`, `:32`, `:34`, `:37-42`, `:78-108`, `:196-215`; `app.manifest:16-17`, `:22-25`, `:28-35`; `Cargo.toml:19-33`, `:41-59` (the `windows` features, including `Win32_Security` and `Win32_UI_Shell`, which the new code needs - no new feature); `.github/workflows/ci.yml:42-56`, `:88-97`; `src/bin/swch.rs:7`, `:61`, `:71-96`, `:97-102`, `:105-137` (the `"runas"` literal at `:119`, the `ShellExecuteW` call at `:123-131`, `SW_SHOWNORMAL` at `:129`); `src/main.rs:12`, `:25`, `:47-63` (the "Press Enter" prompt at `:58`), `:68-89` (the config order at `:76`, the watcher at `:80`), `:91-109`; `src/config/loader.rs:100-111`, `:113-124`, `:126-137`, `:145`, `:159-179` (the template write at `:163`), `:449`; `src/core/windows_actions.rs:352-366`, `:368-390`; `src/hook/ipc_server.rs:57-83`, `:86-87`, `:100`, `:118`; `src/system/single_instance.rs:24`, `:38`, `:56-62`, `:111-117`; `src/system/known_folder.rs:18-30`; `src/logging/mod.rs:37`, `:184-186`; `src/platform/foreground.rs:29`, `:184-196`; `book/src/roadmap.md:733-741`, `:789-799`, `:801-812`, `:823-831`, `:833-841`, `:891`, `:892`, `:894`, `:980`; `book/src/audit.md:32`, `:331`, `:662`; `book/src/gaps.md:215`, `:240`, `:302`; `book/src/build-and-run.md:286-347`; `book/src/config/known-issues.md:76`, `:147`, `:153`; the nine `.claude/agents/*.md` files (16 lines in total); `docs/HANDOFF.md:24-27`, `:160-215`.

**Both reports' line numbers are accurate at `7b107c0`** (impact.md's own drift warning about the scope report pinned at `252daef` is correct: `launch_process` moved from `:312-326` to `:352-366`).

### 6.2 Where the two reports disagree, and my ruling

1. **"the daemon is medium from now on"** (impact.md section 3.1 and elsewhere) **vs** "High IL with a filtered non-administrator token" (research.md section 2.1 and its table). **research.md wins.** It cites Project Zero (2026-02-12) and the Learn UIAccess overview, and the rule it states is about the *account*, not the token. The difference is not cosmetic: the launch lane's acceptance line ("the child reports `Medium Mandatory Level`") would have been wrong under impact.md's framing, and the config-location blocker would have been stated with the wrong reason (impact.md: "a medium daemon cannot write there"; the right reason is "the daemon has no administrator rights"). Every acceptance line in section 4 and in the rewritten launch spec follows research.md.
2. **The self-signed certificate** (impact.md section 7.2: UNRESOLVED) **vs** research.md section 1.2: RESOLVED, yes. **research.md wins** - it is later, it cites the primary source, and it adds the prior art (AutoHotkey). One item stays open inside the resolved answer: whether the TrustedPublisher store is also needed is named by no source (research.md section 1.2), so the owner's steps observe it rather than assume it.
3. **The manifest route** (impact.md section 7.3: unresolved) **vs** research.md section 5: the linker switch is the cleaner route. **research.md wins**, and the revision adds the third option that neither report weighed: delete `app.manifest` (section 1.6), because the file is not passed to the linker today and is a second source of truth.
4. **Lane order.** impact.md section 4 puts the deployment at positions 6-10 with the launch lane at 9, and does not place L6 (`p3-release-sign-install`) in the order table at all. **The revision places the deployment block at 6-11**, with the sign-and-install lane at 11, closing the block before `compiled` (12) and `zero` (13) - the two lanes that must follow the launch lane and that the block does not touch.
5. **"the admin token is gone, so the pipe is fine"** (impact.md section 1.4, inference I2) **vs** the same report's own note that the pipe's **owner** changes. Both agree; the revision states both halves, because the owner change is what a reader of `src/hook/ipc_server.rs:62-66` will notice.

### 6.3 Taken on trust (not verifiable from this tree, not re-verified here)

- Every **Microsoft Learn and Project Zero quotation** in `research.md` (the uiAccess requirements, the three IL cases, the secure-location list, the PKI signature check, the "not in the administrators group" wording, the timestamping recommendation, the `signtool` switches). The architecture-critic may want a second reader on the IL table, because `research.md` itself flags that the nine "Administrator Protection" bypasses were fixed after that post.
- The **AutoHotkey prior art** (`inc/EnableUIAccess.ahk`: the machine Root store, the self-signed certificate with the code-signing EKU and expiry 9999, `CryptCreateSelfSignCertificate`, the manifest patch, and the "UIA.exe files cannot be started via CreateProcess" rule). It is the basis of the signing route and of the autostart decision (section 1.5), and it is GPL prior art that is described, never copied.
- The **New-SelfSignedCertificate parameter names** (the `-Type` value for code signing was not read in the research session) and the **`/sm` switch's text**: the owner's steps give the cmdlet form, a fallback form and an observation for each, rather than asserting them.
- The **exact ACL rule** for the secure location and the **exact failure mode** when a requirement is missing: the owner's steps observe both.
- The plan draft's and the scope reports' claims about the tree at `252daef`: they are the base of the eight unchanged specs, and each spec re-maps its lines at its cut.

### 6.4 What is still open after this revision

The **UI Access flag inheritance to children** (does a `Launch` child inherit the flag, and can it therefore type into elevated windows?) and the **Windows 11 "Administrator Protection"** behaviour on the owner's build are UNVERIFIED and become the owner's observations D8 and D9. Neither blocks a lane: the launch lane declares the uncertainty and the trust-boundary wording is written to hold either way.

---

## 7. Follow-ups created by this revision (not lanes)

| Follow-up | Where it goes |
|---|---|
| The `supportedOS` compatibility block is lost with `app.manifest`; pick it up with the VERSIONINFO item if wanted (`book/src/roadmap.md:891`) | the release chore after Phase 3 |
| The pipe's owner is now the signed-in user, so the user can change the pipe's DACL | roadmap 4.1 (Phase 4) |
| The UI Access flag may be inherited by `Launch` children | the launch lane's known-issue row (declared, UNVERIFIED) |
| The log-folder hardening (a junction planted in a user-writable folder) now applies to a uiAccess daemon instead of an elevated one | roadmap 4.1 / the log-folder follow-up |
| The `swch open` failure text no longer mentions a UAC prompt | the deploy lane |
| The release row's Windows Sandbox acceptance needs the root certificate inside the sandbox | the owner's steps |
