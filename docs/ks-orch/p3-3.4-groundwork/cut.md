# CUT: p3-3.4-groundwork - Core groundwork

Lane: Phase 3, lane 2 of roadmap item 3.4. Branch `refactor/core-groundwork`, cut from `master` at
`51ad7d86cc5f17d53909a2f34613b2612d47338b` (working tree clean; lane 1 `perf/budget-bench` is merged).
Inputs: `<orch>/p3-3.4-groundwork/spec.md`, `<orch>/phase-3/scope/3.4-core.md` (sections 2, 8, 9, lane C),
`<orch>/phase-3/plan_draft.md`, `<orch>/phase-3/uiaccess/plan_revision.md` (lane 2 unchanged),
`<orch>/p3-3.5-budget-bench/{cut,rulings,results}.md`, `<orch>/p3-3.2-seq-chord-matching/notes-from-lane-1.md`.
Every `path:line` below is at `51ad7d8`. Where the spec's anchors (computed at `252daef`) moved, both are given.

## Revision 2 (2026-12-06)

Round-1 critique `critique.md` (`CHANGES_REQUESTED`: Critical 1, Important 2, Minor 10) and the orchestrator's
rulings `rulings.md`. Every finding is applied below. The commit map keeps its twelve commits and their order; no
commit moves and none is added.

