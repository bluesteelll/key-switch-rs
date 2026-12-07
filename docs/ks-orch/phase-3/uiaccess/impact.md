# uiAccess deployment: codebase impact on master `7b107c0`

**Verdict:** the move is feasible and mostly a *deployment* change, but it is not only a deployment change.
It breaks the config-location design (roadmap 4.4 must be pulled forward), it changes the meaning of
`swch open`, it invalidates three build/CI assertions, and it rewrites the acceptance of roadmap item 3.3.
One research gap (does a self-signed certificate satisfy the uiAccess requirement) is outside this report and
is currently unanswered: `docs/HANDOFF.md:26-27` records that the uiAccess workflow was stopped before it
wrote `research.md`.

## 0. Scope and method

- **Read**: `master` at `7b107c0` ("Merge branch 'feat/clipboard-paste'"), branch `master`, working tree clean.
  Files read: `build.rs`, `app.manifest`, `Cargo.toml`, `.github/workflows/ci.yml`, `src/main.rs`,
  `src/bin/swch.rs`, `src/config/loader.rs`, `src/core/app.rs`, `src/core/windows_actions.rs`,
  `src/hook/ipc_server.rs`, `src/hook/installer.rs`, `src/hook/control_window.rs`, `src/hook/watchdog/mod.rs`,
  `src/ipc.rs`, `src/logging/mod.rs`, `src/platform/foreground.rs`, `src/system/known_folder.rs`,
  `src/system/registry.rs`, `src/system/single_instance.rs`, `book/src/{audit,architecture,gaps,roadmap,
  build-and-run}.md`, `book/src/config/{known-issues,structure}.md`, `README.md`, `CHANGELOG.md`,
  `src/config/default_config.ron`, `docs/HANDOFF.md`, `docs/ks-orch/phase-3/plan_draft.md`,
  `docs/ks-orch/phase-3/scope/3.3-launch.md`, `docs/ks-orch/p3-3.3-launch-de-elevate/spec.md`,
  `docs/ks-orch/phase-3/uiaccess-scope.workflow.js`.
- **Not run**: no cargo command, no build, no daemon, no hook, no injection, no registry write, no certificate
  operation. Read-only on the repository.
- **Notation**: `file:line` is relative to the repository root and refers to `7b107c0` unless a line says
  otherwise. Facts are marked **[F]** (verified by reading this tree); inferences are marked **[I]** and live in
  section 6; anything unverified is marked **[U]** and listed in section 7.
- **Drift warning**: `docs/ks-orch/phase-3/scope/3.3-launch.md` and
  `docs/ks-orch/p3-3.3-launch-de-elevate/spec.md` cite line numbers at `252daef`. The tree has moved since
  (the `feat/clipboard-paste` lane merged). For example the scope report says
  `src/core/windows_actions.rs:312-326` is `launch_process`; on `7b107c0` it is at
  `src/core/windows_actions.rs:352-366`. Every line number below is from the current tree.

---

## 1. Every place that assumes or documents that the daemon runs elevated

### 1.1 Build and manifest

| Site | Fact |
|---|---|
| `build.rs:21-47` | `directives(is_windows, target_env, profile)` is a pure function; the manifest is emitted only under `if is_windows && profile == "release" && target_env == "msvc"` (`build.rs:27`). **[F]** |
| `build.rs:32` | `cargo:rustc-link-arg-bin=key-switch-rs=/MANIFEST:EMBED` - scoping to the **daemon binary only** by `-bin=`. `swch.exe` never gets it. **[F]** |
| `build.rs:34` | `cargo:rustc-link-arg-bin=key-switch-rs=/MANIFESTUAC:level='requireAdministrator' uiAccess='false'` - the one line that must change. **[F]** |
| `build.rs:37-42` | Non-MSVC release: a cargo warning "no UAC manifest is embedded ... start it elevated yourself". The word "elevated" is in the shipped warning text. **[F]** |
| `build.rs:78-88` | Test `msvc_release_embeds_uac_manifest_into_daemon_only` pins the two exact link args, including the literal `uiAccess='false'`. **Turns red on any change.** **[F]** |
| `build.rs:91-99` | Test `gnu_release_gets_no_msvc_linker_flags_but_a_warning` pins the warning text fragment "no UAC manifest". **[F]** |
| `build.rs:101-108` | Test `debug_builds_embed_nothing_and_do_not_warn`: a debug build embeds no manifest at all. **This must stay true under uiAccess** (an unsigned debug binary cannot be a uiAccess binary). **[F]** |
| `build.rs:196-215` | Test `daemon_bin_builds_no_test_or_bench_harness` (KS-38): because the daemon's manifest lands in any libtest harness built from `src/main.rs`, `Cargo.toml` must set `test = false`/`bench = false`. The reason changes (an elevation-requiring harness vs. a uiAccess-requiring harness), the flags stay. **[F]** |
| `app.manifest:9-18` | The comment says explicitly: `uiAccess="false"` because `uiAccess="true"` requires a signed binary installed under a protected directory (Program Files), "which we do not ship as". **[F]** |
| `app.manifest:22-25` | `<requestedExecutionLevel level="requireAdministrator" uiAccess="false"/>`. **[F]** |
| `build.rs:9` and `book/src/architecture.md:616` | `app.manifest` is **not** passed to the linker (no `/MANIFESTINPUT`); its `supportedOS` block never ships. The linker generates the manifest from `/MANIFESTUAC` alone. **[F]** |
| `Cargo.toml:19-33` | `[[bin]] name = "key-switch-rs"` with `test = false`, `bench = false`; the comment at `:19-30` names the `requireAdministrator` manifest as the reason. **[F]** |
| `.github/workflows/ci.yml:42-52` | CI step "UAC manifest in key-switch-rs.exe only": `grep -q requireAdministrator target/release/key-switch-rs.exe` must succeed, and `grep -q requireAdministrator target/release/swch.exe` must fail. **Turns red under uiAccess.** **[F]** |
| `.github/workflows/ci.yml:88-97` | The `windows-gnu` job asserts the warning text 'no UAC manifest is embedded' appears in the release build output. **[F]** |
| `book/src/build-and-run.md:13` | The target table: "Only this target embeds the UAC manifest." **[F]** |
| `book/src/build-and-run.md:31-32` | Build table: release means `requireAdministrator`. **[F]** |
| `book/src/build-and-run.md:37-56` | The section "Debug and release differ in elevation"; `:43` quotes the exact `/MANIFESTUAC:level='requireAdministrator' uiAccess='false'` string; `:48` "Only `key-switch-rs.exe` gets the elevation request"; `:49` "A debug daemon makes no elevation request"; `:56` the `Select-String ... requireAdministrator` verification command. **[F]** |
| `book/src/build-and-run.md:63` | The binary table: "`requireAdministrator` in release builds". **[F]** |
| `book/src/build-and-run.md:434` | The CI table row naming the manifest check. **[F]** |
| `README.md:21` | Layout line: "build.rs - emits /MANIFESTUAC linker arg for the daemon binary only". **[F]** |
| `README.md:765-768`, `:956` | "The `requireAdministrator` manifest is embedded only by the MSVC linker"; "Per-binary `requireAdministrator` manifest embedded via raw MSVC linker flag (`/MANIFESTUAC`) in `build.rs`". **[F]** |
| `book/src/roadmap.md:891` | The VERSIONINFO row: "Either embed `app.manifest` through `/MANIFESTINPUT` or delete it" - a deferred decision that now has a stake, because the uiAccess flag must be in the manifest that ships. **[F]** |

### 1.2 `swch open`

