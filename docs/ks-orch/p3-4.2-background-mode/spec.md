# Lane spec: p3-4.2-background-mode - the daemon runs without a console window (roadmap item 4.2)

Branch: feat/background-mode

Roadmap item 4.2 (book/src/roadmap.md 'Background mode', :801-812 at 7b107c0): `#![windows_subsystem = "windows"]` plus a `--console` flag; fatal errors go to the log and to a `MessageBoxW` instead of "Press Enter to exit"; an argument that starts with `-` is not taken as a config path (KS-41); a broken config at startup falls back to `%LOCALAPPDATA%\key-switch-rs\last-good.ron`. Acceptance: "`swch open` shows no console. With a syntax error in the config, the daemon still starts, and `status` shows the error and that the bindings came from `last-good`." **Pulled forward into Phase 3** (plan_revision section 1.4): a uiAccess daemon is a background service - it starts without a UAC prompt, at High integrity, with no window to justify - and roadmap 4.5's acceptance ("no window") depends on this lane. Evidence: `<orch>/phase-3/uiaccess/research.md` (the privilege model, section 2.1), `<orch>/phase-3/uiaccess/impact.md` sections 2.5 and 3.3; the plan: `<orch>/phase-3/uiaccess/plan_revision.md` sections 1.4 and 2 (lane 8 of 13). Scope report: none - this item was a Phase 4 item with no scope report; the roadmap text and the impact report are the scope.

Binding owner answers of 2026-10-25 that apply: the deployment is uiAccess; `Launch(elevated: true)` shows a UAC prompt, and only `Launch` has `elevated:`; without `cwd:` a program starts in the user's profile folder (`docs/HANDOFF.md:186-187`).

1. `src/main.rs` gains the crate attribute `#![windows_subsystem = "windows"]` (it must be the first item of the file) and a `--console` switch that keeps the console for debugging. The daemon binary is `src/main.rs`; the library and the `src/bin/swch.exe` CLI are unaffected.
2. `src/main.rs:47-63` (`fatal`): the "Press Enter to exit..." prompt (`:58`) is replaced by a `MessageBoxW` with the fatal text; the `[FATAL]` log line stays, and the console fallback (`:52`) stays for the `--console` mode.
3. `src/core/app.rs:142-156` (`print_welcome`): the `println!` banner has nowhere to go in a windows-subsystem binary, so it moves to the log (a path-qualified `log::info!`). The print-macro scan test (`CLAUDE.md` rule 8) keeps passing - fewer print macros, never more.
4. The `last-good.ron` fallback: a broken config at startup falls back to `%LOCALAPPDATA%\key-switch-rs\last-good.ron` (roadmap 4.2). The daemon writes the last known good copy after every successful load and reads it back when the startup load fails. Touches `src/config/loader.rs` (a load-with-fallback entry) and `src/main.rs:76-80`; the file lives in the log folder (`src/logging/mod.rs:37`, `:184-186`), which the daemon can write without administrator rights.
5. `src/bin/swch.rs:123-131`: the daemon start uses `SW_HIDE` instead of `SW_SHOWNORMAL` (`:129`), so no console window flashes. The `swch open` doc line (`:7`) and the usage line (`:61`) change.
6. The launch lane (`p3-3.3-launch-de-elevate`) owns the child console: a `Launch` child gets its own console (its item 3). This lane only removes the **daemon's** console.

Acceptance:
- Unit: an argument that starts with `-` is not taken as a config path (roadmap 4.2, KS-41); `--console` is recognised and keeps the console.
- Unit: the "already running" path still exits with code 2 and writes nothing to the log (the note after Phase 1 in `book/src/roadmap.md:809-810`).
- Unit: a broken config at startup falls back to `last-good.ron` and the daemon starts; the written `last-good.ron` is read back on the next start; the startup path logs the error and the source of the bindings.
- Unit: the print-macro scan test still passes with the banner moved off `println!`.
- Unit: the `MessageBoxW` path is behind a seam that the tests replace (the `fatal` function is testable without a window).
- Gate green.
- Manual (owner): "`swch open` shows no console. With a syntax error in the config, the daemon still starts, and `status` shows the error and that the bindings came from `last-good`." (roadmap 4.2's own acceptance) plus **D6** - the three `swch` commands (`status`, `off`, `on`) answer from a normal, non-elevated console.
- The `--console` mode is a manual check too: the owner starts the daemon with `--console` and sees the console and the banner.

Latency: none on the key path. The console attribute is a link-time/crate attribute; the banner moves from the console to the log at start-up; the `last-good` write happens at load time, off the key path. The bench rows do not move.

Docs: CHANGELOG `[Unreleased]`: Changed: "the daemon runs without a console window; fatal errors go to the log and a message box; a broken config falls back to the last known good copy (roadmap 4.2)"; Added: the `--console` switch. README.md: the run section, the `swch open` description. `src/config/default_config.ron`: nothing (no config change). Book-sync list in impl.md with file:line: `book/src/build-and-run.md` `:151`, `:295-314`, `:316-346` (the autostart section's "no window" precondition), the binary table `:63`; `book/src/architecture.md` `:3`, `:627-631`; `book/src/roadmap.md` `:801-812` (the item's status), `:980` (open question 3); `book/src/config/known-issues.md` if the `last-good` fallback leaves a residual (the cut names it); `book/src/gaps.md` `:237` (the tray/background-mode row).

---