| Finding | What changed | Where |
|---|---|---|
| C1 | The KS-25 oracle separates fire-removals from non-fire removals: the engine reports, `#[cfg(test)]`, the identity each fire consumed, and the harness gives the window re-arming the press number of the press it re-arms, so a fire can never be satisfied by a record removed without one. Two reds with their real messages: **P1** (the due-Hold path) and **P2** (a Tap that fires at its key-up and also waits for its window) | 8.3.1, 8.3.3, 8.3.4, 9.4 |
| I1 | C3's pin runs on a thread the test owns, with its own queue and its own message-only window, and calls the executor's own `wait_for_work`. The observable second message is the `WM_CLOSE` posted behind the `WAKE`, observed through `IsWindow` as the main twin does | 5, 7.4, 9.4 |
| I2 | The bench is run by the tester, with no owner presence; the manifest reason is gone | 10.2, 12 (M-B1), 15 (Q5) |
| M1 | R16's row is `R16 p50 <= R12 p50 + 20 us` on HEAD with R12 in the same run, p99 reported; R12 is listed | 10.2 |
| M2 | The one-wait scan asserts the count per allowed file: exactly one in `message_loop.rs` and exactly one in `watchdog/mod.rs`, read over production lines (the watchdog's two test-only waits are not counted) | 7.3 |
| M3 | Section 1's wording corrected; the three further scans are not migrated and are follow-up FU-S1 with their `file:line` list | 1, 9.3, 14 |
| M4 | The search is gone: each fire is paired with the identity the engine reports for it, and a fire the engine reports none for always fails, with the already-fired, still-waits or unresolved message. The only bound is on the fires side (8 per step); a step with no gesture fire passes whatever the size of the removed set; the developer records the observed maxima | 8.3.3 |
| M5 | `code_lines` yields exactly one entry per source line, pinned by `every_source_line_yields_one_entry` | 9.3 |
| M6 | The guard is the first statement after a successful `hook.install()?`, and the scan asserts that nothing sits between the two | 9.2 |
| M7 | The verified import `windows::Win32::Foundation::{HANDLE, WAIT_EVENT, WAIT_OBJECT_0, WAIT_FAILED}` with feature `Win32_Foundation`; `Win32_System_Threading` dropped from that row | 7.1, 10.3 |
| M8 | The ledger names the tree each red runs on. M-FLAG runs on the C3 tree: I1 moved the executor's flag into `wait_for_work`, which C3 adds, so neither the C2 tree nor the parent's `executor/mod.rs:740` holds the mutated line any more | 7.4, 9.4 |
| M9 | `Pumped::Wake`'s doc says the wake message is consumed (`PM_REMOVE`) and that only the messages behind it stay queued | 7.1 |
| M10 | The shape scan reads the next **non-empty** code entry after the wait, and `between` is the list of non-empty trimmed code entries, so `between[..4]` still holds when comment entries are present | 7.3 |
| O1 | The KS-25 check also runs on the two press-symmetry properties at 556 seeds; the expected `engine::properties` time is restated with it included | 8.2, 8.3.4 |
| O2 | R19w's `NOT MEASURED` rule is carried into M-B1 | 10.2, 12 |
| O3 | `push_step` **moves** the three per-step vectors out with `std::mem::take`; `a_step_after_a_repeat_reports_no_armed_tokens` pins it | 8.3.3 |

## Revision 3 (2026-12-06)

Round-2 critique `critique_r2.md` (`CHANGES_REQUESTED`: Critical 2, Important 1, Minor 1) and the orchestrator's
rulings in `rulings.md` ("Rulings on the round-2 critique"). The revision is confined to the KS-25 oracle (8.3),
the red-first ledger (9.4), the commit-map rows the ledger touches (6) and this table; everything the round-1
rulings settled is left as delivered. The engine-side collector stays: the key-and-press-number pairing is sound
inside this scope, so the harness-only fallback is **not** used. The commit map keeps its twelve commits and their
order.

| Finding | What changed | Where |
|---|---|---|
| C1 | The collector appends **only where a fire pushes its action** - `press` `:196` and `:199`, `other_key_down` `:346`, `on_timer` `:377`, `fire_closed_windows` `:401`, `release` `:285` - and never at a removal (`:180`, `:205`, `:249`, `:259`, `:273`, `:286`, `:361`, `:368`, `:399`). P2's real red is the **unresolved** message at its own key-up step, so no second fire and no `Engine::reset` is needed to catch it; P1's still-waits red is unchanged | 8.3.1, 8.3.3, 8.3.4, 9.4 |
| C2 | The pairing is by **key and press number**, not by index: a fire claims an unclaimed identity whose key its binding names, and the check is "no press number appears twice among the fires, and every fire names a press of the key its binding names". The `tap_double_tap` two-key case is pinned green by `two_keys_released_inside_their_windows_fire_once_each`; the `key not named` message is gone with the index pairing | 8.3.3, 8.3.4 |
| I1 | One criterion for every ledger row: the tree named holds both the mutation site and the test that observes the red. P1/P2/P3/M-REP move to the C8 tree, X4 to the C9 tree, C10's plants to the C10 tree; C6 and M-FLAG stay | 6, 8.3.4, 9.4 |
| M1 | P1's promised second red is dropped: `Scenario::fail` diverges at the key-up step (`testing.rs:1096`), so the Hold's timer step never runs | 8.3.4 |
| O2 | The already-fired branch gets an owner, mutation **P3** (the key-up's fire extended twice at `mod.rs:974`); the two defensive paths on a *claimed* identity are marked unexercised in 8.3.3 | 8.3.3, 8.3.4, 9.4 |

Two corrections ride with the ledger rows: the commit map's C10 row said "four planted names" where 8.5 plants
five, and the C8 row now lists P3.

## 1. Goal

Give the five engine-changing lanes that follow a safety net and remove the four pieces of duplication that
make their gates fragile, with no change in behaviour:

1. one wait and one pump shared by the main loop and the action executor (`src/platform/message_loop.rs`);
2. a real-thread test that pins `MWMO_INPUTAVAILABLE` for the executor, the twin of the main loop's;
3. one send-wake-answer helper behind `MainThreadHandle::{set_enabled, reload, request_reinstall}`;
4. the R-7 comment that records why no post can reach a reused executor thread id;
5. the property net: at least 10,000 press-symmetry scripts, every gesture fire attributed to its press with the
   KS-25 rule checked, a scripted property for the swallowed repeat with no record (D10 of item 2.5), and an
   engine purity scan that replaces the roadmap's `rg` acceptance line;
6. a Delay deadline test that stops failing the gate on a loaded machine without hiding a tick-granular timer;
7. FU-1: the keyboard hook is removed on every exit path of `App::run`, a main-thread panic included;
8. one lexical source-scan helper that understands character literals, multi-line strings, block comments and a
   nested `tests/` tree, used by the seven scans this lane migrates (the five the spec names and the two its note
   adds). Three further scans keep their own line-based helper and are follow-up FU-S1 (section 14).

Binding constraints (owner, 2026-10-19): lowest key-to-action latency; no key may ever stick. This lane adds
nothing to the key path: see section 10.1 for the per-item latency statement.

## 2. Non-goals

- No change to the engine's decisions, to `Decision`, to the hook adapter, or to any binding, trigger or config
  semantics. No new dependency, no async runtime, no `tracing`.
- The watchdog keeps its own wait and its ranged pump (`src/hook/watchdog/mod.rs:735`, `:790`, `:806`). Folding it
  into the shared helper would touch the most timing-sensitive thread of the daemon for no behaviour change; the
  spec allows it (`spec.md:18`), and this cut declines it. The one-wait scan's allowed set is therefore
  `src/platform/message_loop.rs` and `src/hook/watchdog/mod.rs`.
- The book is not edited in this lane. The roadmap rows this lane closes are listed with `file:line` in
  section 13 and are handed to the phase book sync, as the spec asks (`spec.md:103-105`).
- No fix for `src/logging/writer.rs:228-230` (a stale comment about when `counters::summary` warns, left by lane
  1). It is a neighbouring defect in a file this lane does not otherwise touch: follow-up FU-W1, section 14.
- No `#[ignore = "manual: ..."]` stub for the FU-1 panic path: no test build can reach it (section 9.2). The
  spec's fallback (`spec.md:89-91`) is replaced by a drop-order unit test, a source-shape scan and a review check.
- The lanes after this one (A `CompiledBindings`, B zero allocation, and the rest of 3.4) are not started here.

## 3. What depends on this lane

- Lane A (`src/engine/compiled.rs`, precomputed gesture groups) and lane B (allocation-free `on_key`/`on_timer`)
  both change `src/engine/gestures.rs`, `chords.rs`, `sequences.rs` and `Decision`; the property net of commit C8
  and the purity scan of commit C10 are the gates they run against.
- The phase book sync closes roadmap rows `book/src/roadmap.md:1008` (Phase 1 harness), `:1020` (R-7), `:1021`
  (shared wait and pump), `:1025` (`MainThreadHandle::reload`), `:1035` (FU-1), `:1040` (lexical installer scan),
  `:1043` (D10 property coverage) and rewrites the acceptance line `book/src/roadmap.md:760`.
- `p3-3.1-input-module` uses `scan::code_lines` for its `SendInput(` scan (`spec.md:62`).
- Every later lane's bench compares against lane 1's R19 family as the reference (`p3-3.5-budget-bench/results.md`);
  section 10.2 states how.

## 4. Base, anchors and re-anchoring

HEAD `51ad7d8` is the merge of lane 1. Lane 1 moved lines in `src/hook/keyboard_hook_callback.rs`,
`src/hook/main_thread.rs`, `src/logging/counters.rs` and `src/logging/writer.rs`; every anchor below was re-read at
`51ad7d8`. Re-anchored items whose spec line numbers are stale:

| Item | spec.md anchor (at `252daef`) | anchor at `51ad7d8` |
|---|---|---|
| main loop's wait | `main_thread.rs:812-819` | `main_thread.rs:823-830` (call at `:824`) |
| main loop's pump | `main_thread.rs:1008-1027` | `main_thread.rs:1021-1040` |
| executor's wait | `executor/mod.rs:648-655` | `executor/mod.rs:735-742` (call at `:736`) |
| executor's pump | `executor/mod.rs:678-701` | `executor/mod.rs:765-789` |
| `MAIN_WAKE` / `WAKE` | `main_thread.rs:103` / `executor/mod.rs:69` | `main_thread.rs:103` / `executor/mod.rs:83` |
| the handle's three requests | `main_thread.rs:602-659` | `main_thread.rs:602-659` (unchanged) |
| R-7 comment site | `executor/mod.rs:254-263` | `executor/mod.rs:288-296` (`ExecutorHandle::wake`) |
| the Delay deadline test | `executor/mod.rs:921-940` | `executor/mod.rs:1015-1035` |
| `App::run` teardown | `app.rs:295-322` | `app.rs:309-322` (`hook.uninstall()` at `:316`) |
| the run shape scans | `main_thread.rs:2088-2151` | `main_thread.rs:2089-2164` |
| `macros_never_sleep_or_block_in_a_wait` | `executor/mod.rs:1481-1522` | `executor/mod.rs:1939` |
| the properties' symmetry selection | `properties.rs:398-400` | `properties.rs:398-400` (unchanged) |
| the harness's `advance_ms` | `testing.rs:624-645` | `testing.rs:624-645` (unchanged) |
| `check_repeat_fire` | `testing.rs:959-973` | `testing.rs:959-973` (unchanged) |
| the installer scan | `installer.rs:580` | `installer.rs:509` (`the_hook_installers_are_compiled_out_of_the_tests`) |
| the hook-path `log::` scan | `logging/mod.rs:405` | `logging/mod.rs:405` (unchanged) |
| roadmap 3.4 | `roadmap.md:708-725` | `roadmap.md:743-760` |
| roadmap follow-up rows | `roadmap.md:982, :983, :987, :997, :1002` | `roadmap.md:1020, :1021, :1025, :1035, :1040` |

Measured on the parent (dev profile, `cargo test --locked --lib engine::properties -- --test-threads=1`):
7 tests pass, 4.37 s for 4,032 scripts, about 1.08 ms per script.

## 5. Touch set

| File | Why | Commits |
|---|---|---|
| `src/scan.rs` | the lexical helper `code_lines`, `integration_sources`, `cfg_not_test_block` over text; its tests | C1 |
| `src/platform/message_loop.rs` (new) | `wait`, `pump`, `Pumped` | C2 |
| `src/platform/mod.rs` | declares `message_loop` and says what it is | C2 |
| `src/hook/main_thread.rs` | calls the shared wait and pump; the two run shape scans; `send`/`answer` | C2, C4 |
| `src/core/executor/mod.rs` | calls the shared wait and pump; `wait_for_work`; the R-7 comment; the Delay tests; its scan | C2, C3, C5, C11 |
| `src/hook/installer.rs` | its scans move to `code_lines` and `integration_sources` | C1 |
| `src/platform/clipboard.rs` | its scan moves to `code_lines` (raw matching for `tests/` and doc fences stays) | C1 |
| `src/data/sequence.rs` | `the_paste_adds_no_injection_site` moves to `code_lines` | C1 |
| `src/logging/mod.rs` | `fn_lines` and the hook-path `log::` scan move to `code_lines` | C1 |
| `src/engine/properties.rs` | `SYMMETRY_SEEDS`, the count test, the KS-25 property, the D10 property, the marker rewrite | C6-C9 |
| `src/engine/testing.rs` | step tokens, `steps()`, the press-consumption check, the repeat-taint check | C8 |
| `src/engine/mod.rs` | `#[cfg(test)] gesture_record_ids` and `take_gesture_fires`; the purity scan | C8, C10 |
| `src/engine/gestures.rs` | `#[cfg(test)] record_ids`, the `#[cfg(test)]` fire collector and `take_fires` (a few `#[cfg(test)]` lines per site, no production path) | C8 |
| `src/core/app.rs` | `HookGuard`, its three tests, the declaration-order scan | C12 |
| `README.md` | the module tree gains `platform/message_loop.rs` | C2 |
| `CHANGELOG.md` | `## [Unreleased]` -> **Fixed**: the FU-1 guard | C12 |
| `<orch>/p3-3.4-groundwork/impl.md` | the developer's report, with the book-sync list of section 13; not a commit | - |

Read but not changed: `src/hook/watchdog/mod.rs` (its own wait and ranged pump stay), `src/hook/keyboard_hook.rs`
(`install_with` `:160`, `uninstall_with` `:228` already take an installer, which is all the guard needs),
`src/bench.rs` (the rows of section 10.2 exist; no new row), `src/logging/writer.rs`, `src/logging/counters.rs`.

## 6. Commits, in order

Each subject is `<Area>: <what>`; each body ends with a blank line and
`Co-Authored-By: Claude <model> 5.5 <noreply@anthropic.com>`, naming the model that wrote the commit (the
developer substitutes its own). Fix rounds add follow-up commits and never amend.

| # | Subject | Red-first kind |
|---|---|---|
| C1 | `Scan: one lexical helper for the source scans` | four planted call sites, red on the parent |
| C2 | `Platform: one wait and one pump for the main loop and the executor` | two new scans, red on the parent |
| C3 | `Executor: share the loop's wait and pin MWMO_INPUTAVAILABLE` | mutation M-FLAG, on the C3 tree |
| C4 | `MainThread: one send-and-wake helper for the handle's requests` | new API (compile red) |
| C5 | `Executor: record why no post can reach a reused thread id` | N/A, comment only |
| C6 | `Engine: count the press-symmetry scripts and pin the 10,000 requirement` | assertion red on the parent |
| C7 | `Engine: run the press-symmetry properties at 556 seeds` | green after C6 |
| C8 | `Engine: attribute every gesture fire to its press (KS-25)` | mutations P1, P2, P3 and M-REP |
| C9 | `Engine: a scripted property for the swallowed repeat with no record` | mutation X4 |
| C10 | `Engine: a purity scan for the decision core` | five planted names, red |
| C11 | `Executor: make the Delay deadline test robust` | mutation M-TICK |
| C12 | `App: remove the keyboard hook on every exit path (FU-1)` | new API plus a declaration-order scan |

Every commit keeps the three gates green (`cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`,
`cargo test --locked`) except where a red-first test is expected to fail before its fix lands. No commit runs an
ignored test, the daemon, `swch`, a hook, `SendInput` or a registry write.

## 7. Design A: one wait and one pump (C2), the executor pin (C3), the handle helper (C4), R-7 (C5)

### 7.1 `src/platform/message_loop.rs` (new)

Two `#[inline]` functions and one small enum. No state, no allocation, no lock.

```rust
/// What `pump` stopped at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Pumped {
    /// The queue is empty.
    Empty,
    /// A thread message with this loop's wake id came. `pump` removed it
    /// from the queue; only the messages queued behind it are still there,
    /// and the caller goes back to its drain.
    Wake,
    /// `WM_QUIT`; the caller decides what that means.
    Quit,
}

/// Waits for `handle`, for a message of this thread's queue, or for
/// `timeout` ms. `timeout` is `INFINITE` for the two loops of today.
#[inline]
pub(crate) fn wait(
    handle: HANDLE,
    timeout: u32,
    mask: QUEUE_STATUS_FLAGS,
    flags: MSGWAIT_FLAGS,
) -> WAIT_EVENT

/// Takes this thread's messages until the queue is empty, a thread message
/// with the id `wake` comes, or `WM_QUIT` does. Every other message is
/// translated and dispatched, window messages included.
#[inline]
pub(crate) fn pump(msg: &mut MSG, wake: u32) -> Pumped
```

Contracts, which the module documentation states and each call site repeats in one line:

- `wait` holds the only `unsafe { MsgWaitForMultipleObjectsEx(Some(&[handle]), timeout, mask, flags) }` of the
  package outside the watchdog. The slice is a local of `wait`; the caller keeps `handle` open until the call
  returns, and the call only reads it. `handle` is taken by value (`HANDLE` is `Copy`), so no borrow of the timer
  is needed at the call site.
- `pump` calls `PeekMessageW(msg, None, 0, 0, PM_REMOVE)` in a loop. `WM_QUIT` is tested first and returns
  `Pumped::Quit`; then `msg.hwnd.is_invalid() && msg.message == wake` returns `Pumped::Wake`; otherwise
  `TranslateMessage` and `DispatchMessageW` run and the loop continues; an empty queue returns `Pumped::Empty`.
  `msg` is the caller's local and outlives every call; both Win32 calls only read it.
  `PM_REMOVE` consumes the wake message itself, so a `Pumped::Wake` never returns the same wake twice; the
  messages posted behind it stay queued and are dispatched by the next `pump` after the caller's drain. C3 pins
  exactly that.
- Imports, verified against the two call sites: the message side is
  `windows::Win32::UI::WindowsAndMessaging::{MsgWaitForMultipleObjectsEx, PeekMessageW, TranslateMessage,
  DispatchMessageW, MSG, PM_REMOVE, WM_QUIT, QUEUE_STATUS_FLAGS, MSGWAIT_FLAGS, QS_ALLINPUT, MWMO_INPUTAVAILABLE}`,
  all of which the two glob imports already bring in (`src/core/executor/mod.rs:63`, `src/hook/main_thread.rs:86`);
  the wait side is `windows::Win32::Foundation::{HANDLE, WAIT_EVENT, WAIT_OBJECT_0, WAIT_FAILED}`, the module
  `main_thread.rs:81` already imports `WAIT_OBJECT_0` and `WAIT_FAILED` from and the executor's `Foundation::*`
  (`src/core/executor/mod.rs:58`) already covers whole. After C2 `main_thread.rs`'s own list is trimmed to what the
  loop still names. No Cargo feature is added: `Win32_UI_WindowsAndMessaging` (`Cargo.toml:45`) and
  `Win32_Foundation` (`Cargo.toml:42`) are enabled, and `Win32_System_Threading` is not needed for the wait types.
- The module doc says what it is for: the wait and the pump the main loop and the action executor share, and that
  the watchdog keeps its own wait and its ranged pump.

### 7.2 The two call sites

`MainThread::run` (`src/hook/main_thread.rs:791-846`). The wait becomes one line, so that the shape scan can pin
the line after it:

```rust
let woke = message_loop::wait(timer, INFINITE, QS_ALLINPUT, MWMO_INPUTAVAILABLE);
awake_since = tick_count();
```

and the pump call becomes

```rust
if message_loop::pump(&mut msg, MAIN_WAKE) == Pumped::Quit {
    return Ok(());
}
```

Everything else in the loop is untouched: the drain (`:801`), `plan_wake` (`:802-808`), the E5 check
(`note_if_awake_too_long`, `:813-817`) before the wait, `WAIT_OBJECT_0` (`:832-835`), `WAIT_FAILED` (`:836-838`).
The local `fn pump` (`:1021-1040`) is deleted; `dispatch_sent_messages` (`:1009-1016`) stays, because it is a
different call (`PM_NOREMOVE | PM_QS_SENDMESSAGE`).

The executor's `run_loop` (`src/core/executor/mod.rs:652-761`). The wait becomes

```rust
let woke = message_loop::wait(timer.handle(), INFINITE, QS_ALLINPUT, MWMO_INPUTAVAILABLE);
```

and the pump call becomes

```rust
match message_loop::pump(&mut msg, WAKE) {
    Pumped::Quit => {
        log::error!("the action executor received WM_QUIT and stopped; ...");
        ending.get_or_insert(Ending::new(End::Died));
    }
    Pumped::Wake | Pumped::Empty => {}
}
```

The log line is the one the local `pump` logs today (`:772-775`), unchanged, including its text. The closing mode
(`Ending`, `CLOSING_RETRY`, `CLOSING_LIMIT`, `runs.close`, `paste::Closing`) is untouched: it goes through the same
single wait, so `stop_restores_the_clipboard_before_it_returns_joined` and
`wm_quit_restores_the_clipboard_before_the_executor_ends` stay green. The local `fn pump` (`:765-789`) is deleted.

### 7.3 The scans of C2

All three read the package's sources through `scan::scanned_sources` and `scan::code_lines` (C1).

| Test | Where | Asserts | Red on the parent |
|---|---|---|---|
| `only_the_message_loop_and_the_watchdog_wait` | `src/platform/message_loop.rs` tests | over the package's production lines: every code line naming `MsgWaitForMultipleObjectsEx(` is in `src/platform/message_loop.rs` or `src/hook/watchdog/mod.rs`, and each of those two files holds exactly one | the offenders `src/core/executor/mod.rs:736` and `src/hook/main_thread.rs:824` (the developer pastes the real list in `impl.md`) |
| `both_loops_wait_for_all_input_including_queued_input` | `src/platform/message_loop.rs` tests | in `src/hook/main_thread.rs` and `src/core/executor/mod.rs` the one `message_loop::wait(` line names `QS_ALLINPUT` and `MWMO_INPUTAVAILABLE`, and the one `message_loop::pump(` line passes the loop's own wake id | no `message_loop::wait(` line in either file |
| `the_main_loop_waits_once_and_never_sleeps` | `src/hook/main_thread.rs` tests | inside `MainThread::run` exactly one line names `message_loop::wait(` and none names `sleep(`, `MsgWaitForMultipleObjectsEx(`, `GetMessageW(`, `WaitForSingleObject(` or `WaitForMultipleObjects(` | `MainThread::run` names `MsgWaitForMultipleObjectsEx(` once and `message_loop::wait(` never |

The count is taken over production lines, because the watchdog's own tests call the API twice more
(`src/hook/watchdog/mod.rs:2610`, `:2622`, inside the tests module that opens at `:1241`); its production wait is
`mod.rs:735`.

The two existing shape scans are rewritten in the same commit and keep their names and their meaning:
`the_main_loop_checks_its_awake_stretch_before_every_wait` (`:2101`) and
`a_long_stretch_sends_the_main_loop_back_to_the_drain_before_the_wait` (`:2134`). They now use
`scan::code_lines` and `scan::production_lines` instead of `non_test_lines` (`:2091`, which is deleted), and they look
for `message_loop::wait(` where they looked for `MsgWaitForMultipleObjectsEx(`. Two details of the rewrite, because
`code_lines` yields one entry per source line and an empty entry for a line that holds no code (9.3):

- the first scan reads the **next non-empty code entry** after the wait entry, not the next entry, so a comment or a
  blank line between the wait and `awake_since = tick_count();` does not fail it; the old search for the end of the
  wait statement (`lines[wait_end + 1]`, `:2123-2130`) disappears, because the wait is one line after C2;
- the second scan builds `between` from the **non-empty** trimmed code entries of `lines[check..wait]`, so
  `between[..4]` (`:2158`) still holds when comment entries sit inside that range.

The executor's `macros_never_sleep_or_block_in_a_wait` (`src/core/executor/mod.rs:1939`) is updated the same way:
its allowed wait token becomes `message_loop::wait(`, and it still fails on a planted sleep and on a second wait.

Acceptance `spec.md:73-75` therefore holds: the scans fail on a planted `std::thread::sleep(` in either loop, on a
second `message_loop::wait(` in either loop, and on a swapped E5 order (the check after the wait).

### 7.4 The executor pin (C3)

C3 adds one small production function and one real-thread test,
`a_close_posted_behind_a_wake_is_dispatched_without_more_input`, in `src/core/executor/mod.rs`. The test runs the
shared wait and pump on a **test-owned thread** with its own queue and its own message-only window, as the spec's
"own queue, message-only window, no hook, no injection" reads (`spec.md:76-77`); it starts no `Executor`
(`Executor::start`, `executor/mod.rs:317-350`, has no test hook and its thread owns no window), installs no hook
and injects nothing.

```rust
/// The executor's one wait: its Delay timer, for any input of this
/// thread's queue.
fn wait_for_work(timer: &DelayTimer) -> WAIT_EVENT
```

`run_loop` calls it in place of the inline wait it has after C2 (`executor/mod.rs:732-742`), and the test's thread
calls it too, so the test exercises the production flags and not a copy of them. The test needs `DelayTimer::new`
(`:487`) over a `WaitableTimer` it never arms, `DelayTimer::handle` (`:529`), and its own copy of the
message-only-window helper, which mirrors `src/hook/main_thread.rs:1119` (private to the main loop's tests). The
`UI::WindowsAndMessaging::*` glob at `executor/mod.rs:63` already brings in `CreateWindowExW`, `HWND_MESSAGE`,
`IsWindow`, `PostMessageW`, `PostThreadMessageW`, `WM_CLOSE` and `WM_QUIT`; the tests module imports `w!` for the
class name, as the main loop's tests do. Nothing else of the executor is started.

| # | Step | Expected |
|---|---|---|
| 1 | the test thread creates its message-only window, posts the executor's `WAKE` (`executor/mod.rs:83`) to its own thread id, then posts `WM_CLOSE` to that window behind it, and sends `(window, thread id)` to the test | both messages are queued before the first wait |
| 2 | the test thread loops: `wait_for_work(&timer)`, then `message_loop::pump(&mut msg, WAKE)` | the first wait returns at once for the queued input; the pump takes the `WAKE` and leaves the `WM_CLOSE` behind it |
| 3 | the test polls `IsWindow(window)`, bounded by 1 s, as the main loop's twin does (`main_thread.rs:1411-1422`) | the window is destroyed: the `WM_CLOSE` behind the wake was dispatched without more input |
| 4 | the test posts `WM_QUIT` to the loop thread and joins it | the loop ends on `Pumped::Quit` |
| 5 | if the window still exists | fail with `the WM_CLOSE posted behind a WAKE was not dispatched within 1 s` |

The observable second message is that `WM_CLOSE`: the default `STATIC` procedure destroys the window, so `IsWindow`
reads false and the test needs no window procedure of its own. What makes the test red when the flag is wrong is the
second wait: the `WM_CLOSE` was queued **before** it began, and only `MWMO_INPUTAVAILABLE` counts input that was
already queued (Microsoft Learn, MsgWaitForMultipleObjectsEx:
https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-msgwaitformultipleobjectsex). With
`MWMO_DEFAULT` the second wait blocks until new input arrives, the window stays, and step 5 fails.

Red-first: the flag is already right on the parent (`executor/mod.rs:740`), so the test is green before and after.
The red is demonstrated with mutation **M-FLAG**: in `wait_for_work`, replace `MWMO_INPUTAVAILABLE` with
`MWMO_DEFAULT`. Predicted red: `the WM_CLOSE posted behind a WAKE was not dispatched within 1 s`. M-FLAG is applied
to the **C3 tree**, the first tree that holds both the function and the pin test; the main loop's twin
(`main_thread.rs:1382`) stays green under it, which is what the acceptance asks (`spec.md:77`).

C3 leaves every scan of C2 green: the executor still has exactly one `message_loop::wait(` line (now inside
`wait_for_work`) and exactly one `message_loop::pump(` line, both in production lines, and
`macros_never_sleep_or_block_in_a_wait` (`executor/mod.rs:1939`) still counts one allowed wait token.

### 7.5 `MainThreadHandle::send` and `answer` (C4)

```rust
/// Queues a request for the main thread and wakes it. A full queue is
/// `Busy`; a queue whose receiver is gone is `ShuttingDown`.
fn send<T>(
    &self,
    request: impl FnOnce(SyncSender<T>) -> Request,
) -> Result<Receiver<T>, MainThreadError>

/// Waits up to `REPLY_TIMEOUT` for the answer of a request made by `send`.
fn answer<T>(answer: Receiver<T>) -> Result<T, MainThreadError>
```

`send` creates `mpsc::sync_channel(1)`, calls `self.requests.try_send(request(reply))` and maps
`TrySendError::Full` to `MainThreadError::Busy` and `TrySendError::Disconnected` to `MainThreadError::ShuttingDown`,
then calls `self.wake()` (`:681`) and returns the receiver. `answer` is an associated function (it needs no
`&self`): it calls `recv_timeout(REPLY_TIMEOUT)` and maps `RecvTimeoutError::Timeout` to `MainThreadError::NoAnswer`
and `RecvTimeoutError::Disconnected` to `MainThreadError::ShuttingDown`. The three variants and their `Display`
arms (`src/hook/main_thread.rs:563-578`) are unchanged.

The three methods become:

```rust
pub(crate) fn set_enabled(&self, enabled: bool) -> Result<bool, MainThreadError> {
    Self::answer(self.send(|reply| Request::SetEnabled { enabled, reply })?)
}

pub(crate) fn reload(&self, bindings: Vec<Binding>) -> Result<(), MainThreadError> {
    Self::answer(self.send(|reply| Request::Reload { bindings, reply })?)
}

pub(crate) fn request_reinstall(
    &self,
    request: ReinstallRequest,
) -> Result<Receiver<ReinstallOutcome>, MainThreadError> {
    self.send(|reply| Request::ReinstallHook { request, reply })
}
```

`request_exit` (`:663`) and `wake_for_hidden_input` (`:674`) send no request and stay as they are; `wake` (`:681`)
stays. The developer reports in `impl.md` whether any other `try_send` plus `wake` pair exists in the file (none
was found at `51ad7d8`).

Behaviour is identical: the same channel, the same order (queue, then wake), the same timeouts, the same errors.
Every existing test of the three methods and of each error path (`NoAnswer`, `Busy`, `ShuttingDown`; the tests
around `:2182`, `:2219` and `:2282`) stays and stays green.

Red-first: this is a refactor of correct code, so the red is the missing API. The developer first writes the three
one-line bodies over `send`/`answer` and runs `cargo check --all-targets --locked`; predicted red:
`error[E0599]: no method named 'send' found for struct 'MainThreadHandle'` and
`error[E0425]: cannot find function 'answer' in this scope`. Then the helpers land and the suite is green.

### 7.6 The R-7 comment (C5)

A comment on `ExecutorHandle::wake` (`src/core/executor/mod.rs:288-296`), comment only, no code change:

- every post to the executor's thread runs on the main thread before the executor is detached: `AttachedExecutor::stop`
  (`src/core/app.rs:52-60`) and the order in `App::run` (`main.run(hook)` `:309`, `drop(main)` `:313`,
  `hook.uninstall()` `:316`, `drop(control_window)` `:320`, `stop_watchdog(watchdog)` `:321`, `executor.stop()` `:322`);
- after a mid-session death the open join handle keeps the thread id reserved: `join: Some(join)`
  (`src/core/executor/mod.rs:344`);
- a thread id is not reused while a handle to the thread stays open: Raymond Chen, The Old New Thing, 2014-08-22,
  https://devblogs.microsoft.com/oldnewthing/20140822-00/?p=173.

So no post can reach a thread that reuses the id. The roadmap row (`book/src/roadmap.md:1020`) closes at the phase
book sync, not here (`spec.md:35`).

## 8. Design B: the property net (C6-C9) and the purity scan (C10)

### 8.1 C6: count the press-symmetry scripts and pin the requirement

`src/engine/properties.rs` gains

```rust
/// The seeds of the two press-symmetry properties (Strict and FocusWhole).
const SYMMETRY_SEEDS: u64 = 64; // C6: today's value; C7 raises it

/// How many seeds a property runs.
fn seeds_of(mode: Mode) -> u64 {
    match mode {
        Mode::Strict | Mode::FocusWhole => SYMMETRY_SEEDS,
        _ => SEEDS,
    }
}
```

and `run_all` (`:425-431`) iterates `0..seeds_of(mode)` instead of `0..SEEDS`. C6 changes no script: 64 is today's
value. The new test is

```rust
#[test]
fn the_press_symmetry_properties_run_at_least_ten_thousand_scripts() {
    assert_eq!(seeds_of(Mode::Strict), seeds_of(Mode::FocusWhole));
    let scripts = 2 * CONFIGS.len() as u64 * seeds_of(Mode::Strict);
    assert!(
        scripts >= 10_000,
        "the press-symmetry properties run {scripts} scripts; roadmap item 3.4 asks for at least 10000"
    );
}
```

Red on the parent: `the press-symmetry properties run 1152 scripts; roadmap item 3.4 asks for at least 10000`
(2 x 9 x 64).

### 8.2 C7: run the press-symmetry properties at 556 seeds

`SYMMETRY_SEEDS` becomes `556`: 2 x 9 x 556 = 10,008 scripts, at least 10,000 as roadmap item 3.4 asks
(`book/src/roadmap.md:760`, `spec.md:37-38`, `3.4-core.md:322`).

- Seeds 0..63 keep the scripts they have today: the generator is seeded per (config index, seed)
  (`properties.rs:377`), and `SYMMETRY_SEEDS` only widens the range. The other five properties keep `SEEDS = 64`
  and are byte-identical.
- Predicted cost on the parent's machine, counted after C8: 12,888 scripts in all (the 10,008 symmetry scripts plus
  the five other properties at 9 x 64 = 2,880) x 1.08 ms = about 13.9 s of CPU in the dev profile. The KS-25 check
  of C8 runs on 10,584 of them (the 10,008 symmetry scripts and the 576 of its own property) and adds one small
  `Vec` snapshot per step, 20 to 30 % more: about 17 to 19 s under `--test-threads=1`, about 9 to 10 s of wall
  clock when the tests run concurrently.
- Stop rule: if `cargo test --locked --lib engine::properties -- --test-threads=1` takes more than 30 s on HEAD,
  the developer stops and reports instead of lowering the seed count.
- The developer records the parent and HEAD timings of `engine::properties` in `impl.md` (`spec.md:86`).

### 8.3 C8: attribute every gesture fire to its press (KS-25)

#### 8.3.1 Why the harness needs one test-only observation channel

At `51ad7d8` the harness can see tokens but not press records:

- a key-down arms at most one gesture token, and only when the group has a Hold (`mod.rs:792-799`;
  `gestures.press` returns `Some(due)` only then, `gestures.rs:171-234`);
- a key-up that opens a DoubleTap window arms one token with the key-up's own `seq` (`mod.rs:971-979`);
- `Engine::is_live` (`mod.rs:593-600`) is narrower than "the record exists": `Gestures::is_live`
  (`gestures.rs:408-414`) is true only for a due Hold or a record whose `phase.timer_due()` is `Some`, so a held
  press with only a Tap reads as not live.

Counting fires per key and press window on the script side is unsound: a DoubleTap of press 1 completing on the
key-down of press 2, and a due Hold of press 1 firing after press 2 began, both put two legitimate fires into one
window. The cut therefore adds the smallest observation the exact rule needs, test-only:

```rust
// src/engine/gestures.rs
/// Appends the identity of every press record and due Hold to `out`: its
/// key and the engine-wide number of its arming.
#[cfg(test)]
pub(super) fn record_ids(&self, out: &mut Vec<(u16, u64)>)

/// Appends the identity of every record a fire consumed since the last
/// call, in the order its action was pushed, and empties the collector.
#[cfg(test)]
pub(super) fn take_fires(&mut self, out: &mut Vec<(u16, u64)>)

/// The identities the fires of this state consumed, in push order.
#[cfg(test)]
fired: Vec<(u16, u64)>,

// src/engine/mod.rs
/// What `Gestures::record_ids` and `Gestures::take_fires` report; see
/// the KS-25 check of `engine::testing`.
#[cfg(test)]
pub(crate) fn gesture_record_ids(&self, out: &mut Vec<(u16, u64)>)

#[cfg(test)]
pub(crate) fn take_gesture_fires(&mut self, out: &mut Vec<(u16, u64)>)
```

`record_ids` chains `presses` (`(p.vk, p.seq)`) and `due_holds` (`(h.vk, h.seq)`) into the caller's vector, so the
harness reuses one allocation per step. `take_fires` drains `fired`, the `#[cfg(test)]` collector of `Gestures`, and
**the collector appends only where a fire pushes its action**:

| Site | Appends at | The identity it appends |
|---|---|---|
| `press` | `:196`, the `fire.push(double)` of a completed DoubleTap, and `:199`, the `fire.extend(deferred_tap)`, and there only when `deferred_tap` is `Some` | `earlier`, the record `:180` removed |
| `other_key_down` | `:346`, the `fire.push(tap)` | the record `:344` removed |
| `on_timer` | `:377`, the `fire.push(action)` of its own record | the due Hold `:361` removed, or the press `:368` removed |
| `fire_closed_windows` | `:401`, the `fire.push(tap)` | the record `:399` removed |
| `release` | `:285`, the `released.fired = Some(tap)` arm | `press`, the record `:249` removed |

Nothing is appended at a removal: not at `:180`, not at the due-Hold hand-offs `:205` and `:259`, not at `:249`, not
at the window re-arm `:273`, not at `(None, None)` `:286`, not at `:361`, `:368` or `:399`, and not in `forget` or
`clear` (`gestures.rs:422-447`). Three of those removals can end without a fire at all - `:368` is followed by
`timer_due()?` and `into_timer_action()?` (`:369-370`), and `:344` and `:399` remove before the pattern that decides
whether a waiting Tap exists - which is why the contract is the push and not the removal. The identity is read from
the record the site already holds, before the site's own move: `earlier` at `:180`, `press` at `:249`, `hold` at
`:361`, `press` at `:368` (before `into_timer_action` consumes the phase). In `other_key_down` and
`fire_closed_windows` the removal is the `if let` scrutinee, so a `#[cfg(test)]` local reads
`(self.presses[index].vk, self.presses[index].seq)` before it, and `on_timer` carries the identity in a
`#[cfg(test)]` local that only the two branches yielding `fired` set. A few `#[cfg(test)]` lines per site - the two
accessors, the collector and three locals - with no production path and no behaviour change.

Identity alone is not enough, and the cut does not claim it is. `seq` comes from `Ids::next_seq`
(`mod.rs:361-364`) and never repeats, and a press that becomes a due Hold keeps its `seq`
(`gestures.rs:259-264`); but a key-up that re-arms a DoubleTap window removes the old record and mints a new one
with a new `seq` (`gestures.rs:273-283`). A removed identity is therefore either a fire or a re-arm, and counting
removals would let the second fire of a re-armed press pass as the first fire of the next press. The collector
separates the two - a re-arm appends nothing - and the harness's press-number chain (8.3.3) carries the press
across the re-mint. Because the append is at the push, the collector's order is the decision's fire order as well;
the check does not rely on that either (8.3.3).

#### 8.3.2 The marker rewrite (`properties.rs`)

After a config's bindings are built (`with_alt_shift_blocker` `scenarios.rs:36`, `with_alt_shift_mask_only_blocker`
`:42`, or `crate::config::from_ron_str`) and before `Scenario::with_bindings` (`testing.rs:257`), every binding whose
`trigger` is `Tap`, `Hold` or `DoubleTap` gets

- `action = BindAction::Text(Arc::from(format!("ks-gesture-{n}")))`, with `n` its index in the list;
- `repeat = false` (the loader already rejects `repeat: true` on a deferred trigger, `binding.rs:121-128`).

Auto-blockers (`Binding::is_auto_blocker`, `binding.rs:174`), `Immediate` bindings, sequences and chords are
untouched, so the `Alt+Shift` blocker and `PressKey("Left")` stay what they are and `check_repeats_fire_only`
keeps its meaning. The rewrite lives in `properties.rs` only; no production code and no other test sees a marker.

Test `every_deferred_binding_gets_a_marker_of_its_own`: for all nine configs the marker texts are pairwise
distinct, no marker equals another binding's action, and the number of markers equals the number of deferred
bindings.

#### 8.3.3 The harness (`testing.rs`)

```rust
pub(crate) struct Step {
    pub(crate) label: String,
    pub(crate) suppressed: Option<bool>,
    pub(crate) masked: Option<bool>,
    pub(crate) fired: Vec<BindAction>,
    /// The tokens this step's decision asked for.
    pub(crate) armed: Vec<TimerToken>,
    /// The tokens whose timers this step ran.
    pub(crate) fired_tokens: Vec<TimerToken>,
    /// The identities the engine's gestures consumed by a fire in this
    /// step, in the order their actions were pushed.
    pub(crate) consumed: Vec<(u16, u64)>,
}

pub(crate) fn steps(&self) -> &[Step]

/// From now on, every gesture fire must name a press of its own: the
/// press it consumed must be gone after the step, and no press number
/// may appear twice among the fires (KS-25).
pub(crate) fn check_one_gesture_per_press(self, markers: Vec<(BindAction, Vec<KeySpec>)>) -> Self
```

- `armed` is filled in `key_event_of` from `decision.timers` before `start_timers` (`testing.rs:917-918`);
  `fired_tokens` is filled in `advance_ms` from `timer.token` (`testing.rs:628-635`); `consumed` is filled from
  `engine.take_gesture_fires(..)` just before the step is pushed. `push_step` (`:1005`) keeps its signature and
  **moves** all three vectors into the `Step` with `std::mem::take`, so the caller's fields are empty afterwards
  and the next step starts clean; a clone would leave the previous step's tokens in the next one. Pinned by
  `a_step_after_a_repeat_reports_no_armed_tokens`: a step whose decision armed nothing reports an empty `armed`,
  and the step after it reports only its own tokens.
- `Step` and its fields become `pub(crate)`, `last_step` (`:923`) becomes `pub(crate)`, `steps()` is new, and
  `properties::run` returns its final `Scenario` so that a test can read `steps()`.
- The check runs at the end of every step, inside `push_step`, and is off unless asked for. Its state is
  `records_seen: Vec<(u16, u64)>` (the snapshot taken after the previous step), `press_no: Vec<((u16, u64), u32)>`
  (identity to press number) and `fired_presses: Vec<(u32, BindAction)>` (press number to the first action that
  fired for it). `next_no` counts the key-down steps of the script from 0.

The algorithm, in order:

1. `after` = `engine.gesture_record_ids(&mut scratch)`; `gone` = the identities of `records_seen` that are not in
   `after`; `consumed` = `engine.take_gesture_fires(&mut vec)`, the identities the fire sites appended, in the order
   their actions were pushed.
2. `fires` = the step's `fired` actions that equal one of `markers`, in order. A step with no marker fire is not
   examined, whatever `gone` holds; only `records_seen`, the press numbers and `next_no` are updated.
3. For each fire in order, with the binding its marker names:
   - it **claims** the unclaimed identity of `consumed` whose `vk` one of the binding's `KeySpec`s accepts
     (`KeySpec::accepts`, used the same way at `gestures.rs:319`), taking the smallest press number and then the
     smallest `seq` when several fit; the claim holds for the rest of the step;
   - with no such identity the fire **fails**: it names no press of its own, and passing it would be the very hole
     C1 names. The message comes from the candidates among `records_seen` that the binding accepts - a candidate
     whose press number is already in `fired_presses` gives the already-fired message, otherwise a candidate still
     in `after` gives the still-waits message, otherwise the unresolved message;
   - with an identity claimed, that identity must not be in `after` (still-waits) and its press number must not be
     in `fired_presses` (already-fired); then `fired_presses.push((number, marker.clone()))`.
4. The identities of `consumed` that no fire claimed are the surplus. The developer records the largest surplus of a
   step in `impl.md`; above zero without a mutation it is a finding, never a tolerance.
5. Press numbers: every identity of `after` without a number gets one. On a key-down step that number is `next_no`
   and `next_no` grows by one. On any other step an identity whose `vk` lost exactly one identity and gained
   exactly one inherits the lost one's number (the DoubleTap window re-arming, `gestures.rs:273-283`); any other new
   identity takes the number of the last key-down step.
6. `records_seen = after`.

The check is the two clauses the ruling names: **no press number appears twice among the fires, and every fire
names a press of the key its binding names**. Nothing in it reads the k-th fire against the k-th identity.

The only bound is on the fires side: more than 8 marker fires in one step fail as a harness limit with
`"{label}: {n} gesture fires in one step; the harness examines at most 8"`. `gone` is never bounded, and the
developer records the largest `fires`, `consumed`, surplus and `gone` observed in `impl.md`.

Failure messages, exactly:

- unresolved: `"{label}: {fires} gesture fires but only {resolved} presses were resolved in this step; a press
  fires at most one of its Tap, Hold and DoubleTap (KS-25)"` - a fire that claims nothing and has no candidate that
  already fired or still waits, or a claimed identity that `records_seen` does not hold;
- still waits: `"{label}: {marker} fired for press {vk:#06X}/{n}, which still waits in the engine after the step;
  a press fires at most one of its Tap, Hold and DoubleTap (KS-25)"`;
- already fired: `"{label}: press {vk:#06X}/{n} already fired {first}; {marker} fired for it again; a press fires
  at most one of its Tap, Hold and DoubleTap (KS-25)"`.

The `key not named` message of revision 2 is gone: a fire can only claim an identity of a key its binding names, so
that assertion had no reachable failure - and it was the source of the false red in critique C2. Which branches are
exercised: the unresolved message by **P2**, the still-waits message by **P1**, the already-fired message by **P3**
(8.3.4). Two paths are defensive and unexercised by any mutation this lane plants: a *claimed* identity that is
still in `after`, and a claimed identity whose press number already fired; the third situation the unresolved message
names, a claimed identity that `records_seen` does not hold, is not a path at all because it cannot occur - every fire
consumes a record that existed before its call (`gestures.rs:171-404`) and the harness builds one step per key event
or per `advance_ms` (`testing.rs:624-645`, `:1005`), so no record is created and consumed inside one step and every
identity a fire site appends is one `records_seen` holds, with a press number in `press_no`. The developer says so
in `impl.md`

No positional correspondence is used, so no order of the engine can cross the check. `on_timer`
(`gestures.rs:355-379`) is the site that made the index pairing unsound: it removes its own record first (`:361`,
`:368`), fires the closed windows (`:376`, which push at `:401`) and pushes its own action last (`:377`), so the
order of the removals and the order of the pushes disagree. Appending at the push (8.3.1) makes the collector's order
the decision's fire order as well, and the check pairs by key and press number anyway, which is what removes the
dependence on that agreement. The sentence of revision 2 that handed the collector's order to the developer is gone:
the order is a property of this design, and a false red on a correct engine is a defect of the cut, not of the
collector.

Why this is the KS-25 rule and not a proxy: every fire in `gestures.rs` removes the record it belongs to and appends
that record's identity where it pushes the action - `press` (`:196`, `:199`), `other_key_down` (`:346`), `on_timer`
(`:377`), `fire_closed_windows` (`:401`), `release` (`:285`) - and a record is removed once. A fire therefore names
the press it consumed, and "no press number appears twice among the fires" is exactly "each press fires at most
one of its Tap, Hold and DoubleTap" (`book/src/audit.md:574`). A double fire leaves one fire that claims nothing
(P2) or that claims an identity of a press which already fired (P3); a Tap and a Hold of one press both firing
leaves the second without a press of its own. The press-number chain closes the one gap the identity leaves: a fire
on a re-armed window is attributed to the press the new record inherited. No auto-blocker can fire from `Gestures` -
`Binding::new_auto_blocker` builds an `Immediate` binding (`binding.rs:166`) - so every gesture fire of the nine
configs carries a marker and the surplus is zero on a correct engine.

#### 8.3.4 The property and its reds

```rust
#[test]
fn each_press_fires_at_most_one_of_its_gestures() {
    // The nine configs x 64 seeds, Strict mode, markers on, the check on.
}
```

The rule does not depend on focus changes or hidden events, so the dedicated property stays in Strict mode, which
already draws stalled timers (`properties.rs:369`): 576 scripts, about 0.7 s plus one small `Vec` snapshot per
step. The two press-symmetry properties also run with the markers and the check, in `Mode::Strict` and
`Mode::FocusWhole` at `SYMMETRY_SEEDS`: 10,008 more scripts, which is where the check meets focus changes and
hidden events. The other five properties stay marker-free and unchecked.

Test `two_keys_released_inside_their_windows_fire_once_each` pins the shape critique C2 traced, in `properties.rs`
next to the configs it uses (the marker rewrite and `CONFIGS` live there; `engine::scenarios` would need the rewrite
exported). Config `tap_double_tap` (`properties.rs:208-218`), Strict mode, markers on, the check on:

| # | Step | What the engine does |
|---|---|---|
| 1 | `down("CapsLock")` at +0 ms | press `seq 1` with Tap 200, Hold 400 and DoubleTap 300; the Hold timer at +400 ms |
| 2 | `down("LShift")` at +0 ms | `other_key_down` keeps the CapsLock press, whose key-down was swallowed (`gestures.rs:332-335`); press `seq 2` with Tap 200 and DoubleTap 300 and no Hold, so no timer |
| 3 | `advance_ms(50)` | nothing is due |
| 4 | `up("LShift")` at +50 ms | the Tap waits: `AwaitSecond { due: +300, deferred_tap: Some(the LShift Tap's marker) }` (`gestures.rs:271-284`); window timer `(LShift, 3, +300)` |
| 5 | `advance_ms(50)` | nothing is due |
| 6 | `up("CapsLock")` at +100 ms | the Hold term is not reached and the Tap waits: `AwaitSecond { due: +300, deferred_tap: Some(the CapsLock Tap's marker) }`; window timer `(CapsLock, 4, +300)` |
| 7 | `advance_ms(200)` to +300 ms | both window timers are due at the same instant and `take_due` hands out the one started first (`schedule.rs:64-73`): `on_timer(LShift, 3)` removes its own record (`:368`), `fire_closed_windows(+300)` (`:376`) removes the CapsLock record and pushes its Tap (`:401`), and the own action is pushed last (`:377`) |

Expected, and what the test asserts: the last step's fires are the CapsLock Tap's marker and then the LShift Tap's
marker; `consumed` is `[(0x0014, 4), (0x00A0, 3)]`; each fire claims the identity of its own key; the press numbers are
0 and 1, inherited by the re-armed records at steps 4 and 6, and they differ; the check passes. Under revision 2's
rule - append at the removal, pair by index - the same step is red with `... fired for a press of a key its binding
does not name`; the developer may reproduce that red by restoring both halves and records it in `impl.md`. It is
evidence, not a gate: the test's own job is to keep the two-key case green. The generator can draw this shape
(`properties.rs:307-371`: two presses, two key-ups, one advance), which is why it is pinned and not left to the seeds.

Test `the_marker_rewrite_changes_only_the_fired_actions` pins the oracle's soundness in both symmetry modes: for
each config and seeds 0..8, the same generated script runs twice, once with the plain bindings and once with the
markers, and the two `steps()` lists are compared element by element - `label`, `suppressed`, `masked`, the number
of fires, and `armed` / `fired_tokens` by `(slot, seq)`; the fires are compared after mapping a marker back to the
original action. Red on the parent: `steps()` does not exist (compile error). What it cannot show is that the check
detects a double fire: both runs are compared without the check, so P1, P2, P3 and M-REP are the only evidence for
that.

The repeat-taint check (the Phase 1 follow-up, `spec.md:40-42`, `3.4-core.md:97`): `Scenario` gains
`tainted: Vec<TimerToken>`; `key_event_of` pushes a step's `decision.timers` tokens into it when `what == "repeat"`;
`advance_ms` fails when a fired token is tainted and the step fires an action outside `repeat_fire_allowed`, with
`"{label}: fired {fired:?} from a timer armed on an auto-repeat; only {allowed:?} may fire on one"`; tokens armed
by such a step inherit the taint. It is switched on by `check_repeats_fire_only` (`:305`), so the existing property
`auto_repeats_fire_only_actions_that_repeat` (`properties.rs:444`) covers it without a new test.

Red-first, by mutation on the **C8 tree** - the tree that holds both the mutated lines and the tests that observe
the reds (the properties pass there, so the reds are demonstrated under the mutation, recorded in `impl.md` with
their real messages, and reverted):

- **P1**, the spec's example (`spec.md:84-85`): in `gestures.rs::release`, in the branch that leaves a Hold whose
  term has passed to its timer (`:254-267`), also set `released.fired = Some(action.clone())` before returning.
  Predicted red at that key-up step: the press only moved to `due_holds` (`:259-264`), no fire site appended, so the
  fire claims nothing, and its candidate is the press that is still in `after` - `... fired for press 0x00A0/7, which
  still waits in the engine after the step; a press fires at most one of its Tap, Hold and DoubleTap (KS-25)`. That
  is the only red P1 produces: `Scenario::fail` diverges there (`testing.rs:1096`), so the Hold's timer step never
  runs and no second message exists.
- **P2**, the window path, which P1 cannot reach: in `gestures.rs::release`, in the arm
  `(tap, Some((due, double, group)))` (`:271-284`), also set `released.fired = tap.clone()` before the re-arm.
  Predicted red at that key-up step, and there alone: the re-arm is not a fire site, so the fire claims nothing; its
  candidate is the old identity, which is no longer in `after` (the re-mint at `:273-283` gave the new record a
  fresh `seq`) and whose press number has not fired yet - the **unresolved** message, `{label}: 1 gesture fires but
  only 0 presses were resolved in this step; a press fires at most one of its Tap, Hold and DoubleTap (KS-25)`. The
  defect is caught at the step where it happens, so no later timer fire and no `Engine::reset` (`mod.rs:745`, which
  calls `gestures.clear()`) can hide it.
- **P3**, the owner of the already-fired branch: in `mod.rs:974`, replace `decision.fire.extend(released.fired);`
  with `decision.fire.extend(released.fired.clone()); decision.fire.extend(released.fired);`. Predicted red at the
  key-up step of a press whose Tap fires: the first copy claims the identity `:285` appended and records its press
  number, the second copy finds no unclaimed identity of its key, and its candidate is that same identity, whose
  press number is now in `fired_presses` - `{label}: press {vk:#06X}/{n} already fired {first}; {marker} fired for it
  again; a press fires at most one of its Tap, Hold and DoubleTap (KS-25)`. The developer records the real `vk`, `n`
  and marker text in `impl.md`.
- **M-REP**: change `mod.rs:777` from `if !was_repeat {` to `if true {`. On the parent no repeat arms a token
  (`:777` guards the arming block; `:860` and `:892` skip sequences and chords on a repeat), so this is the only way
  to make the taint check fire. Predicted red: a repeat arms a gesture, its timer fires a non-repeating action, and
  `auto_repeats_fire_only_actions_that_repeat` fails with the taint message (the on-key repeat check may fail
  first; either is the right reason).

### 8.4 C9: a scripted property for the swallowed repeat with no record (D10)

The path, all at `51ad7d8`:

- `KeyState::resync_modifiers` (`keys.rs:104-116`) takes a sided modifier from the OS and leaves its record
  `Unknown` (`keys.rs:58-59`), so the engine believes the key is held with no record;
- `KeyState::press` (`keys.rs:220-225`) then reports the next seen key-down of that key as an auto-repeat;
- `mod.rs:940-948` records such a repeat, when the bindings swallow it, with `mark_repeat_suppressed`
  (`keys.rs:244-248`);
- `mod.rs:986-987` with `take_blocked` (`keys.rs:283-291`) suppresses its key-up unless Windows has the key down.

Under **X4** (D10 reverted, no `mark_repeat_suppressed`) the record stays `Unknown`, the key-up passes, and Windows
gets a key-up whose key-down it never saw. The random modes never take this path (`3.4-core.md:97`;
`docs/ks-orch/p2-2.5-latency-trim/cut.md:1820-1823`: the 64-seed properties pass under X4), so D10 rests on one
scenario today.

The script, for each of the nine configs with `with_alt_shift_blocker` in front (`scenarios.rs:36-56`, the `Swallow`
blocker for `Alt+Shift`) and for 16 seeds (the seed picks the filler key and the delay):

| # | Step | Why |
|---|---|---|
| 1 | `down("LAlt")` | the blocker's other key, seen |
| 2 | `down_unseen("LShift")` | Windows has it down, the engine is not told; the note makes the next drain read the modifiers, which takes the flag (`testing.rs:425-427`, `:475-478`) |
| 3 | `down(filler)` then `up(filler)`, `filler` from the seed out of `"J"`, `"K"`, `"Space"`, `"A"`, `"F13"`, `"F14"`, `"F15"`, `"F16"`, `"CapsLock"` | a decided event of another key; Windows still has LShift down, so the check at `mod.rs:564-565` drops nothing |
| 4 | `advance_ms(d)`, `d` from the seed out of `0, 1, 20, 33, 49` | lets the read settle |
| 5 | `up_unnoticed("LShift")` | Windows has it up, nothing the daemon notices follows, so no read is due and the engine keeps the flag (`testing.rs:396-398`) |
| 6 | `down("LShift").expect_suppressed()` | the engine reads it as an auto-repeat with no record; the `Alt+Shift` blocker swallows it; D10 records `RepeatSuppressed` |
| 7 | `up("LShift").expect_suppressed()` | D10 suppresses the key-up; under X4 it passes and Windows gets a lone key-up |
| 8 | `up("LAlt")` | ends the script |
| 9 | `advance_ms(2000).expect_nothing_stuck()` | as `properties.rs:422` |

Checks on: `check_nothing_stuck` (`testing.rs:298`) and `check_no_lone_key_up` (`:326`). No markers and no gesture
check: this property reads suppression only. Cost: 9 x 16 = 144 short scripts, well under 0.2 s.

The order of steps 3 to 5 is load-bearing. A decided key event **after** `up_unnoticed` clears the stale flag
through `clear_released_modifiers` (`keys.rs:127-143`, called at `mod.rs:564-565`) and the property would no longer
take D10's path. The cut fixes the order; the developer does not reorder it.

Red-first with mutation **X4**: drop the `mark_repeat_suppressed` call at `mod.rs:945`. Predicted red: at step 7
`key_event_of` runs its lone-key-up check (`testing.rs:904`, `:922-925`) before `expect_suppressed` is applied, so
the failure is `scenario: up LShift at +N ms: Windows got a lone key-up of LShift`, under the context line
`config <name>, seed <s>, D10 script`. The developer records the real text in `impl.md` and reverts.

### 8.5 C10: a purity scan for the decision core

New test `the_decision_core_names_no_lock_thread_unsafe_log_or_clock` in the tests module of `src/engine/mod.rs`.

- Files: every `.rs` file directly under `src/engine`, minus `testing.rs`, `scenarios.rs` and `properties.rs`, which
  are `#[cfg(test)]` modules (`mod.rs:265`, `:268`, `:271`).
- Lines: `scan::code_lines(text)`, so comments, doc comments and string contents are out; the file's
  `#[cfg(test)] mod tests {` block is out through `scan::production_lines` (`scan.rs:108`).
- Forbidden tokens: `Mutex`, `RwLock`, `thread::`, `unsafe`, `log::`, `Instant::now`.
- One allowed line: the attribute `#![forbid(unsafe_code)]` (`mod.rs:251`), skipped by an exact comparison of the
  trimmed line.
- The doc lines that make the roadmap's `rg` acceptance unachievable (`mod.rs:31-32`, `schedule.rs:6`) are comments,
  so `code_lines` drops them; the source keeps them.
- Failure message: `"src/engine/<file>:<line>: names <token>"`, all sites joined by newlines.

Red-first: plant, one at a time, in `src/engine/keys.rs`: `let _ = std::sync::Mutex::new(0);`,
`let _ = std::thread::current();`, `unsafe {}`, `log::info!("x");`, `let _ = std::time::Instant::now();`. Each must
fail with the message above; the developer records the five reds in `impl.md` and reverts. If the scan is red on
the parent for a token that is really there, that is a finding: the developer reports it and adds no exception.

The roadmap acceptance line `book/src/roadmap.md:760` (`rg "Mutex|thread::|unsafe" src/engine` finds nothing) cannot
pass literally; this scan replaces it and the book sync rewrites the line (section 13, question Q3).

## 9. Design C: the Delay test (C11), the FU-1 guard (C12), the lexical helper (C1)

### 9.1 C11: the Delay deadline test

`core::executor::tests::a_delay_ends_within_a_few_ms_of_its_deadline` (`src/core/executor/mod.rs:1015-1035`) keeps
its three cases, `(wanted, count)` = `(5, 20)`, `(20, 20)`, `(50, 10)`, and its 5 ms median bound, and gains a retry:

- the whole measurement runs up to three times, and the test passes if **any** attempt has all three medians below
  5 ms;
- `gap >= wanted` (a Delay that ends early) stays a hard invariant in every attempt: lateness is noise, earliness is
  a defect;
- a new pure test `a_delay_plan_arms_the_timer_for_its_deadline` covers the logic without a clock: `arm` already
  takes `now` (`executor/mod.rs:491`), so a table of `(next, now)` pairs pins the `Arming` variant (`Due`, `Waiting`,
  `Idle`) and the deadline the timer is set for, with no waiting in the test.

Two alternatives are rejected. A looser real-clock bound would let a tick-granular (about 10 ms) timer pass, which
is the defect the test exists to catch. A fake clock alone cannot see the kernel timer. The retry keeps the bound
and removes the flake; the pure test covers the arithmetic.

Red-first with mutation **M-TICK**: in `DelayTimer::arm`, round the deadline up to the next multiple of 15.625 ms.
Predicted red: the real-clock test fails in all three attempts, with its own message (the developer pastes the real
text in `impl.md`), median lateness 5 ms or more. Acceptance: 20 consecutive runs of that one test on HEAD, listed
in `test_r1.md` (`spec.md:87`).

### 9.2 C12: the FU-1 guard

Today a main-thread panic outside a callback unwinds through the `Drop` of the executor guard (a bounded 2 s stop,
`executor/mod.rs:358-361` through `app.rs:63-67`) and of the watchdog (1 s, `watchdog/mod.rs:549-553`) while the
keyboard hook stays installed and no thread pumps, so every key event on the system waits for
`LowLevelHooksTimeout` (`spec.md:52-56`).

```rust
/// Removes the three hooks when `App::run` leaves by any path, a panic
/// included. It is declared after the executor guard, the watchdog and the
/// control window, so that it is dropped first.
struct HookGuard<'a, I: Installer> {
    hook: &'static KeyboardHook,
    installer: &'a I,
    armed: bool,
}

impl<'a, I: Installer> HookGuard<'a, I> {
    fn new(hook: &'static KeyboardHook, installer: &'a I) -> Self
    /// The hooks are removed by the caller; nothing is left to undo.
    fn disarm(&mut self)
}

impl<I: Installer> Drop for HookGuard<'_, I> {
    fn drop(&mut self) {
        // if armed: `self.hook.uninstall_with(self.installer)`, and
        // `log::warn!` on error. No panic in `drop`.
    }
}
```

`KeyboardHook::uninstall_with(&self, installer: &impl Installer)` (`keyboard_hook.rs:228`) is generic, so the guard
is generic over `I: Installer` and `keyboard_hook.rs` is not touched. `uninstall_with` swaps every handle out before
it removes it (`keyboard_hook.rs:225-253`), so a second call does nothing: the guard is safe on a path that already
uninstalled.

In `App::run` (`app.rs:185-326`):

- as the first statement after `hook.install()?` (`:245`), before `main.refresh_foreground()` (`:248`), before the
  `log::info!` at `:249` and before `listener.serve(control)` (`:259`):
  `let mut guard = HookGuard::new(hook, &installer::SYSTEM);`
- in the `listener.serve` failure branch (`:259-265`): the explicit `hook.uninstall()` stays, and `guard.disarm();`
  follows it;
- on the normal path: `hook.uninstall()?;` (`:316`), then `guard.disarm();`, then `drop(control_window)` (`:320`),
  `stop_watchdog(watchdog)` (`:321`), `executor.stop()` (`:322`) - today's order, unchanged.

Declaration order is the mechanism: `executor` (`:216`), `watchdog` (`:220`), `control_window` (`:235`), then the
guard. Rust drops locals in reverse declaration order, so on an unwind the guard runs first - hooks removed, then
the control window, then the watchdog, then the executor. `raised` (`:297`) and `_watcher` (`:276`) are declared
after the guard and drop before it; both are harmless there (a priority guard and the config watcher).

Latency: the guard is built after the hooks are installed and does nothing until `App::run` returns or unwinds. No
key-path work, no per-event allocation, no lock, no Win32 call before the exit.

Tests, all in the tests module of `src/core/app.rs`, none of which runs `App::run`:

| Test | What it does | Expected |
|---|---|---|
| `a_dropped_guard_removes_the_hooks_through_its_installer` | install a `KeyboardHook` through a `FakeInstaller` (`installer.rs:217-340`), build a `HookGuard` over it, drop the guard | the fake records the unhook calls and the hook's handles are gone |
| `a_disarmed_guard_removes_nothing` | the same, with `guard.disarm()` before the drop | no unhook call is recorded |
| `the_guard_removes_the_hooks_before_the_later_guards_drop` | in one scope: a recorder for the executor, a recorder for the watchdog, then the guard; each recorder reports the `FakeInstaller`'s call count when it drops | both report a count that already includes the unhook calls |
| `the_guard_is_declared_after_what_it_must_precede` | a source-shape scan of `src/core/app.rs` through `scan::code_lines` | `HookGuard::new(` is the next non-empty code entry after `hook.install()?`, comes after the declarations of `executor`, `watchdog` and `control_window`, and comes before `let ran = main.run(hook);`; `guard.disarm();` follows `hook.uninstall()?` on both paths |

The recorders are test-local structs that send their observation on an `mpsc::Sender` in `Drop`: no panic, no
`catch_unwind`, no global panic hook, nothing printed. The third test is the ordering proof - were the guard
declared before the recorders, they would report a count without the unhook calls.

Why there is no `#[ignore = "manual: ..."]` stub: no test build can run `App::run`. `hook.install()` reaches
`installer::SYSTEM`, whose `impl Installer for System` panics with `unreachable!` under test
(`installer.rs:176-215`), and the installer scan forbids `core::app` in `tests/` (`installer.rs:509`). The spec's
fallback (`spec.md:89-91`) has nothing to attach to, so the three unit tests, the scan and the code reviewer's check
replace it. Manual check M-C1 (`spec.md:94-95`) covers the normal path.

`CHANGELOG.md` gains under `## [Unreleased]` (`:12`) a **Fixed** entry: a main-thread panic removes the keyboard hook
before the bounded stops (roadmap 3.4, FU-1). It is the only user-visible change of this lane.

### 9.3 C1: the lexical helper

```rust
/// The code of every line of `text`: without its comments and without the
/// text of its string and character literals. Exactly one entry per source
/// line, in order; an entry is empty when the line holds no code.
pub(crate) fn code_lines(text: &str) -> Vec<String>

/// Every `.rs` file under `root/tests`, recursively, sorted; empty when
/// there is no `tests` folder.
pub(crate) fn integration_sources(root: &Path) -> Vec<PathBuf>

/// The numbers (from 1) of the lines of the block that opens at the first
/// line equal to `opening` once trimmed, right after a `#[cfg(not(test))]`
/// line, until its braces balance; `None` if there is no such block.
pub(crate) fn cfg_not_test_block(text: &str, opening: &str) -> Option<RangeInclusive<usize>>
```

The lexer rules `code_lines` implements, each pinned by a unit test in `src/scan.rs`:

- a line comment `//` runs to the end of the line, which covers `///` and `//!`;
- a block comment `/* ... */` may span lines and **nests**; its text is dropped and its newlines are kept, so line
  numbers stay right;
- a string `"..."` may span lines and honours `\` escapes; the quotes and the contents are dropped, as `code_of`
  drops them today (`scan.rs:37-59`);
- a raw string `r"..."`, `r#"..."#` (any number of `#`), and the byte and C forms `b"..."`, `c"..."`,
  `br#"..."#`, `cr#"..."#` end at the first `"` followed by the same number of `#`;
- a character literal `'x'`, `'\n'`, `'\''`, `'\u{1F600}'` and the byte form `b'x'` are dropped whole;
- a lifetime (`'a`, `'_`, `'static`) is **not** a character literal: a `'` followed by an identifier start that is
  not closed by a `'` after one character leaves the identifier as code;
- everything else is code;
- one entry per source line: a line inside a multi-line string or a block comment yields an **empty** entry,
  never a missing one, so `lines[i]` is the code of source line `i + 1` and an index computed on source lines stays
  valid. Pinned by `every_source_line_yields_one_entry` in `src/scan.rs`.

`code_of` (`:37`) is removed; `cfg_not_test_block` takes the text instead of lines and balances braces on code
lines; `rust_files` (`:13`), `scanned_sources` (`:27`), `doc_code_lines` (`:84`) and `production_lines` (`:108`) keep
their signatures. The two existing tests of `scan.rs` (`:132`, `:138`) stay, rewritten against `code_lines`.

Migrated in C1 (call sites at `51ad7d8`): `src/hook/installer.rs:350`, `:418`, `:425`, `:501`, `:519`, `:543` (its
`tests/` scan uses `integration_sources` instead of the flat `read_dir`); `src/platform/clipboard.rs:1048`, `:1440`,
`:1447`, `:1486`, `:1566` (its raw-line matching for `tests/` and doc fences stays, by design);
`src/data/sequence.rs:488`, `:522`, `:543`, `:545`; `src/logging/mod.rs` - `fn_lines` (`:297`) balances braces on code
lines and the hook-path scan (`:405-500`) tests code lines, while its own `rust_files` (`:270`), `tests_start`
(`:286`) and `names_the_log_crate` (`:318`) stay. Consequence, stated in the commit body: a `log::` that appears only
in a comment or a string of a hook-path function no longer fails that scan; a macro call or a `use log::` still does.
No line of the current tree changes verdict.

Not migrated, by design (FU-S1): `src/hook/keyboard_hook_callback.rs:1656` (used at `:1716` and `:1755`),
`src/system/system_function.rs:362` (used at `:378` and `:436`) and `src/hook/watchdog/mod.rs:2816` (used at `:2869`,
`:2886`, `:2914` and `:2944`) keep their own `non_test_lines`. Lane 4 (`p3-3.1-input-module`) replaces the paste
injection-site scan with its own `SendInput(` scan and is the natural place to absorb the two injection scans.

Red-first. The unit tests of `code_lines` do not compile on the parent (no `code_lines`): the compile red. The four
planted cases of the acceptance (`spec.md:82-83`) are the proof of the defect: with the parent's `code_of` and the
flat `read_dir(tests)` the installer scan stays **green** on each of them, and after C1 it is **red** on each. The
developer records, for each case, the parent's green and the HEAD red in `impl.md`:

| Planted call | Where | Why the parent misses it |
|---|---|---|
| a hook-installer call after a `'"'` character literal on the same line | a file the installer scan reads | `code_of` takes the `"` for the start of a string |
| a call after a string that spans several lines | the same | `code_of` works line by line |
| a call after a block comment | the same | `code_of` knows only `//` |
| a call in `tests/<dir>/<file>.rs` | a new nested integration test file | the scan reads `tests/` flat |

### 9.4 The red-first ledger

| # | Files | Red-first test | Predicted red |
|---|---|---|---|
| C1 | `scan.rs`, `installer.rs`, `clipboard.rs`, `data/sequence.rs`, `logging/mod.rs` | the `code_lines` unit tests; then the four planted installer cases | compile error on the parent; after C1 each planted call turns the installer scan red |
| C2 | `platform/message_loop.rs`, `platform/mod.rs`, `main_thread.rs`, `executor/mod.rs` | `only_the_message_loop_and_the_watchdog_wait`, `both_loops_wait_for_all_input_including_queued_input`, `the_main_loop_waits_once_and_never_sleeps` | the offenders `executor/mod.rs:736` and `main_thread.rs:824`; no `message_loop::wait(` line in either file; `MainThread::run` names `MsgWaitForMultipleObjectsEx(` once |
| C3 | `executor/mod.rs` | `a_close_posted_behind_a_wake_is_dispatched_without_more_input`, the executor twin on a test-owned thread, under M-FLAG on the C3 tree | `the WM_CLOSE posted behind a WAKE was not dispatched within 1 s` |
| C4 | `main_thread.rs` | the three one-line bodies written before the helpers | `error[E0599]: no method named 'send' found for struct 'MainThreadHandle'`, `error[E0425]: cannot find function 'answer' in this scope` |
| C5 | `executor/mod.rs` | none: a comment | N/A |
| C6 | `properties.rs` | `the_press_symmetry_properties_run_at_least_ten_thousand_scripts` | `the press-symmetry properties run 1152 scripts; roadmap item 3.4 asks for at least 10000` |
| C7 | `properties.rs` | none: C6's test turns green | N/A |
| C8 | `properties.rs`, `testing.rs`, `engine/mod.rs`, `engine/gestures.rs` | on the **C8 tree**: `each_press_fires_at_most_one_of_its_gestures` under P1, P2 and P3; `auto_repeats_fire_only_actions_that_repeat` under M-REP; `two_keys_released_inside_their_windows_fire_once_each`; `the_marker_rewrite_changes_only_the_fired_actions`; `a_step_after_a_repeat_reports_no_armed_tokens` | P1: `... fired for press 0x00A0/7, which still waits in the engine after the step; ...`; P2: `... 1 gesture fires but only 0 presses were resolved in this step; ...`; P3: `... press {vk}/{n} already fired ...; ... fired for it again; ...`; M-REP: the taint message; the neutrality test, the two-key test and the move test do not compile on the parent |
| C9 | `properties.rs` | on the **C9 tree**: `a_swallowed_repeat_with_no_record_keeps_its_key_up_from_windows` under X4, planted at `mod.rs:945` | `scenario: up LShift at +N ms: Windows got a lone key-up of LShift` |
| C10 | `engine/mod.rs` | on the **C10 tree**: `the_decision_core_names_no_lock_thread_unsafe_log_or_clock` with five names planted in `src/engine/keys.rs` | `src/engine/keys.rs:<line>: names <token>` for each |
| C11 | `executor/mod.rs` | on the **C11 tree**: `a_delay_ends_within_a_few_ms_of_its_deadline` and `a_delay_plan_arms_the_timer_for_its_deadline` under M-TICK | the real-clock test's own lateness message in all three attempts, median 5 ms or more; the pure test's assertion on the deadline `arm` sets (the developer pastes both real texts) |
| C12 | `core/app.rs`, `CHANGELOG.md` | the three guard tests and `the_guard_is_declared_after_what_it_must_precede` | compile error on the parent (no `HookGuard`); the scan finds no `HookGuard::new(` |

One criterion for every row: **the tree named holds both the mutation site and the test that observes the red.**
C1's planted calls: the C1 tree, which holds the plant and the migrated installer scan (the parent is the
before-observation, where they stay green). M-FLAG: the C3 tree, because I1 moved the executor's flag into
`wait_for_work`, which C3 adds, so neither the C2 tree nor the parent's `executor/mod.rs:740` holds the mutated line.
C6's count test: the C6 tree, which holds the test and still has `SYMMETRY_SEEDS = 64`. P1, P2, P3 and M-REP: the
**C8 tree** - the plants are in `gestures.rs` and `mod.rs`, which no earlier commit changes, and the tests that
observe them are C8's. X4: the **C9 tree**, which holds the plant at `mod.rs:945` and C9's property. C10's five
planted names: the **C10 tree**, which holds the plants in `src/engine/keys.rs` and C10's scan. M-TICK: the **C11 tree**,
because the retry that makes three attempts exists only there; the C10 tree's test makes one pass (`executor/mod.rs:1015-1035`),
so it cannot produce the row's red. C4's and C12's compile reds: the parent tree, which holds the planted call and no
helper. Every mutation is recorded in `impl.md` with its real message and reverted; the developer never leaves a
mutation in a commit.