| Site | Fact |
|---|---|
| `src/bin/swch.rs:7` | Module doc: "`swch open` | Launch the daemon (`key-switch-rs.exe`) elevated via UAC". **[F]** |
| `src/bin/swch.rs:61` | Usage line: "open    Launch the daemon (UAC prompt)". **[F]** |
| `src/bin/swch.rs:71-96` | `cmd_open()` first probes the pipe with a `status` request; only a missing pipe means "no daemon" (`:74-96`). **[F]** |
| `src/bin/swch.rs:97-102` | The daemon is found **next to `swch.exe`**: `current_exe()` -> `pop()` -> `push("key-switch-rs.exe")`; the error is "daemon binary not found at ...". Consequence: `swch.exe` and `key-switch-rs.exe` must be installed in the same folder. **[F]** |
| `src/bin/swch.rs:105-132` | The start itself: `ShellExecuteW(None, "runas", exe, None, None, SW_SHOWNORMAL)`. The verb literal is at `:119`, the call at `:123-131`, `SW_SHOWNORMAL` at `:129`, and `lpDirectory` is `None` (so the daemon's cwd is System32). **[F]** |
| `src/bin/swch.rs:105-108` | The comment: "The daemon's embedded manifest demands admin anyway, so a plain Command::spawn would just fail with 'operation requires elevation' (os error 740)". **[F]** |
| `src/bin/swch.rs:133-137` | Failure path: "ShellExecuteW failed (code {}) - user may have declined the UAC prompt". **[F]** |
| `book/src/build-and-run.md:292` | "It always uses the `runas` verb, even for a debug build, so it always elevates." **[F]** |
| `book/src/build-and-run.md:247`, `:262` | The `swch open` row and the usage block, both naming the UAC prompt. **[F]** |

**[I]** Under uiAccess the daemon needs no elevation, so the `runas` verb in `swch open` becomes actively
wrong in two ways: it forces a UAC prompt for a program that does not need one, and it starts the daemon at
*high* integrity instead of at the uiAccess level. `swch open` must stop using `runas`.
Note this is **not** only a release-build change: today the debug build has no manifest, so `runas` on a debug
daemon is the only way it gets elevated at all, and `build-and-run.md:292` says so. Removing `runas` changes
the developer's loop, which is acceptable because a uiAccess daemon must be signed and installed anyway (see 2.6).

### 1.3 The single-instance object

| Site | Fact |
|---|---|
| `src/system/single_instance.rs:24` | `INSTANCE_MUTEX_NAME = r"Localkey-switch-rs"` - session namespace, so only one daemon per Windows session. **[F]** |
| `src/system/single_instance.rs:45-50` | `CreateMutexW(None, false, ...)` - the **default** security descriptor; the comment notes the handle is not inheritable "so a `Launch` child never keeps the name alive (KS-09)". **[F]** |
| `src/system/single_instance.rs:56-62` | `ERROR_ALREADY_EXISTS` -> `AlreadyRunning`, the handle closed before returning. **[F]** |
| `src/system/single_instance.rs:109-118` | `classify_open_error`: `ERROR_ACCESS_DENIED` on open is also `AlreadyRunning`, with the comment "as one created by an elevated daemon is expected to refuse a non-elevated start: the name is held". **[F]** |
| `src/system/single_instance.rs:187` | Test comment: "elevated daemon's mutex refuses a medium-integrity start the same way". **[F]** |
| `src/main.rs:24-37` | The guard is taken **before** the config is read, before the pipe and before the hooks; a refused start logs one line and exits with code 2 (`src/main.rs:12`, `EXIT_ALREADY_RUNNING`). **[F]** |

**[I]** The guard itself does not need to change. With a medium daemon the mutex owner becomes the user rather
than "Administrators", so the *same-user* second start is refused by `ERROR_ALREADY_EXISTS` (already handled)
rather than by `ERROR_ACCESS_DENIED` (also already handled). Both paths land in `AlreadyRunning`. The only
doc-visible change is the wording of the comments at `:111-112` and `:187`.

### 1.4 The IPC pipe and its DACL

| Site | Fact |
|---|---|
| `src/hook/ipc_server.rs:67-83` | `PIPE_SDDL`: `D:P` (protected) + `(A;;GA;;;SY)` + `(A;;GA;;;BA)` + `(A;;GRGW;;;IU)` + `S:(ML;;NWNR;;;ME)` (medium mandatory label, no write up / no read up). **[F]** |
| `src/hook/ipc_server.rs:57-66` | The doc: "Without one, Windows gives the pipe its default DACL, whose owner entry is Administrators when the daemon runs elevated; that entry is deny-only in a normal console's token, so `swch` got 'Access is denied'." **[F]** |
| `src/hook/ipc_server.rs:62-66` | "There is no `O:` (owner) or `G:` (group) part: Windows takes both from the creator's token." **[F]** |
| `src/hook/ipc_server.rs:70-73` | "Administrators: full control. An elevated daemon creates every later pipe instance through this entry, whatever the logon type." **[F]** |
| `src/hook/ipc_server.rs:74-80` | "Interactive users: read and write, so a non-elevated swch reaches an elevated daemon. GW includes FILE_APPEND_DATA, which is also FILE_CREATE_PIPE_INSTANCE: a daemon started from a normal console creates its later instances through this entry." **[F]** |
| `src/hook/ipc_server.rs:100-110` | `create_listener`: `ListenerOptions::new().name(name).security_descriptor(pipe_security()?).create_sync()`. **[F]** |
| `src/hook/ipc_server.rs:115-118` | `bind`: the name is created with `FILE_FLAG_FIRST_PIPE_INSTANCE`, so a taken name is refused with `ERROR_ACCESS_DENIED` (test at `:400-406`). **[F]** |
| `src/hook/ipc_server.rs:349-375` | Test `pipe_sddl_grants_exactly_system_admins_and_interactive_users_and_labels_medium` pins the exact SDDL string, so dropping the label or widening the DACL turns a test red. **[F]** |
| `src/ipc.rs:34` | `PIPE_NAME = "key-switch-rs.sock"` - machine-wide, one pipe for every session. **[F]** |
| `src/ipc.rs:36`, `:47-70` | `REPLY_TIMEOUT = 5 s`; `RequestError`/`daemon_running()` distinguish "not running" from "refuses this console". **[F]** |
| `src/core/app.rs:340-360` | The fatal pipe error text names "another signed-in user (one pipe serves every session until roadmap item 4.1)". **[F]** |
| `book/src/audit.md:169` / `:25` | KS-02: "The default pipe DACL locks out a non-elevated `swch`" - status "Fixed (`a1b5a27`)". **[F]** |
| `book/src/audit.md:586` | KS-26: read-only pipe connections park worker threads - open, unchanged by the deployment. **[F]** |
| `book/src/audit.md:686` | KS-37: the `exit` reply races process teardown - unchanged. **[F]** |
| `book/src/audit.md:710` | KS-40: the global pipe name collides across sessions - open, unchanged. **[F]** |
| `book/src/architecture.md:612` | The pipe paragraph: "A non-elevated `swch` can therefore reach an elevated daemon. Every interactive user of the machine can, too ... until roadmap item 4.1 gives each session its own pipe". **[F]** |

**[I]** The DACL ACEs do not need to change - the SDDL is explicit and protected, so the pipe no longer depends on
the creator's token. Two things do change:

1. The **owner** of the pipe becomes the signed-in user instead of "Administrators" (the SDDL has no `O:`
   part, `ipc_server.rs:62-66`). The ACEs are unchanged, so the *access* decisions are unchanged; the owner
   entry is what a user can later change the DACL with.
2. The `(A;;GRGW;;;IU)` ACE means **every** interactive user of the machine can already drive the daemon
   (`ipc_server.rs:74-80`, `architecture.md:612`, `README.md:831-837`). Under uiAccess this stops being a
   "medium client talking to an elevated daemon" curiosity and becomes the normal case: any other signed-in
   user can switch remapping, stop the daemon, or squat the pipe name. **KS-40 and roadmap item 4.1 get more
   important, not less.** The mitigation is unchanged (4.1 puts the session id in the pipe name).

### 1.5 The config location next to the executable

| Site | Fact |
|---|---|
| `src/config/loader.rs:100-111` | `default_config_path()`: `current_exe()` -> parent -> `join("config.ron")`. **[F]** |
| `src/config/loader.rs:113-124` | `enum ConfigPath { CommandLine(PathBuf), BesideExe(PathBuf) }`. **[F]** |
| `src/config/loader.rs:126-137` | `from_arg`: the first positional CLI argument (made absolute) wins; otherwise `BesideExe`. **[F]** |
| `src/config/loader.rs:159-179` | `load()`: a missing **BesideExe** config is **written** from the bundled template (`:162-166` -> `write_default`, `:449`); a missing **command-line** path is `ConfigError::Missing` and nothing is created (KS-23). **[F]** |
| `src/main.rs:73-84` | The daemon's documented resolution order: (1) the first positional CLI argument; (2) `<exe_dir>config.ron`, written from the template if missing. **[F]** |
| `src/hook/config_watcher.rs` | The watcher watches the resolved path (`src/main.rs:80`, `with_config_watcher(config.into_path())`). **[F]** |
| `book/src/roadmap.md:823-831` | Item 4.4 "Config location": "A `config.ron` or a `portable` marker file next to the executable selects portable mode. Otherwise the config is `%APPDATA%key-switch-rsconfig.ron`." Why: "Under Program Files the elevated daemon creates the file, and a normal editor cannot save it." Acceptance: "After installation into Program Files, an edit saved from a normal Notepad takes effect." **[F]** |
| `book/src/build-and-run.md:312` | "Config write access is admin access ... Install into a folder only administrators can write, such as `C:Program Fileskey-switch-rs`, and accept that editing the config then needs an elevated editor." **[F]** |
| `book/src/config/structure.md:26` | "A daemon started this way therefore always uses `<exe folder>config.ron`." **[F]** |

**[I]** This is the **blocking** item. Under Program Files with a medium daemon there are two separate
failures, and item 4.4 only names one of them:

- (a) **First run**: `loader.rs:162-166` writes the template into the exe directory. A medium daemon cannot
  write there, so the first start fails with a config I/O error before the daemon ever installs a hook. Item
  4.4's non-portable branch (`%APPDATA%key-switch-rsconfig.ron`) is user-writable, so it fixes this too;
  the "portable marker" branch keeps the exe dir, which is then the user's responsibility.
- (b) **Editing**: a normal editor cannot save into Program Files. Item 4.4's acceptance covers this.

**[I]** Under uiAccess the second half of the old design rationale inverts. Today the daemon is elevated and
the config sits next to it, so whoever can write the config gets code that runs as administrator without a
UAC prompt (`build-and-run.md:312`, `book/src/gaps.md:202-205`). Under uiAccess the config is read by a
medium process - but a **uiAccess** process, which can still reach elevated windows. So the trust boundary does
not disappear, it changes shape: whoever can write `config.ron` can drive a program that can type into
elevated windows. The launch lane's spec item 6 already asks for exactly this wording
(`docs/ks-orch/p3-3.3-launch-de-elevate/spec.md`, item 6, "the trust boundary").

### 1.6 The log folder

| Site | Fact |
|---|---|
| `src/system/known_folder.rs:15-30` | `local_app_data()` = `SHGetKnownFolderPath(FOLDERID_LocalAppData, KF_FLAG_DEFAULT, None)` - the folder of the account the **process** runs as, taken from the shell "rather than the environment, which whoever started the elevated daemon may have changed or left without it". **[F]** |
| `src/logging/mod.rs:37`, `:184-186` | `LOG_DIR_NAME = "key-switch-rs"`; `log_dir(local_app_data)` = `<local_app_data>key-switch-rs`. **[F]** |
| `src/main.rs:91-109` | `attach_log_file()`, called from `run()` **after** the single-instance guard, so a refused second start never touches the running daemon's log (KS-20). **[F]** |
| `book/src/build-and-run.md:168` | "The folder is the one of the account the daemon runs as: with UAC consent on your own account, your own `%LOCALAPPDATA%`." **[F]** |
| `book/src/gaps.md:235` | The log-folder hardening follow-up: the elevated daemon creates and renames files in a folder the same user can write at medium integrity, so other code of that user can plant a junction. "Microsoft does not treat UAC as a security boundary." **[F]** |

**[I]** `%LOCALAPPDATA%` is user-writable at medium integrity, so a uiAccess daemon writes its log there
without a problem. The junction/redirect hardening follow-up (`gaps.md:235`) stays valid - the risk is
unchanged - but its framing changes from "an elevated daemon writes into a user-writable folder" to "a
uiAccess daemon writes into a user-writable folder". Item 4.2's `last-good.ron` also lands in this folder.

### 1.7 The registry reads

| Site | Fact |
|---|---|
| `src/system/registry.rs:30-60` | `get_registry_location`: the hotkey locations are under `HKEY_CURRENT_USER` (`:34`, `:42`, `:49`). **[F]** |
| `src/system/registry.rs:66-79`, `:146-165` | `get_system_hotkey` -> `open_key` -> `RegOpenKeyExW` on that location. **[F]** |
| `src/system/registry.rs:20-24` | `Disabled` ("3" / "Not assigned") means no auto-blocker; the fallback Alt+Shift is deliberately absent (KS-17). **[F]** |
| `book/src/gaps.md:132` | "The values are read from `HKCU` of the account the daemon runs as. A daemon elevated with another administrator account's credentials reads that account's setting, not the signed-in user's." **[F]** |

**[I]** Under uiAccess the daemon runs as the signed-in user, so HKCU is the user's own hive and the second
half of that gap disappears for the normal case. The first half ("the account the daemon runs as") stays true
as a statement, but under uiAccess the account *is* the interactive user.

### 1.8 The foreground cache's process queries

| Site | Fact |
|---|---|
| `src/platform/foreground.rs:184-196` | `process_image_name(pid)`: `OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid)` then `QueryFullProcessImageNameW` with `PROCESS_NAME_NATIVE`. The comment at `:185-187`: "QueryFullProcessImageNameW needs only PROCESS_QUERY_LIMITED_INFORMATION, which Windows also grants against elevated and protected processes. Reading the module list needs PROCESS_VM_READ on top, so it failed on this handle for every process (KS-03)." **[F]** |
| `src/platform/foreground.rs:157-160` | `read_title()` returns `None` for the daemon's own window. **[F]** |
| `src/platform/foreground.rs:29` | The windows feature `Win32_System_SystemInformation` covers `PROCESS_NAME_NATIVE`. **[F]** |

**[I]** The `when:` conditions keep working: the executable name is already read from a medium-integrity
process against an elevated foreground, and the title is read live. No change needed here. What changes is the
*reason* the daemon was elevated: today elevation is what makes the hook see elevated windows, not the process
query.

### 1.9 `Launch` / `OpenUrl` (KS-09, KS-34)

| Site | Fact |
|---|---|
| `src/core/windows_actions.rs:352-366` | `launch_process`: `std::process::Command::new(exe).args(args).spawn()`; the comment at `:353-357` says the child "attaches to our console if it's a CLI tool". **[F]** |
| `src/core/windows_actions.rs:368-390` | `shell_open`: `ShellExecuteW(None, "open", target, None, None, SW_SHOWNORMAL)`; a return value of 32 or less is an error code. **[F]** |
| `book/src/audit.md:32`, `:331` | KS-09 "Launched programs inherit the elevated token and console" - status "Open: item 3.3". **[F]** |
| `book/src/audit.md:662` | KS-34 "`Launch` is not detached from the daemon's console". **[F]** |
| `book/src/config/known-issues.md:76` | Known issue 32: "`Launch` processes and `OpenUrl` handlers inherit the daemon's administrator rights without a UAC prompt" - Open, cites KS-09. **[F]** |
| `book/src/roadmap.md:733-741` | Item 3.3: the Explorer route (`IShellWindows` -> `IShellDispatch2::ShellExecute`), new `cwd:` and `elevated: true`, "If Explorer is not running, the action is refused and logged". Acceptance: "`Launch(exe: "cmd.exe", args: ["/k", "whoami /groups"])` reports `Medium Mandatory Level`. A browser started by `OpenUrl` is not elevated; with `elevated: true` it is." **[F]** |
| `book/src/roadmap.md:908` | Syntax plan: `Launch(exe: ..., args: [...], cwd: "...", elevated: true)`; `elevated: false` by default, "which is breaking". **[F]** |
| `book/src/roadmap.md:973` | "Nothing runs silently as administrator when Explorer is unavailable." **[F]** |
| `book/src/roadmap.md:422` | The known-issue list entry: "`Launch` starts programs as administrator (3.3; KS-09)". **[F]** |
| `CLAUDE.md:213-215` | The owner's answer of 2026-10-25: `uiAccess="true"` deployment; "`Launch(elevated: true)` shows a UAC prompt (`runas`); only `Launch` has `elevated:`; without `cwd:` a program starts in the user's profile folder". **[F]** |
| `docs/HANDOFF.md:187` | The same answers as relayed to the plan (Q5, Q6, Q7). **[F]** |
| `src/config/default_config.ron:97-98` | The template's comment: "Launch( - spawn a process. Until roadmap item 3.3 it gets the daemon's administrator rights and, ...". **[F]** |
| `README.md:376` | The action table: "Until roadmap item 3.3 the program gets the daemon's administrator rights (release build) and, for a console program, its console (KS-09, KS-34)." **[F]** |

**[I] KS-09 is solved *partly* by the deployment itself, and the split matters:**

- *Solved by the deployment*: "children inherit the **administrator token**". The daemon is medium, so a plain
  `Launch` child is medium. No code change is needed for that half.
- *Not solved by the deployment*: KS-34's **console** half (the child still attaches to the daemon's console),
  and the **elevated: true** path (still needs a UAC prompt, so still needs a `runas` route from a medium
  process - `ShellExecuteEx`, not `CreateProcess`).
