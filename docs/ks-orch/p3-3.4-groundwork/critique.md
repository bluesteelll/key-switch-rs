# Architecture critique: p3-3.4-groundwork / roadmap item 3.4 "Core groundwork" (round 1)

Verdict: CHANGES_REQUESTED (Critical 1, Important 2, Minor 10)

Plan: `<orch>/p3-3.4-groundwork/cut.md` (961 lines, twelve commits C1-C12, `CUT READY`)
Code read at: `master` `51ad7d86cc5f17d53909a2f34613b2612d47338b`, working tree clean
Inputs read: `spec.md`, `answers.md`, `OWNER-DECISIONS.md`, `<orch>/p3-3.5-budget-bench/{rulings,results}.md`,
`CLAUDE.md`, and the tree at `51ad7d8`.

## What I checked, and how

Every claim below was traced in the tree at `51ad7d8`, not taken from the cut. The anchors of the
cut's re-anchoring table (section 4) are accurate wherever I checked them - about thirty of them,
including `main_thread.rs:824`/`:832`/`:836`/`:1021`, `executor/mod.rs:736`/`:765`/`:1939`/`:1015`,
`app.rs:245`/`:259`/`:309`/`:316`/`:320`/`:321`/`:322`, `keyboard_hook.rs:160`/`:228`,
`properties.rs:377`/`:398`/`:422`/`:425`/`:444`, `testing.rs:257`/`:298`/`:305`/`:326`/`:396`/`:425`/
`:475`/`:624`/`:904`/`:922`/`:959`/`:1005`, `mod.rs:945`/`:972`, `scan.rs:13`/`:27`/`:37`/`:64`/`:84`/`:108`,
`logging/mod.rs:270`/`:286`/`:297`/`:318`. That is a well-prepared cut and it is why the findings below
are few and narrow.

Topics walked with no finding: hook-thread budget (nothing new runs in the callback; `record_ids` and
`gesture_record_ids` are `#[cfg(test)]`; `HookGuard::drop` runs at exit on main), thread affinity (the guard's
`uninstall_with` runs on the installing thread, KS-01 holds; the watchdog keeps its own wait and ranged
pump), matching model (untouched), suppression lifetime (untouched; the D10 script is traced below),
config and hot reload (no schema change, no `default_config.ron` change), IPC and elevation (no new
process, pipe or token), input synthesis (no new `SendInput` path; the marker actions are compared, never
carried out), atomics (no new shared state), module cycles (`platform::message_loop` imports only
`windows`), and the commit map (touch sets and commit subjects agree; no gap and no overlap; `README.md`
with C2, `CHANGELOG.md` with C12, no book edit, no new dependency).

## The orchestrator's eight checks, in short

| # | Check | Result |
|---|---|---|
| 1 | `windows` 0.62 import of `WAIT_EVENT`/`WAIT_OBJECT_0`/`WAIT_FAILED` | **Verified**: all three are in `windows::Win32::Foundation` (`windows-0.62.2/src/Windows/Win32/Foundation/mod.rs:10484-10487`), already imported that way at `src/hook/main_thread.rs:81`. The cut's feature column is wrong - see **M7**. |
| 2 | Soundness of the KS-25 oracle | **Unsound for Tap + DoubleTap** - the record identity is re-minted at the key-up that opens a window. **C1**. |
| 3 | 10,000-script floor (556 seeds) and the growth to about 15 s | **Correct**: `CONFIGS` is `[Config; 9]` (`properties.rs:126`), so 2 x 9 x 556 = 10,008 and 556 is the floor; the generator is seeded per (seed, config) at `properties.rs:377`, so seeds 0..63 are unchanged; 4,032 scripts at 1.08 ms today, 12,888 after C7, about 13.9 s - consistent with the ruled "about 15 s". |
| 4 | The three loops through the shared wait and pump | **Sound**: main's `pump` (`main_thread.rs:1021-1040`) and the executor's (`executor/mod.rs:765-789`) differ only in the return type and the log line, which the cut preserves; the closing mode goes through the same wait; `WM_QUIT` still becomes `ending.get_or_insert(Ending::new(End::Died))`. Two wording hazards: **M9**, **M10**. |
| 5 | Bench plan | Rows exist (`bench.rs:1786`, `:1790`, `:1831`, `:1836`, `:1841`, `:1846`, `:1851`, `:1871-1887`); the R19 rule matches `rulings.md` M2 and `results.md`; no new bound, so no diagnostic row is needed. Two defects: **I2**, **M1**. |
| 6 | Commit map C1-C12 | **Sound**, with one ledger error: **M8**. `M-FLAG`, `P1`, `M-REP`, `X4`, `M-TICK` are each named with a predicted red; C4's refactor is behaviour-identical (traced against `main_thread.rs:602-659`). |
| 7 | Uninstall guard and its seam | **Sound in substance**: `uninstall_with` (`keyboard_hook.rs:228-253`) swaps each handle out before removing it, so a second call is a no-op; `impl Installer for System` is `unreachable!` under test (`installer.rs:167-190`), so no test build can reach `App::run`; the declaration order in `app.rs` gives guard -> control window -> watchdog -> executor. One placement gap: **M6**. |
| 8 | The lexical scan helper | **Rule set is adequate** (character literals, lifetimes, multi-line and raw strings, nesting block comments). Three gaps: **M3**, **M5**, and **M2**. |