## 10. Latency, bench and the Win32 surface

### 10.1 Latency of every addition on the key path

| Item | Effect on the key path |
|---|---|
| C1 lexical helper | none: `src/scan.rs` is `#[cfg(test)]` (`lib.rs:21-22`) |
| C2 shared wait and pump | none: the same `MsgWaitForMultipleObjectsEx` and the same `PeekMessageW` loop in the same order, both `#[inline]`; no new allocation, lock, Win32 call, timer or wake-up; the hook callbacks are dispatched by the same `DispatchMessageW` |
| C3 executor pin | none: a test |
| C4 handle helper | none: the request path runs on the IPC and watchdog threads; the same `try_send` and the same `PostThreadMessageW` |
| C5 R-7 comment | none |
| C6-C9 property net | none: `#[cfg(test)]` only; `Gestures::record_ids` and `Engine::gesture_record_ids` are `#[cfg(test)]` |
| C10 purity scan | none: a test |
| C11 Delay test | none: a test |
| C12 FU-1 guard | none before the exit: built after `hook.install()`, runs only in `Drop` |

No new dependency, no new Cargo feature, no new hook or raw-input registration, no change to `hook::installer`.

### 10.2 Bench plan

The bench is counted apart and never as a pass. It is an ignored test, and the tester runs it, exactly as in lane 1:
three runs on the parent and three on HEAD in one session, with the commands of `CLAUDE.md`; no owner presence is
required (`answers.md` Q5). The developer only lists the commands in `impl.md`.