- *New*: a uiAccess parent's child inherits the **uiAccess flag**, which is a privilege in its own right. If
  that is true (it is research question 3 of the stopped workflow, and it is **not** established here - see
  section 7), then a program started from `config.ron` can still reach elevated windows, and the trust
  boundary of section 1.5 stands.

**[I] Item 3.3's acceptance needs re-writing, not deleting.** "Launch reports Medium Mandatory Level" becomes
true *before* the lane (the daemon is medium), so it no longer witnesses anything. The lane's own acceptance
must move to: the child's integrity level equals the daemon's, the console is separate, `cwd:` is honoured,
`elevated: true` prompts and yields a high-integrity child, and Explorer-unavailable is refused.

### 1.10 The watchdog's raw input

| Site | Fact |
|---|---|
| `src/hook/installer.rs:45-50` | The `Installer` trait: `register_raw_keyboard(sink: HWND)` / `unregister_raw_keyboard()`. **[F]** |
| `src/hook/installer.rs:130-142` | `RegisterRawInputDevices` with `RIDEV_INPUTSINK`, `hwndTarget: sink`, `usUsagePage = GENERIC_DESKTOP (0x01)`, `usUsage = KEYBOARD (0x06)`. **[F]** |
| `src/hook/installer.rs:144-157` | Removal with `RIDEV_REMOVE` and a null target. **[F]** |
| `src/hook/installer.rs:1-10` | The installer is the only place that touches the hooks and the raw input sink; "the daemon's is ...", "the hook watchdog registers its raw input sink through one". **[F]** |
| `src/hook/watchdog/mod.rs:10-12` | "The `hook-watchdog` thread registers a message-only window for the raw input ... `WM_INPUT` per key event, whatever window has the foreground." **[F]** |
| `src/hook/watchdog/mod.rs:51-53` | "Only one window per raw input device class may be registered to receive raw input within a process": the keyboard's belongs to the watchdog's window. **[F]** |
| `src/hook/watchdog/mod.rs:555-562` | `struct SinkWindow(HWND)` - a message-only window created on the watchdog thread. **[F]** |
| `book/src/config/known-issues.md:153` | Known issue 85: "A daemon that is **not elevated**, while the user types only in an elevated window, may see those keys in raw input but not in its hook (UIPI), and may then reinstall its hook after 1, 2, 4 ... up to 64 s of such typing." **[F]** |

