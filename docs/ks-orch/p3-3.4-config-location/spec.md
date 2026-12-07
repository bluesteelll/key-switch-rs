# Lane spec: p3-3.4-config-location - the config lives where a normal editor can save it (roadmap item 4.4)

Branch: feat/config-location

Roadmap item 4.4 (book/src/roadmap.md 'Config location', :823-831 at 7b107c0): "A `config.ron` or a `portable` marker file next to the executable selects portable mode. Otherwise the config is `%APPDATA%\key-switch-rs\config.ron`." Acceptance: "After installation into Program Files, an edit saved from a normal Notepad takes effect." **Pulled forward into Phase 3 as blocking** (plan_revision section 1.4): the uiAccess deployment puts the daemon in `C:\Program Files\key-switch-rs\` and the daemon has **no administrator rights** (research.md section 2.1), so it cannot write the bundled template into its own folder (`src/config/loader.rs:162-166`, `:449`) and a normal editor cannot save there. Evidence: `<orch>/phase-3/uiaccess/research.md` (the privilege model), `<orch>/phase-3/uiaccess/impact.md` sections 1.5, 2.3 and 3.4; the plan: `<orch>/phase-3/uiaccess/plan_revision.md` sections 1.2, 1.4 and 2 (lane 7 of 13). Scope report: none - this item was a Phase 4 item with no scope report; the roadmap text and the impact report are the scope.

Binding owner answers of 2026-10-25 that apply: the deployment is uiAccess (`docs/HANDOFF.md:186`); the config stays RON (`docs/HANDOFF.md:187`, open question 4).

1. `src/config/loader.rs:100-111` (`default_config_path`) resolves in this order:
   (1) the first positional CLI argument, unchanged (KS-21: made absolute once, at startup);
   (2) a `portable` marker file (an empty file named `portable`) next to the executable -> `<exe_dir>\config.ron` (the roadmap's portable mode);
   (3) otherwise `%APPDATA%\key-switch-rs\config.ron`.
   The marker is read once, at startup; a marker created later does not move the config (documented).
2. `src/config/loader.rs:113-124` (`ConfigPath`) and `:126-137` (`from_arg`): the enum grows a third variant for the roaming-appdata path; the variant order follows the resolution order; `:145` (`into_path`) is unchanged. A `Display` arm for the new variant if the variant is formatted anywhere (house style: every new variant gets a `Display` arm in the same commit).
3. `src/config/loader.rs:159-179` (`load`) and `:449` (`write_default`): the template is written on the roaming-appdata path (the folder is user-writable) and on the portable path (the user's responsibility - a failure there is a clear error naming the path); on the CLI path nothing is created (KS-23 unchanged).
4. `src/system/known_folder.rs:18-30` gains `roaming_app_data()` (`FOLDERID_RoamingAppData`), the same pattern as `local_app_data()`: `SHGetKnownFolderPath` with `KF_FLAG_DEFAULT` and no token. No new `windows` feature (`Win32_UI_Shell` is already enabled, `Cargo.toml:41-59`).
5. `src/main.rs:68-89`: the documented resolution order in the comment, the `ConfigPath::from_arg` call (`:76`) and `with_config_watcher(config.into_path())` (`:80`) follow the new order. `src/hook/config_watcher.rs` needs **no** change - it watches the resolved path.
6. The log folder stays `%LOCALAPPDATA%\key-switch-rs` (`src/logging/mod.rs:37`, `:184-186`): the daemon runs as the signed-in user, so the log folder is writable without administrator rights. The `last-good.ron` of roadmap 4.2 lands in the same folder (lane `p3-4.2-background-mode`).
7. The trust boundary changes shape and the docs must say so: whoever can write the config now reaches a program that can type into elevated windows (a uiAccess daemon keeps the hook's reach into elevated windows), but **not** administrator rights. This is the wording the launch lane's trust-boundary item (its item 6) builds on, and the `config.ron` comment in `src/config/default_config.ron` changes with it.

Acceptance:
- Unit: without a marker and without a CLI argument the resolved path is `%APPDATA%\key-switch-rs\config.ron`; with the marker it is `<exe_dir>\config.ron`; a CLI argument wins over both, is made absolute once (KS-21), and the startup load, the watcher and the console all use that one path.
- Unit: on the roaming-appdata path a missing config is written from the bundled template (a temp folder in the test); on the CLI path nothing is created and the error is KS-23's; on the portable path a write failure names the path.
- Unit: the marker is read once at startup and a later marker does not move the config.
- Unit: `roaming_app_data()` returns an existing absolute folder (the pattern of `src/system/known_folder.rs:51`).
- Existing suites stay green unchanged: the config-watcher tests and the loader's unknown-field test.
- Manual (owner): **D5** - after the installation into Program Files, the first run creates `%APPDATA%\key-switch-rs\config.ron`, and an edit saved from a normal Notepad takes effect (the hot reload).
- Gate green.

Latency: none on the key path. The path is resolved once at startup; the watcher watches that path; the reload path is unchanged (`src/main.rs:80`). The bench rows R1-R18, the R19 family and R21-R28 do not move; the lane runs the bench on its parent and on HEAD under the CLAUDE.md rules.

Docs: CHANGELOG `[Unreleased]`: Changed: "the config now lives in `%APPDATA%\key-switch-rs\config.ron` unless a `portable` marker sits next to the executable; the daemon writes and reloads it without administrator rights (roadmap 4.4)". README.md: the config path, the "install into Program Files" advice, the layout line. `src/config/default_config.ron`: the comment about where the config lives and about the daemon's rights. Book-sync list in impl.md with file:line: `book/src/config/structure.md` `:26`, `:191-199`; `book/src/build-and-run.md` `:312` ("Config write access is admin access") and the UAC section `:295-314`; `book/src/roadmap.md` `:823-831` (the item's status) and the Follow-ups row for known issue 5 (a transient read error on reload is not retried), which this item's file handling may now close or narrow - the cut says which; the audit status line of KS-23 stays.

---