Rows, three runs each on P (`51ad7d8`) and on H (HEAD), median of the p50s and the largest p99:

| Row | Rule | Source |
|---|---|---|
| R7 | H p50 <= P p50 + 20 us; p99 <= 1.5 x P p99 + 50 us | D10, `docs/ks-orch/p2-2.2-timers/cut.md:179-194` |
| R8 (`KS_BENCH_LOAD=1`) | the same rule as R7 | D10 |
| R13 | H R13 p50 <= H R7 p50 + 20 us | D14, `docs/ks-orch/p2-2.3-control-window/cut.md:392-414` |
| R14 | H R14 p50 <= H R14c p50 + 300 ns; p99 reported, not gated | `docs/ks-orch/p2-2.4-watchdog/cut.md:977-1001` |
| R14c | the reference of R14 | same |
| R15 | evidence only | same |
| R12 | the reference of R16: reported, no regression against P | `src/bench.rs:53-54` |
| R16 | H R16 p50 <= H R12 p50 + 20 us, with R12 in the same run; p99 reported, not gated | 2.5, ruling L3, `src/bench.rs:82-90` |
| R11's witness term | reported, unchanged | 2.3 |
| R19 family | p99 <= 100 us on H; p50 against this lane's own parent by D10's R4 rule; a row that did not exercise the title path is reported as **NOT MEASURED** and excluded from every gate, and the tester reports that status explicitly | `p3-3.5-budget-bench/results.md`; lane 1, ruling I3, `p3-3.5-budget-bench/rulings.md:34-38` |
| every other row | no regression | CLAUDE.md |