**[I]** No code change is needed in the watchdog. The raw-input registration is per-process and does not depend
on the process's integrity level; the issue-85 premise (raw input arrives, the hook does not) is exactly what
uiAccess removes for the *hook* side. The watchdog's job (detect a hook Windows removed, reinstall it) is
unchanged.

### 1.11 The control window

| Site | Fact |
|---|---|
| `src/hook/control_window.rs:6-8` | The window exists for the session notifications of this session (`WTSRegisterSessionNotification`). **[F]** |
| `src/hook/control_window.rs:15-16` | It is deliberately **not** a message-only window (`HWND_MESSAGE`), which does not receive broadcast session notifications. **[F]** |
| `src/hook/control_window.rs:169` | `WTSRegisterSessionNotification(hwnd, NOTIFY_FOR_THIS_SESSION)`. **[F]** |
| `src/hook/control_window.rs:201-208` | `session_signal(wparam)`: `WTS_SESSION_LOCK` -> `SessionLocked`, `WTS_SESSION_UNLOCK` -> `SessionUnlocked`. **[F]** |
| `src/hook/control_window.rs:233-250` | The window procedure notes the signal and answers the session end. **[F]** |
| `book/src/build-and-run.md:151` | The log lines for "a lock, the Ctrl+Alt+Del screen or a UAC prompt on the secure desktop". **[F]** |
| `book/src/config/known-issues.md:147` | Known issue 79: a UAC prompt counts as input leaving only while "Switch to the secure desktop when prompting for elevation" is on (the default). **[F]** |

**[I]** No change is needed. Session notifications are available to a normal process in its own session. What
changes is the *frequency* of UAC prompts: today the daemon itself triggers one on every launch; under uiAccess
it does not - but `Launch(elevated: true)` still does, and the user still does.

### 1.12 The documentation surface

Every site below says "elevated", "administrator", "UAC", "uiAccess" or "Program Files" and is affected.

**Book - `book/src/architecture.md`**

| Line | Content |
|---|---|
| `:3` | "The key-switch-rs daemon is a single console process, **elevated in release builds**." **[F]** |
| `:612` | The pipe DACL paragraph ("A non-elevated `swch` can therefore reach an elevated daemon"). **[F]** |
| `:614-616` | The section heading "**Elevation and integrity levels**" and the `build.rs` description, including the exact `/MANIFESTUAC` string. **[F]** |
| `:618` | "Elevation does not cover the Secure Desktop ... and a medium-integrity daemon does not see keys sent to elevated windows." **[F]** |
| `:627-631` | The three costs of running elevated: children inherit the admin token and console; the pipe must admit medium clients; "In debug builds both binaries run at the same level, which hides elevation problems during development." **[F]** |

**Book - `book/src/audit.md`**: `:25` (KS-02 status), `:32` (KS-09 status "Open: item 3.3"),
`:63` ("`Launch`/`OpenUrl` start their children directly from the **elevated daemon**"),
`:169`, `:331`, `:586`, `:662`, `:686`, `:710` (the KS headings). **[F]**
Per `CLAUDE.md:233`, only the **status lines** may be updated, never the findings.