## Critical (implementation must not start)

### C1. The KS-25 oracle cannot fail for a Tap that fires at its key-up and also waits for its DoubleTap window

Where: cut section 8.3.1 ("Identity is stable ... a record that only changes phase is not seen as
consumed"), section 8.3.3 step 1 (`consumed` = the identities of `records_seen` that are not in `after`) and
its claim that "each fire consumes a distinct record" is "exactly" KS-25; `src/engine/gestures.rs:261`
(`seq: press.seq` - the due-Hold transition keeps the number) against `src/engine/gestures.rs:276`
(`phase: Phase::AwaitSecond { ... }` on a `Press` pushed with the `seq` **parameter**);
`src/engine/mod.rs:961-972` (`on_key_up` takes a fresh `self.ids.next_seq()` and passes it to
`gestures.release`); the module doc of `gestures.rs` ("A press that goes on to wait for its DoubleTap
window takes a new number").

Problem: the cut's soundness argument is built on the due-Hold transition, which does preserve the
identity. The DoubleTap transition does not: `release` removes the held press `(vk, press.seq)` and
pushes a new `Press` with the key-up's own `seq`. The oracle sees the old identity disappear and a new
one appear, so it records a **consumption with no fire** at exactly the step where a Tap + DoubleTap
press is most likely to double-fire. The two transitions are asymmetric, and the cut generalises from
the wrong one.

Consequence: a group `Tap(200) + DoubleTap(300)` on F13. Press F13, release at 80 ms. With the
regression "the Tap fires at the key-up *and* stays in the window" (a KS-25 double fire, and the shape
lane B's rewrite of `gestures.rs` to indices and handles could easily reintroduce):
- key-up step: `consumed` = `{(F13, seq1)}` (the old identity), `fires` = 1 (the Tap marker) - a system
  of distinct representatives exists - **green**;
- the window closes: `consumed` = `{(F13, seq2)}`, `fires` = 1 - **green**.
The Tap fired twice from one press and the property never goes red. `P1` (the cut's own red) passes
only because the due-Hold path keeps the `seq`; nothing in the plan demonstrates a red for the
window path. The property net that this lane exists to build - the gate for lanes A, B and the rest of
3.4 - would then ship a doubled Tap (a doubled `SwitchLanguage`, a doubled `Text` macro) to the owner's
desktop in a later lane, with the net green.

Confidence: CONFIRMED (traced in `gestures.rs::release`, `engine/mod.rs::on_key_up` and the cut's
algorithm; the mutation is the two-line change `released.fired = tap.clone()` in the
`(tap, Some((due, double, group)))` arm).

Breaks: KS-25 (`book/src/audit.md:570-583`), spec item 5, and the lane's stated purpose ("the safety
net for the five engine-changing lanes after it").

What is needed: the oracle must not be able to satisfy a fire with a record that was removed without
one. Either the identity must survive the re-arming, or the check must distinguish "removed by a
fire" from "removed without a fire" (cancellation in `other_key_down`, the stale-press replacement in
`press`, `forget`, `clear`, and the window re-arming), so that a spare record cannot absorb a spurious
fire. Whatever is chosen, the cut must show a **red** for the window path as well as for `P1`, and must
say what the neutrality test `the_marker_rewrite_changes_only_the_fired_actions` does and does not
establish: it compares two runs of the same script and therefore cannot show that the check detects a
double fire at all.
## Important (must be resolved; options may be discussed)

### I1. The executor pin (C3) waits for something that cannot happen: a thread message has no window procedure

Where: cut section 7.4, steps 2 and 3 ("post the executor's `WAKE` (`executor/mod.rs:83`) to its thread id,
then post a second **thread** message behind it" / "wait, bounded by 2 s, for the second message's
**window procedure** to run"); the twin it copies, `src/hook/main_thread.rs:1382-1435`, which posts
`PostMessageW(Some(hwnd(window)), WM_CLOSE, ...)` to a `message_only_window()` created **on the loop
thread** inside the spawned thread; `src/core/executor/mod.rs:317-350` (`Executor::start` spawns
`run_executor` with no test hook) and `:765-789` (the executor's `pump`).

Problem: a message posted with `PostThreadMessageW` has `hwnd == NULL`, and `DispatchMessageW` does
nothing with it - there is no window procedure to run. Step 3 can therefore never observe the second
message, so the test as written is red on the parent and on HEAD, not only under `M-FLAG`. The main
twin works because its second message is a *window* message to a window that belongs to the looping
thread; with `Executor::start` the test has no way to create such a window on the executor's thread at
all.

Consequence: either C3 blocks the lane with a false red, or the developer replaces the observation with
something weaker until `M-FLAG` no longer fails it - and then the acceptance bullet
(`spec.md:76-77`, "red with the flag removed") is met on paper while the executor's
`MWMO_INPUTAVAILABLE` stays unpinned for the five lanes that follow. A thread that pumps a window it
does not own would also be the KS-01 shape this project has already paid for once.

Confidence: CONFIRMED (the cut's own wording; the twin's use of `PostMessageW`; `Executor::start`'s
signature).

Breaks: spec acceptance 2; R3 / thread ownership of a pumped window.

What is needed: the cut must name the observable second message and say how its receiver comes to
exist on the executor's own thread (or name another observation that distinguishes "dispatched" from
"still queued"), and the predicted red under `M-FLAG` must be stated for that construction. Options are
the architect's; a direct call of the loop on a thread the test owns is one, and it is not the only one.

### I2. The bench plan keeps the recommendation that binding answer Q5 overruled, and gives a wrong reason

Where: cut section 10.2 ("It is an ignored test, so a human runs it: the owner, or the tester with the
owner present. The developer lists the commands in `impl.md` and does not run them (`cargo test
--release` builds the daemon with its `requireAdministrator` manifest, and the lane's safety rules
forbid running it)"), section 12 `M-B1`, section 15 `Q5`; `answers.md` Q5 ("**The tester runs it, exactly
as in lane 1:** 3 runs on the parent and 3 runs on HEAD, one session ... No owner presence is
required"); `Cargo.toml:20-33` (the elevated harness is built only with `--all-targets`, `--bins` or
`--bin`; the bench command selects `--lib`).

Problem: the orchestrator answered Q5 against the architect's recommendation, and the cut still
carries the recommendation in three places. The stated reason is also false for the bench command:
`cargo test --release --locked --lib bench::latency_bench` builds the library harness, not the
elevated daemon, and lane 1's tester ran it that way (`p3-3.5-budget-bench/results.md`).

Consequence: the tester reads `M-B1`, waits for the owner or declines, and the lane's bench acceptance
(`spec.md:92-93`) stalls; `impl.md` would record a reason that is not true, and a later lane could
inherit it.

Confidence: CONFIRMED.

Breaks: `answers.md` Q5 (binding for this lane), spec acceptance "Bench".

What is needed: `M-B1`, section 10.2 and section 15 must name the tester as the runner with no owner
presence, and the manifest argument must go.

## Minor (improvements, not blockers)

### M1. R16's rule in the bench table is not the rule the tree and CLAUDE.md state

Where: cut section 10.2, row R16 ("declared evidence row; a breach of H p50 <= P p50 + 20 us must be
explained | 2.4, ruling L2"); `src/bench.rs:85-90` ("Gated since roadmap item 2.5 (ruling L3, which
supersedes the declared row of ruling L2): its p50 stays within R12's p50 plus 20 us; its p99 is
reported"); CLAUDE.md's bench rules ("R16 p50 <= R12 p50 + 20 us, ruling L3"); R12 exists
(`src/bench.rs:1816`).

Problem: R16 is a gated row compared **within HEAD** against R12, not an evidence row compared against
the parent, and the cut cites the superseded ruling.

Consequence: the tester applies the wrong comparison, and the acceptance bullet "R16 within the
CLAUDE.md rules" is not met as written; a real R16 regression relative to R12 could be reported as
explained.

Confidence: CONFIRMED.

Breaks: CLAUDE.md bench rules, spec acceptance "Bench".

What is needed: the row must state `R16 p50 <= R12 p50 + 20 us` on HEAD with R12 in the same run, and
p99 reported.

### M2. Nothing pins that the shared helper itself waits exactly once

Where: cut section 7.3, `only_the_message_loop_and_the_watchdog_wait` ("every code line naming
`MsgWaitForMultipleObjectsEx(` is in `src/platform/message_loop.rs` or `src/hook/watchdog/mod.rs`"),
`the_main_loop_waits_once_and_never_sleeps` (reads `MainThread::run` only) and the executor's
`macros_never_sleep_or_block_in_a_wait` (`src/core/executor/mod.rs:1939`, whose file list is
`executor/mod.rs`, `executor/paste.rs`, `executor/runs.rs`, `data/sequence.rs`,
`platform/clipboard.rs` - not `platform/message_loop.rs`).

Problem: the allowed set admits any number of calls inside `message_loop.rs`, and no scan reads that
file. A second `MsgWaitForMultipleObjectsEx(` inside the helper - an early-return path, a second
helper - passes every scan of C2.

Consequence: the acceptance's "no second wait" is pinned for the two loops but not for the one place
the wait now lives, so a later edit that adds a second wait in the helper is invisible to the gate.

Confidence: CONFIRMED.

What is needed: the one-wait scan should also assert the count per allowed file (one in
`message_loop.rs`, one in `watchdog/mod.rs`), or the cut should say what pins the helper.

### M3. Three scan tests keep their own line-based helper, so section 1's "every scan of the package" is false as planned

Where: cut section 1 item 8 ("one lexical source-scan helper ... used by every scan of the package"),
section 5 (touch set) and section 9.3 ("Migrated in C1"); `src/hook/keyboard_hook_callback.rs:1656`
(used at `:1716`, "threads started on the gesture path", and at `:1755`, the debug-hold `cfg` scan),
`src/system/system_function.rs:362` (`non_test_lines` and `function_text`, behind
`every_language_request_and_every_posted_message_goes_through_post_to_foreground`),
`src/hook/watchdog/mod.rs:2816` (the "input injection" scan and `no_key_data_leaves_the_raw_input_read`).

Problem: the spec's item 8 names five scans and the cut migrates all of them plus two more, so the
spec is met - but three further scans, two of them guarding input injection and the gesture path, keep
a line-based helper with the lexical holes C1 closes.

Consequence: a later lane that plants `SendInput(` after a `'"` character literal, after a multi-line
string or after a block comment in `keyboard_hook.rs` or `watchdog/mod.rs` is not caught by those
scans. The roadmap row this lane closes (`book/src/roadmap.md:1040`) is about the installer scan, so the
closure itself is unaffected.

Confidence: CONFIRMED.

What is needed: either migrate the three, or correct section 1's wording and record them as a
follow-up with the file:line list above.

### M4. The KS-25 harness limit can turn a legitimate step into a red

Where: cut section 8.3.3, step 4 ("a backtracking search; if either side exceeds 8 items, fail as a
harness limit"); `src/engine/gestures.rs::other_key_down` (a single key-down cancels every pending
press of another key in one step) and `::clear` (a reset drops all of them).

Problem: the bound is stated for both sides, but only the fires side needs it - the search is over
fires x candidates, and a large `consumed` set costs nothing. `consumed` can exceed 8 in one
legitimate step while `fires` is 0 or 1, and the cut turns that into a failure.

Consequence: `each_press_fires_at_most_one_of_its_gestures` could fail on correct code for a seed that
holds nine gesture keys, and the gate of this lane and of the five after it goes red for a harness
artefact.

Confidence: PLAUSIBLE (reachability depends on how many of the thirteen `KEYS` carry gesture groups in
the nine `CONFIGS`; I did not count them).

What is needed: put the bound on the fires side only, or make a step with no suspicious fire pass; and
say how the limit's reachability was checked (the maximum `consumed` per step over the 576 scripts
would settle it).

### M5. `code_lines` must yield exactly one entry per source line, and the cut states that only for block comments

Where: cut section 9.3 (`code_lines(text) -> Vec<String>`, "one entry per line"; the block-comment rule
says "its newlines are kept, so line numbers stay right", the multi-line-string rule does not),
section 8.5 (the purity scan's message is `"src/engine/<file>:<line>: names <token>"`),
`src/scan.rs:64` (`cfg_not_test_block` returns line numbers) and `src/logging/mod.rs:297`
(`fn_lines` returns a line range).

Problem: three scans take the index of the returned vector as the file's line number. If a multi-line
string yields fewer entries than it has lines, every reported line shifts and `cfg_not_test_block`'s
range points at the wrong lines.

Consequence: the purity scan reports a wrong `file:line`, and the "compiled out of the tests" scans
check a block that is not the one the message names - a hook-installer call could sit outside the
checked range unnoticed.

Confidence: CONFIRMED that the contract is load-bearing; the risk is in how the rule is read.

What is needed: state that every source line yields exactly one entry (empty inside a string or a
block comment), and pin it with a unit test.

### M6. The FU-1 guard's placement is a range, and a statement sits inside it

Where: cut section 9.2 ("after `hook.install()?` (`:245`) and before `listener.serve(control)` (`:259`):
`let mut guard = HookGuard::new(hook, &installer::SYSTEM);`") and the scan
`the_guard_is_declared_after_what_it_must_precede` ("`HookGuard::new(` comes after ... `hook.install()?` ...
and before `let ran = main.run(hook);`"); `src/core/app.rs:245-259`, where
`main.refresh_foreground()` (`src/hook/main_thread.rs:773`) and a `log::info!` sit between the install and
the serve.

Problem: the placement and the scan both admit a guard declared after `refresh_foreground()`, so a
panic there leaves the keyboard hook installed with no thread pumping - the FU-1 defect the lane claims
to close on "every exit path".

Consequence: a panic in the foreground refresh right after a successful install leaves every key event
on the system waiting for `LowLevelHooksTimeout`.

Confidence: CONFIRMED for the gap; PLAUSIBLE for a panic in `refresh_foreground` (I did not read its
body).

What is needed: the guard must be the first statement after a successful `hook.install()?`, and the
scan must assert that nothing sits between the two.

### M7. The `windows` 0.62 import path is verified, and the cut names the wrong module and feature

Where: cut section 10.3, row "`WAIT_EVENT`, `WAIT_OBJECT_0`, `WAIT_FAILED` | the import the two call
sites already use; the developer copies it | `Win32_System_Threading` (`Cargo.toml:59`)", and section
7.1 ("No Cargo feature is added: `Win32_UI_WindowsAndMessaging` (`Cargo.toml:45`) and
`Win32_System_Threading` (`Cargo.toml:59`) are enabled").

Verified: in `windows-0.62.2` all three are declared in `windows::Win32::Foundation`
(`src/Windows/Win32/Foundation/mod.rs:10484-10487`: `pub const WAIT_FAILED: WAIT_EVENT`,
`WAIT_OBJECT_0`, `WAIT_TIMEOUT`); `Win32::System::Threading` only *uses* them in return types
(`Threading/mod.rs:1792`, `:1919-1935`, all `super::super::Foundation::WAIT_EVENT`).
`src/hook/main_thread.rs:81` already imports them from `Foundation`, and `Win32_Foundation` is enabled
(`Cargo.toml:41`). `HANDLE` is in the same module; `MSG`, `QUEUE_STATUS_FLAGS`, `MSGWAIT_FLAGS`,
`PM_REMOVE`, `WM_QUIT`, `PeekMessageW`, `TranslateMessage`, `DispatchMessageW` and
`MsgWaitForMultipleObjectsEx` are in `Win32::UI::WindowsAndMessaging`.

Problem: the cut names the wrong module and the wrong gating feature. The helper compiles either way,
because `Win32_Foundation` is on.

Consequence: a developer who follows section 10.3 writes
`use windows::Win32::System::Threading::{WAIT_EVENT, WAIT_OBJECT_0, WAIT_FAILED};` and gets E0432 on
the first build - a wasted round on the one item the cut itself flagged as unverified.

Confidence: CONFIRMED.

What is needed: state the verified path `windows::Win32::Foundation::{HANDLE, WAIT_EVENT, WAIT_OBJECT_0,
WAIT_FAILED}` and the feature `Win32_Foundation`, and drop `Win32_System_Threading` from that row.

### M8. The red-first ledger says every mutation is applied on the parent; M-FLAG's site does not exist there

Where: cut section 9.4 ("Every mutation is applied on the parent, recorded in `impl.md` with its real
message, and reverted") against C3's `M-FLAG` ("at the executor's `message_loop::wait(` call, replace
`MWMO_INPUTAVAILABLE` with `MWMO_DEFAULT`").

Problem: that call site is created by C2. On the parent the flag is at `executor/mod.rs:740`.

Consequence: the developer looks for a line that is not there, and either skips the red or mutates the
wrong place; the acceptance's "red with the flag removed" is then unproven.

Confidence: CONFIRMED.

What is needed: the ledger must name the tree each mutation runs on (`M-FLAG` on the C2 tree, or on the
parent at `executor/mod.rs:740`).

### M9. `Pumped::Wake`'s doc invites a `PM_NOREMOVE` implementation that would spin both loops

Where: cut section 7.1 (`Pumped::Wake`: "A thread message with this loop's wake id came; **it is left
in the caller's hands** and the caller goes back to its drain"), against the prescribed body
(`PeekMessageW(msg, None, 0, 0, PM_REMOVE)`) and the two loops it replaces
(`src/hook/main_thread.rs:1021-1040`, `src/core/executor/mod.rs:765-789`, both of which **remove** the
wake before returning).

Problem: "left in the caller's hands" reads as "still in the queue". A `PM_NOREMOVE` variant would
return `Wake` with the message still queued, the next wait would return at once, and the loop would
spin.

Consequence: a full-speed spin on the main thread with the keyboard hook installed - every key event
waits behind it, and the hook's own timeout can remove the hook.

Confidence: CONFIRMED that the current code removes the message; the risk is in the wording.

What is needed: the doc must say the wake message is consumed and that only the messages *behind* it
stay queued.

### M10. The rewritten shape scan's `lines[wait + 1]` breaks if a comment sits between the wait and `awake_since`

Where: cut section 7.3 ("the first asserts that the line right after the wait line is
`awake_since = tick_count();`" and "the old `lines[wait_end + 1]` ... is replaced by `lines[wait + 1]`");
the second scan's `between[..4]` assertion (`src/hook/main_thread.rs:2134-2164`).

Problem: `code_lines` yields an empty entry for a comment-only line, so a comment between the two
statements makes `lines[wait + 1]` empty and the assertion fails on the developer's own new code. The
current source has no comment there, but the new call site is the developer's to write.

Consequence: a false red on the first attempt, or a scan quietly relaxed to "the next non-empty line",
which no longer pins "right after the wait".

Confidence: CONFIRMED for the mechanism.

What is needed: state whether the assertion reads the next code entry or the next non-empty code entry,
and that the second scan's `between[..4]` still holds when comment entries are present.

## Strengths to keep

- **The re-anchoring table is accurate.** Every anchor I checked (about thirty, listed above) is right at
  `51ad7d8`. That is unusual and it is what makes the rest of the cut cheap to review.
- **C4 is behaviour-identical, and I traced it rather than believed it.** All three methods today do
  `mpsc::sync_channel(1)`, `try_send` with `Full -> Busy` and `Disconnected -> ShuttingDown`, then
  `self.wake()`; `set_enabled` and `reload` then `recv_timeout(REPLY_TIMEOUT)` with
  `Timeout -> NoAnswer` and `Disconnected -> ShuttingDown`; `request_reinstall` returns the receiver
  **without** waiting (`src/hook/main_thread.rs:602-659`, `REPLY_TIMEOUT` = 2 s at `:107`). `send` as a
  closure-taking helper and `answer` as an associated function reproduce that exactly, including the
  channel that is created and dropped on a `Full` queue.
- **C9's script is not new guesswork.** It is the existing green scenario
  `a_swallowed_repeat_of_a_modifier_with_no_record_keeps_its_release_from_windows`
  (`src/engine/scenarios.rs:2447-2470`) with a seeded filler and a seeded delay. I traced every step:
  `down_unseen` notes hidden input and drains, so `resync_modifiers` (`keys.rs:104-116`) takes LShift as
  held with `last_down` left `Unknown`; `clear_released_modifiers` runs at `mod.rs:564-565` on a key-down
  only and skips the event's own key, so the filler before `up_unnoticed` and the LShift key-down after
  it both leave the stale flag; `blocker_matches` (`matching.rs:97-104`) reads the engine's `KeyState`
  for the combo's keys and asks the OS only about held keys the combo does not accept, so the repeat
  matches `Alt+Shift` even though Windows has LShift up; `take_blocked` (`keys.rs:283-291`) treats
  `RepeatSuppressed` as blocked, so the key-up is suppressed, and under X4 it passes and trips
  `check_no_lone_key_up` (`testing.rs:904`, `:922-925`) before `expect_suppressed` is applied. The
  predicted red text is right.
- **C10's purity scan is green on the parent.** All 62 `Instant::now` hits under `src/engine` are inside
  a `#[cfg(test)] mod tests {` block or in a doc comment; the only `Mutex|RwLock|thread::|log::` hit is
  the doc line `schedule.rs:6`; `unsafe` appears only in the doc lines `mod.rs:31-32` and in the
  attribute `mod.rs:251`. The cut's instruction ("if the scan is red on the parent for a token that is
  really there, that is a finding") will not fire.
- **The 556 floor and the seeding are right.** `CONFIGS` is `[Config; 9]` (`properties.rs:126`), so
  2 x 9 x 556 = 10,008 and 556 is the floor; the generator is seeded
  `SplitMix64(seed * 0x100 + index)` (`properties.rs:377`), so widening the range leaves seeds 0..63
  byte-identical and the other five properties untouched. The 30 s stop rule is the right way to handle
  a surprise.
- **C12's guard is sound where it matters.** `uninstall_with` (`keyboard_hook.rs:228-253`) swaps each
  handle out before removing it, so an armed guard on an `Err` from `hook.uninstall()?` is a no-op;
  it touches no main state, so it works even while a borrow is held; `impl Installer for System` is
  `unreachable!` under test (`installer.rs:167-190`) and the installer scan forbids `core::app` in
  `tests/` (`installer.rs:509`), so the claim "no test build can reach `App::run`" holds and the three
  unit tests plus the declaration-order scan are the right replacement for the `#[ignore]` fallback.
- **The latency statement is honest.** Nothing in C1-C12 runs on the hook path; the two accessors are
  `#[cfg(test)]`; the guard is built after the hooks are installed and does nothing until the exit; the
  property scale-up and the scans are test-only and the added time is stated. The decision to leave the
  watchdog's wait and its ranged pump alone is right, and the one-wait scan's allowed set reflects it.
- **The D10 property's cost and the KS-25 property's cost are stated**, and the cut declines to fold the
  watchdog in rather than touching the most timing-sensitive thread for no behaviour change.

## Acceptance mapping and spec coverage

Every item of the spec (1-8) is delivered by a named commit, and every acceptance bullet maps to a
test or a manual check, with three exceptions:

- spec item 5's "checks that each press fires at most one of its Tap, Hold and DoubleTap (KS-25)" maps
  to C8, which cannot fail for the window path (**C1**);
- the acceptance bullet "the timer-fire check is red under a planted double fire (for example a key-up
  that also fires a Hold left to its timer)" is met by `P1`, and `P1` is the due-Hold path only - the
  example the spec itself gives is covered, the symmetric DoubleTap case is not;
- spec item 8's "used by every scan" is met for the five scans the spec names and for the two its note
  adds, not for the three in **M3**.

The roadmap acceptance `book/src/roadmap.md:760` (4), "with a counting allocator `Engine::on_key` does
not allocate", is correctly declared out of scope (lane B). The acceptance line (1), the `rg` purity
line, is correctly replaced by C10 with the book sync rewriting the sentence (Q3, ruled).

## Open questions for the architect

1. **Does the KS-25 check run on the 10,008 symmetry scripts, or only on its own 576?** Section 8.3.4
   says the property runs "the nine configs x 64 seeds", while C7 raises the symmetry properties to 556
   seeds. If the check stays at 576, a rare script shape that breaks KS-25 in lane B is caught by 576
   scripts only. The check that would settle it: run `each_press_fires_at_most_one_of_its_gestures` at
   `SYMMETRY_SEEDS` and state the cost. Recommendation: put the check on the symmetry properties too -
   it is per step and costs one `Vec` snapshot per step.
2. **Is R19w measured or NOT MEASURED in this lane's bench?** Lane 1's ruling I3 excludes R19w from every
   gate when the foreground window has no title, and `results.md` warns that the comparison is then
   skipped silently. Section 10.2 lists the R19 family without that rule. The check that would settle
   it: the tester runs the bench with a titled foreground window and reports the row's status.
   Recommendation: carry the rule into `M-B1`.
3. **Does `push_step` move or clone the two new per-step vectors?** Section 8.3.3 says it "takes both
   vectors from two new fields the two callers fill; every other step leaves them empty". If it clones,
   a later step inherits the previous step's `armed`/`fired_tokens` and the repeat-taint check re-taints
   tokens. The check that would settle it: a unit test that a step after a `repeat` step reports an
   empty `armed`. Recommendation: state that `push_step` moves them out.

## Absent topics (walked, not applicable)

- No new config field, so no `book/src/config/*.md`, no `README.md` config section and no
  `default_config.ron` change - correctly declared, and the lane edits no book page.
- No new `SendInput` path, so the sentinel rule and the `SendInput(` scan are untouched; the marker
  actions are compared in tests and never carried out.
- No new shared state, so no atomic ordering to state: `message_loop` is stateless, the guard is a
  local, the accessor returns a fresh `Vec`.
- No new thread, so no new pump ownership; the IPC, elevation and token-inheritance boundary is
  untouched.
- No new dependency and no new Cargo feature - verified against `Cargo.toml`.
- The auto-blocker, exact modifier matching with `allow_extra_modifiers`, the repeat defaults and the
  AltGr rule are untouched; the marker rewrite replaces only the *action* of a deferred binding and
  forces `repeat = false`, which the loader already requires (`src/data/binding.rs`, "the loader
  rejects `true` on them").
- No `unsafe` outside `platform/message_loop.rs`, where the cut prescribes a `// SAFETY:` line per block
  and the caller keeps the timer handle open across the call - the invariant the two call sites state
  today (`main_thread.rs:820-823`, `executor/mod.rs:731-734`) moves into the helper.