This lane sets no new latency bound, so it adds no row and needs no diagnostic probe. It changes no key-path code,
so every row is expected to sit inside the noise; a breach is a defect unless the results report explains it.

### 10.3 The Win32 surface of this lane

| API | `windows` 0.62 path | Feature | Thread | Error handling | Doc |
|---|---|---|---|---|---|
| `MsgWaitForMultipleObjectsEx` | `windows::Win32::UI::WindowsAndMessaging` | `Win32_UI_WindowsAndMessaging` (`Cargo.toml:45`) | the thread that owns the queue: main and `action-executor` | each loop keeps its own `WAIT_FAILED` branch (main returns `Err`, the executor logs and returns `End::Died`) | https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-msgwaitformultipleobjectsex |
| `PeekMessageW` | same | same | same | the loop tests the return value; `WM_QUIT` is tested first | https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-peekmessagew |
| `TranslateMessage` | same | same | same | the result is ignored, as today | https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-translatemessage |
| `DispatchMessageW` | same | same | same | the result is ignored, as today | https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-dispatchmessagew |
| `HANDLE`, `WAIT_EVENT`, `WAIT_OBJECT_0`, `WAIT_FAILED` | `windows::Win32::Foundation::{HANDLE, WAIT_EVENT, WAIT_OBJECT_0, WAIT_FAILED}` | `Win32_Foundation` (`Cargo.toml:42`) | - | - | - |
| `UnhookWindowsHookEx` (through `uninstall_with`, unchanged) | `windows::Win32::UI::WindowsAndMessaging` | same | the installing thread only (KS-01) | the guard logs a warning and does not panic in `drop` | https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-unhookwindowshookex |