**Book - `book/src/gaps.md`**: `:132` (the HKCU account), `:202-205` (four drift rows: KS-09/KS-34;
"Elevation lets the hook observe the UAC consent UI"; "UAC is accepted once"; "`swch` runs as a normal user"),
`:215` (the `app.manifest` row), `:235` (log folder hardening), `:237` (tray/background mode),
`:238` (autostart), `:240` (release packaging: "The signed install under Program Files that `uiAccess`
requires does not exist"), `:302` (the **"`uiAccess` deployment"** row: "`build.rs:23` hard-codes
`uiAccess='false'`, and no signing or installer exists"), `:304`, `:307` (the debug-build note). **[F]**

**Book - `book/src/roadmap.md`**: `:42` (RC6), `:57`, `:99`, `:129`, `:177`, `:196-197`, `:207`,
`:377`, `:407-408`, `:422`, `:526`, `:543`, `:622`, `:654`, `:662`, `:669`,
`:672`, `:674`, `:683`, `:690`, `:705`, `:894`, `:908`,
`:973`, `:980`. **[F]**

**Book - `book/src/config/known-issues.md`**: rows 32 (`:76`), 63 (`:131`), 78 (`:146`), 79 (`:147`),
85 (`:153`), 88 (`:156`), 103 (`:171`). **[F]**

**Book - `book/src/build-and-run.md`**: `:13`, `:31-32`, `:37-56`, `:63`, `:86`, `:121`, `:151`,
`:168`, `:205`, `:212`, `:247`, `:262`, `:292`, `:295-314` ("## UAC and integrity levels"),
`:316-346` ("## Autostart with a Scheduled Task"), `:416`, `:434`, `:436`, `:506`, `:530`. **[F]**

**`README.md`**: `:21`, `:158`, `:172`, `:180`, `:376`, `:650`, `:765-768`, `:780-781`,
`:789-797`, `:803`, `:814`, `:831-853`, `:860`, `:923-927`, `:956`, `:977`,
`:984-1008`, `:1022`, `:1039-1041` ("For a fully unattended/no-UAC-prompt setup, the alternative is `uiAccess="true"`
... but that requires a binary signed with a trusted code-signing certificate and installed under
`C:Program Files`"). **[F]**

**`CHANGELOG.md`**: `:21`, `:26` (the Unreleased CI bullet names the `requireAdministrator` check),
`:146-172`, `:221`, `:685`, `:782`, `:1012-1016`, `:1057-1079`, `:1130`. **[F]**
**Only the `## [Unreleased]` section may be edited** (`CLAUDE.md:243-246`); the historical entries stay as
they are.

**`src/config/default_config.ron`**: `:97-98` (the "Until roadmap item 3.3 it gets the daemon's administrator
rights" comment), `:173`, `:276-279`. **[F]**

**Source comments that mention elevation**: `src/hook/debug_hold.rs:9` ("the release build, the elevated
daemon"), `src/hook/keyboard_hook_callback.rs:1702` ("so a release build, the elevated ..."),
`src/core/app.rs:353`, `src/hook/ipc_server.rs:59`, `:72`, `:75`, `src/system/single_instance.rs:111-112`,
`:187`, `src/system/known_folder.rs:15-17`, `src/bin/swch.rs:7`, `:61`, `:74`, `:105-107`, `:135`. **[F]**

**Agent role files** (nine of them, `.claude/agents/*.md`): `architect.md:37`, `:78`, `:180`;
`architecture-critic.md:3`, `:63`, `:173`; `code-reviewer.md:25`, `:85`; `developer.md:32`;
`doc-writer.md:45`; `project-analyst.md:48`; `researcher.md:39`, `:91`, `:106`; `results-analyst.md:24`,
`:37`; `tester.md:42`. All say "the release daemon runs elevated" / "`build.rs` embeds a
`requireAdministrator` manifest". These drive every reviewer's checklist, so they must be updated **before**
the deployment lanes, or every reviewer will flag the new code against a stale premise. **[F]**

---

## 2. What breaks or changes for the owner's daily use

### 2.1 Where the executables must live

**[F]** The uiAccess requirement (a signed binary in a secure location) means **`C:Program Fileskey-switch-rs`**
for the installed copy. The book already names that folder as the recommendation
(`book/src/build-and-run.md:312`, `:323`). **[F]** `swch open` looks for the daemon *next to `swch.exe`
(`src/bin/swch.rs:97-102`), so both binaries go into that folder together. **[I]** The *development* copies
stay where they are (`target/release`); only the installed copy is signed and protected.

### 2.2 How a release build is produced, signed and installed

**[F]** Today: `cargo build --release --locked` on `x86_64-pc-windows-msvc` produces the daemon with the
`requireAdministrator` manifest (`build.rs:27`, `:34`); the MSVC linker embeds it (`build.rs:32`).

**[I]** Under uiAccess the *build* changes by exactly one token (`build.rs:34`:
`level='asInvoker' uiAccess='true'`), but the **pipeline gains a step**: the built binary must be
Authenticode-signed before it is useful, and the signature must be verifiable on the target machine. The
signing is a separate tool step (`signtool`), not a cargo step, because the certificate lives on the owner's
machine and in the owner's certificate store. **[U]** Whether `level='asInvoker'` is the right `level`
together with `uiAccess='true'`, and whether the linker-generated manifest is sufficient or `app.manifest`
must be passed via `/MANIFESTINPUT` (which would also ship its `supportedOS` block, `app.manifest:28-35`),
is a research question - see section 7.

**[F]** The install itself is an administrator action: copying into `C:Program Files` and setting the
ACL so the user's account cannot write the executable. Only the owner can do this.

### 2.3 How `config.ron` is found and edited

**[F]** Today: `<exe_dir>config.ron`, created from the bundled template on first run
(`src/config/loader.rs:100-111`, `:159-179`, `:449`; `src/main.rs:73-84`).

**[I]** Under a Program Files install this breaks twice (see 1.5): the template write fails, and a normal
editor cannot save. **Roadmap item 4.4 is therefore blocking**, not merely desirable. Its design
(`book/src/roadmap.md:823-831`) already fits: a `portable` marker file next to the executable selects the
exe directory (for a portable install on a USB stick), otherwise the config is
`%APPDATA%key-switch-rsconfig.ron`, which is writable and editable by a normal editor. **[I]** Item 4.4's
`Files` list (`roadmap.md:829`) names `src/config/loader.rs` and `src/main.rs`; the watcher already
follows the resolved path (`src/main.rs:80`), so `src/hook/config_watcher.rs` needs no change.

### 2.4 Autostart (roadmap item 4.5)

**[F]** Item 4.5 (`book/src/roadmap.md:833-841`): `swch autostart enable|disable|status` manages a Task
Scheduler task created from XML with `RunLevel=HighestAvailable`, `LogonType=InteractiveToken`,
`ExecutionTimeLimit=PT0S`, `DisallowStartIfOnBatteries=false`, `StopIfGoingOnBatteries=false`,
`MultipleInstancesPolicy=IgnoreNew`, `Priority=4`; "`swch` creates it by running
`key-switch-rs.exe --autostart enable` through `runas`, so the user sees one UAC prompt." Acceptance: "After
signing in again, the daemon runs with no UAC prompt and no window. If the executable has moved, `status`
warns." **[F]** `book/src/build-and-run.md:316-346` documents the manual route today; `:324` notes "creating a
`HIGHEST` task needs administrator rights". **[F]** `book/src/gaps.md:238` records that no code does this yet.

**[I]** Two things change in item 4.5 under uiAccess:

1. `RunLevel=HighestAvailable` exists because the daemon needed administrator rights for the hook. It is no
   longer needed for that. **[U]** Whether the task can then be created by a *non-elevated* `swch` without a
   UAC prompt is a Windows/Task-Scheduler question (creating a task in the user's own folder), not a code
   question - see section 7. If it cannot, the `runas` route in item 4.5 stays and the owner still sees one
   prompt at *setup* time, which is the correct place for it.
2. The acceptance "no UAC prompt and no window" splits in two: "no UAC prompt" comes from uiAccess, "no
   window" comes from roadmap item 4.2 (background mode). **4.2 becomes a prerequisite of 4.5's acceptance.**

### 2.5 The console window (roadmap item 4.2)

**[F]** Item 4.2 (`book/src/roadmap.md:801-812`): `#![windows_subsystem = "windows"]` plus a `--console`
flag; fatal errors go to the log and to a `MessageBoxW` instead of "Press Enter to exit"
(`src/main.rs:47-63`, the prompt at `:58`); an argument starting with `-` is not taken as a config path; a
broken config at startup falls back to `%LOCALAPPDATA%key-switch-rslast-good.ron`. Acceptance: "`swch
open` shows no console. With a syntax error in the config, the daemon still starts, and `status` shows the
error and that the bindings came from `last-good`." **[F]** Today the binary is console-subsystem
(`book/src/gaps.md:237`: "no `windows_subsystem` attribute in `src/main.rs`"), the startup banner uses
`println!` (`src/core/app.rs:142-156`), and `swch open` starts it with `SW_SHOWNORMAL`
(`src/bin/swch.rs:129`), so a console window always appears.

**[I]** Item 4.2 is not blocked by uiAccess, but it becomes *expected* rather than optional: a uiAccess daemon
is a background service by nature (no console, no UAC prompt). Two couplings to note:

- The banner uses `println!`, and `CLAUDE.md:196-198` allows the print macros **only** in
  `core/app.rs` `print_welcome` and under `src/bin`. In a GUI-subsystem binary `println!` has nowhere to
  go, so the banner must move to the log or to a `MessageBoxW` - that is item 4.2's work, not a new one.
- `src/main.rs:58`'s "Press Enter to exit..." prompt is exactly what item 4.2 replaces with a `MessageBoxW`.

### 2.6 What a debug build does

**[F]** A debug build embeds no manifest (`build.rs:27` requires `profile == "release"`; test
`build.rs:101-108`), so it runs at the caller's level (`book/src/build-and-run.md:49`), and `swch open`
still uses `runas` for it (`book/src/build-and-run.md:292`). `book/src/gaps.md:307` tells the reader to
"Test elevated-window behaviour with a release build".

**[I]** Under uiAccess this is the sharpest loss:

- A debug build **cannot** be a uiAccess binary (it is unsigned and lives in `target/debug`), so the
  developer's loop keeps the current behaviour: a medium daemon that does not see elevated windows. The
  `runas` verb in `swch open` must go, so the debug daemon loses the accidental elevation it has today.
- The **only** way to test the elevated-window behaviour becomes the signed Program Files install, which is
  an owner-only manual check. The developer loses a quick check that exists today.
- The mitigation already in the tree: the engine is pure and its scenario tests cover the decision logic
  (`src/engine`, `#![forbid(unsafe_code)]`), so the *logic* stays testable; only the Win32 integration is
  no longer developer-testable. **[F]** The hot path does not change, so the bench rows stay comparable.

---

## 3. Roadmap items that change

### 3.1 Item 3.3 - `Launch` and `OpenUrl` without elevation (`book/src/roadmap.md:733-741`)

**Status: stays, but is rewritten.** The Explorer route (`IShellDispatch2::ShellExecute`) is still the right
way to get a *medium* child with the shell's environment; the daemon is medium from now on, so the route no
longer has to *strip* an admin token - it has to *avoid* one. The lane's own spec
(`docs/ks-orch/p3-3.3-launch-de-elevate/spec.md`) already assumes the current (elevated) baseline and says
"One route for elevated and non-elevated daemons, so the debug build exercises it (scope T5)". **[I]** Under
uiAccess "non-elevated" becomes *the* case, so the fork T5 collapses to one case and the lane gets simpler in
that respect. Changes the lane needs:

- **Acceptance rewritten**: "reports Medium Mandatory Level" is true by default now. New witnesses: the child
  inherits **no** console, the child inherits the daemon's **uiAccess** flag (or does not - see section 7),
  `cwd:` is honoured, `elevated: true` prompts and yields a high-integrity child, Explorer-unavailable is
  refused with one `[ERROR]` line.
- **elevated: true mechanism**: the owner's answer (`CLAUDE.md:214`) is a UAC prompt, i.e. the `runas`
  verb. From a medium process that means `ShellExecuteEx` with `runas`, not `CreateProcess` with a token.
  The spec's item 3 currently says "If Q5 keeps a direct elevated spawn, it uses `CREATE_NEW_CONSOLE`" - that
  is now the wrong shape.
- **`OpenUrl` keeps no `elevated:`** (`CLAUDE.md:214`, `docs/HANDOFF.md:187`), so `OpenUrl` starts its
  handler through the shell, medium, with the uiAccess flag if the daemon has it.
- **Trust-boundary wording** (spec item 6): the risk narrows but does not close, because whoever can write
  `config.ron` still reaches elevated code through `elevated: true` and through `Sequence` input typed
  into elevated windows. **Under uiAccess this is more true, not less**, because the daemon itself can now type
  into elevated windows.
- **Scope-report drift**: `docs/ks-orch/phase-3/scope/3.3-launch.md`'s line references are stale (they are at
  `252daef`; the tree is at `7b107c0`) - e.g. `launch_process` moved from `:312-326` to `src/core/windows_actions.rs:352-366`.
  The spec must be re-located before it is cut.

### 3.2 Item 4.1 - IPC hardening (`book/src/roadmap.md:789-799`)

**Status: unchanged in scope, higher in priority.** Its acceptance already says "`tests/ipc_roundtrip.rs`
(`on`, `off`, `on`, `status`, `exit`) passes in CI **without elevation**" (`:797`) - that becomes the
production case. **[I]** The pipe's owner changes from "Administrators" to the user (section 1.4), the
`(A;;GRGW;;;IU)` ACE still lets every interactive user drive the daemon, and KS-40's machine-wide pipe name
(`src/ipc.rs:34`) means one daemon on the machine owns the pipe. 4.1 (session id in the pipe name, a thread
per connection with a deadline, the `exit` reply before `WM_QUIT`) is what makes the deployment acceptable
with more than one signed-in user. It can stay in Phase 4 **only if** the owner does not use fast user
switching or Remote Desktop.

### 3.3 Item 4.2 - Background mode (`book/src/roadmap.md:801-812`)

**Status: pull forward.** See section 2.5. It is what makes 4.5's "no window" acceptance true, and a uiAccess daemon
without it is a background service with a console window attached to the taskbar.

### 3.4 Item 4.4 - Config location (`book/src/roadmap.md:823-831`)

**Status: pull forward - blocking.** See section 2.3. Without it, a Program Files install cannot start the daemon at
all (the template write fails).

### 3.5 Item 4.5 - `swch autostart` (`book/src/roadmap.md:833-841`)

**Status: pull forward, and its "What" changes.** See section 2.4. `RunLevel=HighestAvailable` and the `runas`
route lose their reason. **[U]** Whether the task can be created without administrator rights is unresolved
(section 7).

### 3.6 The release pipeline and the code-signing row ("Project infrastructure")

| Row | Line | Status |
|---|---|---|
| "VERSIONINFO through `embed-resource`, the git hash from `build.rs` ... **Either embed `app.manifest` through `/MANIFESTINPUT` or delete it**" | `book/src/roadmap.md:891` | **Now has a stake.** The manifest that ships must carry the uiAccess request and (if `app.manifest` is embedded) its `supportedOS` block; `app.manifest:22-25` currently says `level="requireAdministrator" uiAccess="false"` and would have to change. **[F]** |
| "Release on a `v*` tag: check the tag against `Cargo.toml`; a zip with both executables, `config.example.ron`, README, LICENSE and CHANGELOG; `SHA256SUMS.txt`; release notes from the CHANGELOG | After 4.4 | M | On a clean Windows 11 (Windows Sandbox), CapsLock switches the language" | `book/src/roadmap.md:892` | **Ordering holds** ("After 4.4"), but the release artefact now needs signing, and the Windows Sandbox acceptance needs a way to install a signed binary (the certificate must be trusted inside the sandbox too). **[I]** |
| "Code signing, winget, Scoop | **The owner decides** | L | SmartScreen does not warn" | `book/src/roadmap.md:894` | **No longer "the owner decides" - it is a deployment prerequisite.** But its *acceptance* ("SmartScreen does not warn") is **not** met by a self-signed certificate: SmartScreen reputation comes from a certificate from a trusted CA (or a cloud signing service), not from a locally trusted one. **[I]** The row must be split into two: "signing for uiAccess" (mandatory; a self-signed certificate imported into the machine's Trusted Root store may suffice - **[U]**) and "SmartScreen reputation / distribution" (needs a commercial OV certificate or a cloud signing service; the owner decides). **[F]** `book/src/gaps.md:240` records the same gap: "No releases, tags, installer, archive or code signing ... The signed install under Program Files that `uiAccess` requires does not exist." |
| "Everything else in the table (CI, LICENSE, CHANGELOG, logging, config reference)" | `book/src/roadmap.md:886-893` | Unchanged, except the CHANGELOG's Unreleased CI bullet (`CHANGELOG.md:21`, `:26`) names the `requireAdministrator` CI check, which changes. **[F]** |

### 3.7 Open question 3 (`book/src/roadmap.md:980`)

**[F]** "**Deployment with `uiAccess="true"`** ... A signed executable under Program Files runs without
administrator rights and still sees input in elevated windows. 3.3 and the UAC prompt at autostart then
become almost unnecessary, but a code-signing certificate is required. **Decide before 3.3 and 4.5.**"

**Status: decided** (owner, 2026-10-25; `CLAUDE.md:213-215`, `docs/HANDOFF.md:186`: Q4 "**move to uiAccess**
(against the recommendation to keep `requireAdministrator`)"). The question text must be marked decided and
its "Decide before 3.3 and 4.5" is now binding. **[I]** The reading of "3.3 and the UAC prompt at autostart
then become almost unnecessary" is confirmed by the code: item 3.3's *purpose* (children must not be elevated)
is largely solved by the deployment, and the UAC prompt at autostart disappears if the task runs unelevated.
The **new** prerequisite the question did not mention is the *config location* (item 4.4).

### 3.8 Other affected roadmap lines

- `book/src/roadmap.md:845` (item 4.6 tray): "Open config.ron (through 3.3, so without elevation)" - the
  qualifier becomes unnecessary; the tray opens the user's editor on the user's config. **[F]**
- `book/src/roadmap.md:973`: "Nothing runs silently as administrator when Explorer is unavailable." Under
  uiAccess the refusal in item 3.3 protects against a *silent* start at an unintended level; the `elevated:
  true` route must be stated separately because it does not need Explorer. **[I]**
- `book/src/roadmap.md:422`: the known-issue line "`Launch` starts programs as administrator (3.3; KS-09)".
  **[F]**
- `book/src/roadmap.md:526`, `:543`: "In an elevated daemon, `foreground_changed` no longer clears every
  blocked bit" / "The bullet ... holds for every daemon". These already generalise; under uiAccess the first
  sentence loses its premise. **[F]**
- `book/src/roadmap.md:196-197`, `:207`, `:377`, `:407-408`, `:622`, `:654`, `:662`, `:669`,
`:672`, `:674`, `:683`, `:690`: the manual-check tables, many of which say "the daemon elevated" or
  "release daemon started with `swch open`". Their *preconditions* change (the daemon is now medium and
  uiAccess), so the rows that test elevated-window behaviour must be re-worded to say "the signed Program
  Files install". **[F]**

---

## 4. Proposal: the deployment lane(s)

Six work items. **L1-L5 are code lanes; L6 is the owner-only deployment.** The split matters because L1's
acceptance includes a check that can only be made by the owner with a signed binary.

### L1 - `p3-deploy-manifest` (branch `feat/uiaccess-manifest`): the manifest and everything the manifest implies

**Touch set**: `build.rs` (`:34` and its tests at `:78-108`), `app.manifest` (`:9-25`) or its deletion,
`Cargo.toml` (the comment at `:19-30`), `.github/workflows/ci.yml` (`:42-52`, `:88-97`),
`src/bin/swch.rs` (`:7`, `:61`, `:105-137` - drop the `runas` verb), `src/config/default_config.ron`
(`:97-98`), the nine `.claude/agents/*.md` role files, `README.md`, `CHANGELOG.md`, the book pages of
section 1.12.

**Acceptance (automated)**:

1. `build.rs`: the release+msvc link args are exactly `['/MANIFEST:EMBED',
   "/MANIFESTUAC:level='asInvoker' uiAccess='true'"]`, still scoped with
   `cargo:rustc-link-arg-bin=key-switch-rs` (the daemon binary only).
2. The debug profile still embeds nothing and warns about nothing (the current test at `build.rs:101-108`
   stays green unchanged).
3. The GNU profile still warns, with the warning re-worded to name the uiAccess requirement rather than
   "administrator rights".
4. A scan test that no file under `src/` (outside `src/bin`) contains the `runas` verb, so `swch open`
   cannot force elevation. (`src/bin/swch.rs:119` today.)
5. A scan test that the repo's `app.manifest` and the linker's `/MANIFESTUAC` agree about `uiAccess` if
   `app.manifest` is kept, or that `app.manifest` does not exist if it is deleted.
6. CI: the manifest check becomes "the release `key-switch-rs.exe` embeds the uiAccess manifest and
   `swch.exe` does not", replacing `.github/workflows/ci.yml:42-52`.

**Acceptance (manual, owner only)**: the signed `key-switch-rs.exe` in `C:Program Fileskey-switch-rs`
starts **without a UAC prompt**, and the hook sees keys typed into an elevated window (Task Manager). The
agents can prepare the commands and check the log; only the owner can sign, install and start it.

**Dependency**: the *code* can land without the certificate; the *manual* acceptance cannot be met without it.
**[I]** Recommend merging L1 on the code acceptance and running the manual check against the signed branch
build, so the lane is not blocked on the owner's schedule.

### L2 - `p3-3.4-config-location` (branch `feat/config-location`): roadmap item 4.4, pulled forward

**Touch set**: `src/config/loader.rs` (`:100-111`, `:113-137`, `:159-179`, `:449`),
`src/main.rs` (`:73-84`), `src/hook/config_watcher.rs` (no change expected - it follows the resolved
path), `README.md`, the book.

**Acceptance (automated)**:

1. A `portable` marker file next to the executable selects `BesideExe`; without it the path is
   `%APPDATA%key-switch-rsconfig.ron`.
2. The template write succeeds on the non-portable path (a writable folder) and is **not** attempted on the
   Program Files path.
3. The existing KS-23 behaviour stays: a missing *command-line* path is an error and nothing is created.
4. The existing KS-21 behaviour stays: a relative argument is made absolute once, at startup, and the startup
   load, the console and the watcher all use the same path.
5. The hot reload still works on the new path (the watcher test of the config-watcher suite stays green).

**Acceptance (manual, owner)**: roadmap 4.4's own line - "After installation into Program Files, an edit
saved from a normal Notepad takes effect."

### L3 - `p3-4.2-background-mode` (branch `feat/background-mode`): roadmap item 4.2, pulled forward

**Touch set**: `src/main.rs` (`:47-63`, `:68-89`), `src/core/app.rs` (`:142-156`, the banner),
`src/bin/swch.rs` (`:123-131`, `SW_SHOWNORMAL` -> hidden), `src/logging/` (the `last-good.ron` path).

**Acceptance (automated)**: an argument starting with `-` is not taken as a config path; the
"already running" path still exits with code 2 and writes nothing to the log (item 4.2's note after Phase 1);
`last-good.ron` is written on a broken startup and read back; the print-macro scan test
(`CLAUDE.md:196-198`) still passes with the banner moved off `println!`.

**Acceptance (manual, owner)**: "`swch open` shows no console. With a syntax error in the config, the daemon
still starts, and `status` shows the error and that the bindings came from `last-good`."

### L4 - `p3-3.3-launch-de-elevate` (branch `fix/launch-de-elevate`): roadmap item 3.3, rewritten

**Change to the existing spec** (`docs/ks-orch/p3-3.3-launch-de-elevate/spec.md`): re-locate every line
reference (the scope report is pinned to `252daef`), rewrite the acceptance per section 3.1, replace the
"direct elevated spawn" shape of item 3 with the `runas`/UAC-prompt shape the owner answered, and restate
the trust boundary per section 1.5.

**Acceptance**: the existing spec's automated list, with the route-decision table now having one daemon case
instead of two; **manual** M1-M8 rewritten: M1 (the child is at the daemon's level and has its own console),
M2 (`OpenUrl` starts a non-elevated browser), M3 (`elevated: true` shows a UAC prompt and gives a
high-integrity child), M4 (`cwd:`), M5 (Explorer stopped -> refused and logged), M6 (executor block), M7
(`regedit.exe` without `elevated` prompts), M8 (a debug daemon behaves as M1).

### L5 - `p3-4.5-autostart` (branch `feat/autostart`): roadmap item 4.5, adapted

**Touch set**: new `src/system/autostart.rs`, `src/bin/swch.rs`, `src/main.rs` (the `--autostart`
argument). **[U]** The `RunLevel` value and whether the `runas` route survives depend on the Task Scheduler
question (section 7).

**Acceptance (automated)**: the XML the code writes is pinned by a test and carries the named settings; the
task name embeds the executable path, so `status` can warn "if the executable has moved".

**Acceptance (manual, owner)**: "After signing in again, the daemon runs with no UAC prompt and no window."
Depends on L3 for "no window".

### L6 - `p3-release-sign-install`: the signed release (owner-only steps + repository artefacts)

**Repository side** (an agent lane): a documented `signtool` command line, an install script (or documented
`Copy-Item`/ACL steps), `config.example.ron`, the `SHA256SUMS.txt` and the release-notes step of
`book/src/roadmap.md:892`.

**Owner-only side** (section 5).

### Order relative to the Phase 3 lanes in `plan_draft.md`

The plan's order is: bench (1), ground (2), seq (3), input (4), held (5), launch (6), compiled (7), zero (8)
(`docs/HANDOFF.md:170-179`). **[I]** Recommendation:

| Position | Lane | Why |
|---|---|---|
| 1-5 | unchanged (bench, ground, seq, input, held) | None of them touches the manifest, the config path, the console or the pipe. The bench baseline stays comparable: the deployment changes **no hot-path code**. |
| 6 | **L1** `p3-deploy-manifest` | It must precede L2-L5, because L2/L3/L5 change the daily-use story and L4's acceptance is written against the new baseline. |
| 7 | **L2** `p3-3.4-config-location` (4.4) | Blocking for the Program Files install; nothing else in the deployment works without it. |
| 8 | **L3** `p3-4.2-background-mode` (4.2) | Needed for 4.5's "no window"; independent of L2. |
| 9 | **L4** `p3-3.3-launch-de-elevate` (3.3) | The plan's original lane 6, rewritten. Its research step (`research.md`) must exist first. |
| 10 | **L5** `p3-4.5-autostart` (4.5) | Last, because it depends on L3's acceptance and on the Task Scheduler answer. |
| 11-12 | compiled, zero (the plan's 7 and 8) | Unaffected; they come after the deployment so the Phase 3 book sync describes one coherent state. |

**[I]** Alternative, if the owner wants the deployment *out* of Phase 3 (it needs the owner and a signing
route, which may not be available in the Phase 3 window): run it as a separate phase-3.5 track with L1-L3 only
(the manifest, the config location and the background mode), and keep the plan's original lane order with L4
re-specified against the uiAccess baseline. What **cannot** be deferred is L1, because it changes the
premise every reviewer's checklist is written against (section 1.12's agent files).

### Phase 4 items to pull into Phase 3

| Item | Pull forward? | Why |
|---|---|---|
| **4.4 Config location** (`roadmap.md:823-831`) | **Yes - blocking** | A Program Files install cannot start the daemon without it (section 2.3). |
| **4.2 Background mode** (`roadmap.md:801-812`) | **Yes** | A uiAccess daemon is a background service; 4.5's acceptance depends on it (section 2.5). |
| **4.5 `swch autostart`** (`roadmap.md:833-841`) | **Yes** | It is the "daily use" half of the deployment, and open question 3 said "Decide before 3.3 and **4.5**" (`roadmap.md:980`). |
| **4.1 IPC hardening** (`roadmap.md:789-799`) | No (raise its priority) | Not needed for the deployment to work; needed for a multi-user machine (section 3.2). |
| **4.6 Tray icon** (`roadmap.md:843-852`) | No | Its "through 3.3, so without elevation" note becomes moot; the tray itself is a Phase 4 nicety. |
| **Project infrastructure: "Code signing"** (`roadmap.md:894`) | **Yes, split** | One half becomes a deployment prerequisite, the other (SmartScreen) stays a distribution decision (section 3.6). |
| **Project infrastructure: "Release on a `v*` tag"** (`roadmap.md:892`) | Partly | The ordering ("After 4.4") holds; the artefact must be signed and the Sandbox check needs the certificate trusted inside the sandbox. |

---

## 5. Manual steps only the owner can take

The agents never create, import or change a certificate, never install under Program Files, never run the
daemon, and never start a hook (`CLAUDE.md:198-206`, and the workflow's own `SAFETY` line in
`docs/ks-orch/phase-3/uiaccess-scope.workflow.js`).

1. **Create or import the code-signing certificate** into the machine's **Trusted Root** certification
   authorities (for a self-signed certificate: create it, then import it into "Trusted Root Certification
   Authorities" so the chain validates for the uiAccess requirement). Keep the private key available to
   `signtool`. **[U]** The exact trust requirement is a research question (section 7).
2. **Sign the release daemon**: `signtool sign /fd SHA256 /sha1 <thumbprint> /tr <timestamp-url>
   key-switch-rs.exe` (the timestamp is for the signature's expiry, not for the uiAccess requirement).
   Whether `swch.exe` needs signing is a decision (only the daemon needs the uiAccess manifest).
3. **Install under Program Files**: copy both executables into `C:Program Fileskey-switch-rs` (needs
   administrator rights) and set the ACL so the interactive user's account cannot write the executable
   (Microsoft requires the uiAccess binary to live in a protected location). **[U]** The exact ACL rule is a
   research question.
4. **First run and the acceptance check**: start the daemon from the installed location, confirm **no UAC
   prompt**, then type into an elevated window (Task Manager) and confirm the hook sees it; `swch status`
   must answer from a normal console.
5. **Config editing**: after L2, edit `%APPDATA%key-switch-rsconfig.ron` from a normal editor and save;
   the daemon must hot-reload it.
6. **Autostart**: after L5, sign out and back in and confirm the daemon runs with no UAC prompt and no window.
7. **Decide the signing route** if the self-signed certificate is not enough for the owner's needs (SmartScreen
   warning on other machines): commercial OV certificate, Microsoft's cloud signing (Trusted Signing), or
   SignPath's free open-source plan (`docs/HANDOFF.md:212-213` names these as the options).

---

## 6. Facts separated from inference

**Observed facts** (verified by reading the tree at `7b107c0`): everything in sections 1-3 marked **[F]**.

**Inferences** (reasoning from the facts, not runtime-verified):

| # | Inference | Basis |
|---|---|---|
| I1 | The single-instance guard needs no code change; only its comments change. | `single_instance.rs:56-62` and `:109-118` handle both `ERROR_ALREADY_EXISTS` and `ERROR_ACCESS_DENIED` as `AlreadyRunning`. |
| I2 | The pipe's DACL ACEs need no change; its **owner** changes from Administrators to the user. | `ipc_server.rs:62-66` (no `O:` part; Windows takes the owner from the creator's token). |
| I3 | KS-40 and item 4.1 become **more** important, not less. | `(A;;GRGW;;;IU)` in `ipc_server.rs:74-80` plus the machine-wide name in `ipc.rs:34`. |
| I4 | Item 4.4 is **blocking**, and it fixes two failures, not one (first-run template write + editing). | `loader.rs:162-166` writes the template into the exe dir; `roadmap.md:827` names only the editing half. |
| I5 | The trust boundary changes shape rather than closing: whoever writes `config.ron` reaches a process that can type into elevated windows. | The launch lane's spec item 6 already asks for this wording; under uiAccess the daemon itself has the elevated-window reach. |
| I6 | KS-09 is **partly** solved by the deployment (the token half), not fully (the console half, `elevated: true`, and the new uiAccess inheritance). | `windows_actions.rs:352-390`, `audit.md:32`, `:662`. |
| I7 | Item 3.3's acceptance must be **rewritten**, because "Medium Mandatory Level" becomes true by default. | `roadmap.md:741`. |
| I8 | The debug build must stay exactly as it is, and the developer loses the quick "run the release build elevated and check Task Manager" test. | `build.rs:101-108`, `gaps.md:307`, `build-and-run.md:292`. |
| I9 | The "Code signing" row must be split: uiAccess signing (mandatory) vs SmartScreen reputation (a distribution decision). | `roadmap.md:894`'s acceptance is "SmartScreen does not warn"; a locally trusted self-signed certificate does not give SmartScreen reputation. |
| I10 | The agent role files must be updated before the deployment lanes, or every reviewer checks against a stale premise. | The nine files listed in section 1.12. |
| I11 | The deployment changes no hot-path code, so the bench rows stay comparable and the lane order is free to put the deployment at position 6. | The touch set of L1-L5 touches no file on the key path. |

---

## 7. Not covered / could not establish

1. **The research report does not exist.** `docs/HANDOFF.md:26-27`: "Stopped mid-run: the uiAccess workflow
   (evidence plus plan revision) was stopped before it wrote anything. `D:/tmp/ks-orch/phase-3/uiaccess/` was
   empty." The workflow (`docs/ks-orch/phase-3/uiaccess-scope.workflow.js`) would have written
   `<orch>/phase-3/uiaccess/research.md`, and its question 1 asks exactly the questions below. **This report
   therefore cannot cite a single Microsoft Learn fact**, and everything about the *platform* side is left to
   that report.
2. **[U] Does a self-signed certificate imported by the owner into the machine's Trusted Root store satisfy the
   uiAccess requirement?** Unresolved here. It is the single question that decides whether the owner's chosen
   signing route works at all.
3. **[U] Is the linker fragment `/MANIFESTUAC:level='asInvoker' uiAccess='true'` sufficient, or must
   `app.manifest` be passed through `/MANIFESTINPUT`?** Unresolved here. `app.manifest:22-25` currently
   says `requireAdministrator`/`uiAccess="false"` and `app.manifest:28-35` holds a `supportedOS` block
   that never ships (`architecture.md:616`). The choice interacts with the VERSIONINFO row
   (`roadmap.md:891`).
4. **[U] Does a uiAccess parent produce a uiAccess child, and does a uiAccess process's `SendInput` reach an
   elevated window?** Unresolved here. It decides whether item 3.3's "one route for elevated and non-elevated
   daemons" collapses to one case, and it decides the trust-boundary wording of section 1.5.
5. **[U] Can a non-elevated user create the Task Scheduler task that item 4.5 needs, with no UAC prompt?**
   Unresolved here. It decides whether item 4.5's "no UAC prompt" holds at setup time as well as at logon.
6. **[U] The exact ACL requirement for the uiAccess executable's folder** (that the interactive user must not
   be able to write it) - a Microsoft Learn fact, for the research report.
7. **[U] Whether a uiAccess binary may be run from `target/release` at all**, or only from Program Files. It
   depends on 2 and 6.
8. **Not read**: `src/hook/main_thread.rs` beyond the cited lines, `src/hook/keyboard_hook_callback.rs` beyond
   the cited lines, `src/core/executor/`, `src/engine/`, `src/bench.rs`, the `book/src/config/` pages other
   than `known-issues.md` and `structure.md`, `book/src/glossary.md`, `book/src/overview.md`,
   `book/src/methodology.md`, `docs/WORKFLOW.md`, and the archived lane reports under `docs/ks-orch/`
   except the three Phase 3 documents named in section 0.
9. **Not run**: no cargo command (so no gate, no bench, no build), no daemon, no hook, no input injection, no
   registry read or write, no certificate operation, no system-setting change. No claim in this report rests on
   an execution.
10. **Stale references**: `docs/ks-orch/phase-3/scope/3.3-launch.md` and
    `docs/ks-orch/p3-3.3-launch-de-elevate/spec.md` cite line numbers at `252daef`; the tree is at
    `7b107c0` and the `feat/clipboard-paste` lane has merged since. Every line number in this report was
    re-read on the current tree.