No new API is introduced: the lane moves two existing call sites behind one function and adds a guard that calls
an existing one.

## 11. Acceptance mapping

| Acceptance | Where it is met |
|---|---|
| `spec.md:73-75`: outside tests `MsgWaitForMultipleObjectsEx(` only in `message_loop.rs` and `watchdog/mod.rs`; the rewritten scans fail on a planted sleep, a second wait and a broken E5 order | C2: `only_the_message_loop_and_the_watchdog_wait`, `the_main_loop_waits_once_and_never_sleeps`, the two rewritten shape scans, `macros_never_sleep_or_block_in_a_wait` |
| `spec.md:76-77`: the executor pin, red with the flag removed, the main loop's twin green | C3, mutation M-FLAG on the C3 tree |
| `spec.md:78-79`: the three handle tests stay green, each error path keeps its test | C4 |
| `spec.md:80-81`: the purity scan, red when one name is planted | C10 |
| `spec.md:82-83`: the installer scan red on the four planted cases | C1 |
| `spec.md:84-86`: at least 10,000 symmetry scripts; the timer-fire check red under a planted double fire; the D10 case red under X4; the `engine::properties` run time stated for parent and HEAD | C6, C7, C8 (P1, P2, P3, M-REP), C9 (X4); the timings go into `impl.md` |
| `spec.md:87-88`: the Delay test passes 20 runs in a row and still fails on a planted tick wait | C11; the 20 runs are manual check M-B2 |
| `spec.md:89-91`: the uninstall is recorded before the executor's and the watchdog's stops | C12's third test and its scan; the `#[ignore]` fallback is not expressible (section 9.2) |
| `spec.md:92-93`: the bench rows within the rules, no other row regresses | section 10.2, manual check M-B1 |
| `spec.md:94-95`: manual M-C1 | section 12 |
| `spec.md:96`: the gate is green | section 12, M-B3 |
| `spec.md:98-100`: no new call, allocation, lock, Win32 call, timer or wake-up on the key path; the added test time is stated | section 10.1; the test time is in 8.2 and in `impl.md` |
| `spec.md:102-105`: README, CHANGELOG, the book-sync list with `file:line` | section 13 |
| `roadmap.md:760` (1): `rg "Mutex|thread::|unsafe" src/engine` finds nothing | replaced by C10's purity scan; the sentence is rewritten at the book sync (Q3) |
| `roadmap.md:760` (2): all regression tests from the earlier items pass | the gate on HEAD; the lane changes no expectation of an existing test |
| `roadmap.md:760` (3): 10,000 scenarios hold "a suppressed key-down implies a suppressed repeat and key-up" | C6 and C7: `every_press_is_suppressed_or_passed_as_a_whole` and `every_press_is_suppressed_or_passed_as_a_whole_across_focus_changes` at 10,008 scripts |
| `roadmap.md:760` (4): with a counting allocator `Engine::on_key` does not allocate | **not this lane**: lane B (`3.4-core.md:237`, `:451`) |

## 12. Manual checks

- **M-C1** (owner, later batch, `spec.md:94-95`): start the daemon, type, `swch off` / `swch on`, run a `Sequence`
  with a `Delay`, a `Launch` and an `OpenUrl`: nothing hangs, the macros run, the keys stay normal. This is the only
  manual check of behaviour; the FU-1 panic path is proven by C12's tests and scan and cannot be exercised by hand
  without killing the daemon.
- **M-B1** (the tester; no owner presence required, `answers.md` Q5): the bench of section 10.2, three runs on P and
  on H in one session, with the comparison table in the results report. Counted apart, never as a pass. The tester
  reports the status of every R19 row explicitly: a row that did not exercise the title path is **NOT MEASURED** and
  excluded from every gate (lane 1, ruling I3), never silently skipped.
- **M-B2**: 20 consecutive runs of `cargo test --locked --lib core::executor::tests::a_delay_ends_within_a_few_ms_of_its_deadline -- --exact`
  on HEAD, listed in `test_r1.md`.
- **M-B3**: the three gates on HEAD (`cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`,
  `cargo test --locked`) and `mdbook build book -d <orch>/p3-3.4-groundwork/book` as a link check; the lane does not
  edit the book.
- The lane adds no ignored test. The ignored tests that exist are listed by the suite and are not run.

## 13. Docs and the book sync

- `README.md`: the module tree gains `platform/message_loop.rs` (C2, with the file it names).
- `CHANGELOG.md`: `## [Unreleased]` (`:12`) gains one **Fixed** entry, the FU-1 guard (C12). Nothing else in this lane
  is visible to a user or in the config, so there is no other entry and no `default_config.ron` change.
- `impl.md` carries the book-sync list, which the phase book sync applies:
  - `book/src/roadmap.md:1008` - the Phase 1 harness row: timer fires are attributed to their press, repeats are
    checked through a timer chain;
  - `book/src/roadmap.md:1020` - R-7, closed;
  - `book/src/roadmap.md:1021` - the shared wait and pump, closed;
  - `book/src/roadmap.md:1025` - `MainThreadHandle::reload` and its two siblings share `send` and `answer`;
  - `book/src/roadmap.md:1035` - FU-1, closed;
  - `book/src/roadmap.md:1040` - the lexical installer scan, closed;
  - `book/src/roadmap.md:1043` - the D10 property coverage: the scripted property of C9;
  - `book/src/roadmap.md:760` - the acceptance sentence `rg "Mutex|thread::|unsafe" src/engine` is replaced by the
    purity scan (Q3);
  - `book/src/architecture.md:26-30` (module table) and `:126-196` (thread model): `platform/message_loop.rs` and the
    one wait and pump of the two loops;
  - `book/src/gaps.md:245` (test-coverage note) and `:280-289` (what no test exercises), where they name the
    executor's `MWMO_INPUTAVAILABLE` or the property coverage.
- The lane edits no book page.

## 14. Follow-ups (neighbouring defects, not in this lane)

- **FU-W1**: `src/logging/writer.rs:228-230` still describes when `counters::summary` warns; lane 1 made it warn when
  a warning counter is non-zero **or** `longest_callback >= SLOW_CALLBACK` (`src/logging/counters.rs:295`). A
  one-line comment fix in a file this lane does not otherwise touch.
- **FU-P1**: the load-time warning the audit suggests for a Tap and a Hold with different terms on one combo
  (`book/src/audit.md:574`, `:581`). Lane A adds the three warnings (`3.4-core.md:164`), so this lane does not.
- **FU-S1**: the three scans that keep their own line-based `non_test_lines`:
  `src/hook/keyboard_hook_callback.rs:1656` (used at `:1716` and `:1755`), `src/system/system_function.rs:362`
  (used at `:378` and `:436`) and `src/hook/watchdog/mod.rs:2816` (used at `:2869`, `:2886`, `:2914` and `:2944`).
  Lane 4 (`p3-3.1-input-module`) replaces the paste injection-site scan with its own `SendInput(` scan and is the
  natural place to absorb the two injection scans; this lane leaves all three alone.
- **FU-S2**: `src/hook/watchdog/mod.rs` keeps its own wait and ranged pump; folding it into `message_loop` is
  possible later, with its own timing argument.
- **FU-S3**: `scan::code_lines` is line-oriented; a call built by macro concatenation stays out of reach of every
  scan. Worth a note in `p3-3.1-input-module`.

## 15. Questions for the orchestrator

None blocks the lane; each carries a recommendation.

- **Q1. The KS-25 oracle adds `#[cfg(test)]` accessors and a `#[cfg(test)]` fire collector to the engine**
  (`Gestures::record_ids`, `Gestures::take_fires`, `Engine::gesture_record_ids`, `Engine::take_gesture_fires`),
  and lane B rewrites `gestures.rs` entries to indices and handles. Recommendation: accept. A few `#[cfg(test)]` lines per site - the two accessors, the collector and three locals -
  with no production path; lane B already edits `gestures.rs`, so the conflict is one hunk and lane B keeps the
  accessors and the collector.
- **Q2. The added test time.** `engine::properties` goes from 4.37 s to about 17 to 19 s under `--test-threads=1` on
  the parent's machine (section 8.2). Recommendation: accept. The seed count is the only knob, and it must stay at or
  above 556.
- **Q3. The roadmap acceptance line `book/src/roadmap.md:760`** cannot pass literally (`mod.rs:31-32`, `mod.rs:251`,
  `schedule.rs:6`). Recommendation: the phase book sync rewrites that sentence to name the purity scan; the lane does
  not edit the book.
- **Q4. FU-W1, the stale comment in `src/logging/writer.rs`.** Recommendation: leave it a follow-up; a one-line commit
  in a file this lane does not otherwise touch is scope creep.
- **Q5. Who runs the bench.** Ruled by `answers.md` Q5: the tester runs it, exactly as in lane 1 - three runs on the
  parent and three on HEAD, one session, the commands of `CLAUDE.md` - and no owner presence is required; the
  developer only lists the commands in `impl.md`.

## 16. Cut readiness checklist

| Item | Tick |
|---|---|
| Every cited KS issue read in `audit.md`, its scenario reproduced as a test or a manual check | yes: KS-25 (`audit.md:570-583`) is reproduced by C8's property, on top of the 235 scenarios |
| Every book reference re-located to `file:line`, or marked gone | yes: section 4 and section 13 |
| Goal, non-goals and later items that depend on this one | yes: sections 1 to 3 |
| Every decision has a rationale and rejected alternatives | yes: sections 2, 7.1, 8.3.1, 9.1, 9.2, 9.3 |
| Owner decisions respected | yes: no config, action, logging or licence change; the marker rewrite is test-only and forces `repeat: false`, which the loader already requires on a deferred trigger |
| The thread is named for every new code path; nothing heavy in the LL callback | yes: `message_loop::wait` and `pump` run on main and on `action-executor`; `HookGuard::drop` runs on main at exit; nothing new runs in the callback |
| Install, uninstall and timers on the main thread or marshalled there | yes: the guard's `uninstall_with` runs on the installing thread (KS-01); no new install or timer |
| Every new `SendInput` path carries the sentinel | N/A: no new injection path; the marker actions are compared in tests and never carried out |
| Sided and unsided modifiers handled consistently | yes: the D10 script uses the sided names the harness maps (`testing.rs:167-177`), and the fire-to-press match uses the engine's own `KeySpec::accepts` |
| Reload, `swch off`/`on`, foreground change and shutdown during a pending gesture covered | yes: the KS-25 check runs in `push_step`, so every reset, reload and signal step is checked too |
| Atomic orderings stated for new shared state; no new `static mut` | yes: no new shared state; `message_loop` is stateless, the guard is a local, the accessors append into the caller's vector and the fire collector is `#[cfg(test)]` state of `Gestures` |
| No new module cycle; logic in `engine`, reachable by scenario tests | yes: `platform::message_loop` imports only `windows`; the KS-25 rule stays a test check, not engine logic |
| Each API has its `windows` path, feature check, threading, error handling and doc link | yes: section 10.3; the wait types are `windows::Win32::Foundation::{HANDLE, WAIT_EVENT, WAIT_OBJECT_0, WAIT_FAILED}` with feature `Win32_Foundation` (`Cargo.toml:42`) |
| Elevation, UIPI, pipe DACL and token inheritance considered | N/A: no new process, pipe or token; the guard needs no privilege change |
| Red-first with an exact predicted red | yes: section 9.4, which names the tree each mutation runs on |
| Tests run through `Engine::on_key`/`on_timer`, `Env` and a fake clock; nothing installs a hook or injects input | yes: `Scenario` and `FakeEnv` for the properties, `FakeInstaller` for the guard, the executor's own queue for the pin |
| Every test that needs real Win32 is `#[ignore = "manual: ..."]` and listed | yes: the lane adds none; the pin test needs no hook and no injection, and the executor's real-thread tests already run in the suite |
| Every commit passes fmt, `clippy -D warnings` and `test --locked`, except the declared red commit | yes: section 6 |
| Commit order bisects; README, default config and CHANGELOG ride with the commit that changes the meaning | yes: `README.md` in C2, `CHANGELOG.md` in C12, no `default_config.ron` change |
| Every acceptance line of the roadmap item maps to a test or a manual check | yes: section 11 |
| Every question has a recommendation | yes: section 15 |

CUT READY
