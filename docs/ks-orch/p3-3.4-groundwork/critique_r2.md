# CRITIQUE R2: p3-3.4-groundwork - Core groundwork (revision 2)

Lane: Phase 3, lane 2 of roadmap item 3.4. Branch `refactor/core-groundwork`, cut from `master` at
`51ad7d86cc5f17d53909a2f34613b2612d47338b`. This review reads the tree at that sha (clean) and `cut.md`
revision 2 (1136 lines, ends `CUT READY`).

**Verdict: CHANGES_REQUESTED (Critical 2, Important 1, Minor 1)**

Round-2 scope is the delta. Round-1 `critique.md` (Critical 1, Important 2, Minor 10) and the
orchestrator's `rulings.md` were re-read in full; every earlier finding is marked under *Previous
findings*. What the revision did not touch was not re-reviewed.

## What was re-read

- `cut.md` "Revision 2" (`:10-33`) and, in full, sections 5, 6, 7.1, 7.3, 7.4, 8.2, 8.3.1, 8.3.3, 8.3.4,
  9.2, 9.3, 9.4, 10.2, 10.3, 11 and 12.
- Source at `51ad7d8`: `src/engine/gestures.rs` (every fire site, `on_timer`, `fire_closed_windows`,
  `Phase::timer_due`), `src/engine/mod.rs` (`on_key_down`, `on_key_up`, `on_timer`, `start_timers`,
  `reset`), `src/engine/schedule.rs` (`take_due`, `start`), `src/engine/testing.rs` (`advance_ms`,
  `advance_ms_stalled`, `lose_timers`, `push_step`, `fail`), `src/engine/properties.rs` (`CONFIGS`,
  `step`, `run`, `run_all`), `Cargo.toml:42` and `:45`.
- Searched `cut.md` for the round-1 pin test name `a_message_posted_behind_a_wake_is_dispatched_without_more_input`,
  for "second thread message", for "window procedure to run" and for the old failure text: no match.
  Nothing stale is left in the cut.

## Critical (implementation must not start)

### C1. The collector's append sites are named at two unconditional removals, so the cut's own invariant contradicts its own list, and P2's red is not the one the cut predicts

**Where.** `cut.md:521-523` (the fire-site list), `:531` ("a re-arm appends nothing"), `:596-601` (step 3
and its message rule), `:605-606` (step 6), `:629-637` (the pairing, the surplus instruction, the
no-identity rule), `:679-691` (P1 and P2); `src/engine/gestures.rs:180`, `:196`, `:199`, `:205`, `:249`,
`:259`, `:273`, `:285`; `src/engine/mod.rs:745`.

**Problem.** Two lines in the list are not fire sites. `press`'s `:180`
(`let earlier = self.presses.remove(index);`) and `release`'s `:249` (`let press = self.presses.remove(index);`)
run on every record those two functions resolve, whatever the outcome:

- `press` `:180` ends in a fire at `:196` or `:199`, in a due-Hold hand-off at `:205`, or in nothing (a held
  press left over from a key-up the hook never saw is replaced);
- `release` `:249` ends in a fire at `:285`, in a due-Hold hand-off at `:259`, in a window re-arm at `:273`,
  or in nothing (`(None, None) => {}`, `:286`).

Appending "at the moment it removes it" at `:180` and `:249` therefore reports a fire-consumption for the
re-arm, for both due-Hold hand-offs and for a plain resolve. That contradicts the cut's own invariant three
lines later (`:531`, "a re-arm appends nothing") and its own bookkeeping (`:631-633`, "a surplus identity
... should be zero"). The list is not even consistent about which line of a site it means: it names
`other_key_down` at its push (`:346`) and `fire_closed_windows` at its removal (`:398`, the removal is at
`gestures.rs:399`).

The two readings are not equivalent for the red the cut promises.

*Sound reading* - append only where a fire happens (`press` `:196`/`:199`, `other_key_down` `:346`,
`fire_closed_windows` `:401`, `release` `:285`; `on_timer` is C2). P2's key-up step has `consumed` empty, so
step 3 takes the no-identity branch. Its candidate is the old identity: in `records_seen`, accepted by the
binding. That candidate's press number has not fired - this is the press's first fire - and it is not in
`after`, because the re-arm minted a new `seq` (`gestures.rs:273-283`). The rule at `:599-601` therefore
yields the **unresolved** message, not the already-fired message `:688-691` predicts. The cut's own text for
that branch (`:636-637`) calls a no-identity fire "a fire site that removes a record without appending" and
tells the developer to report it as a defect - which is exactly what P2 plants. The cut would have the
developer classify its own expected red as a collector bug.

*Literal reading* - append at `:249` as listed. P2's key-up step then **passes**: `consumed[0]` is the old
identity, step 4 accepts the key, step 5 finds it gone from `after`, and step 6 finds its press number not
yet in `fired_presses`. The red appears one step later, when the window's timer fires the same Tap again and
the inherited press number trips step 6. That is round-1 C1's hole again: a Tap that fires at its key-up and
also waits is not caught at the step where it happens, only by its second fire - and the second fire is not
guaranteed. `Engine::reset` calls `self.gestures.clear()` (`mod.rs:745`), so a `session_locked`,
`desktop_switched_away`, `swch on`/`off` or hook-reinstall step between the key-up and the window timer
drops the re-armed record, and the planted double fire passes the whole script.

**Consequence.** (a) The developer implements the list as written, runs
`each_press_fires_at_most_one_of_its_gestures` under P2 and gets a green key-up step; the red, when it comes,
comes from a different step than `impl.md` is told to record, and in a script where a reset intervenes it does
not come at all. Since `cut.md:666-668` states that P1, P2 and M-REP are the only evidence that the check
detects a double fire, the lane can end with its central oracle unproven while the property looks green.
(b) With `:180` and `:249` appending, a correct engine reports a surplus identity on every key-up that hands
a press to `due_holds`, re-arms a window or resolves a press without a gesture, and `cut.md:632-633` orders
the developer to report a surplus above zero "as a finding, never as a tolerance" - a false blocker on
correct code. (c) Under the sound reading the recorded P2 message is `unresolved`, so the developer sees a
text the cut did not predict and, following `:636-637`, may report the check itself as broken.

P1 is not affected: under either reading its candidate is in `after`, because the press moved to `due_holds`
keeping `seq: press.seq` (`gestures.rs:259-264`), so the still-waits message at `:682-685` is right. P1's red
is real and its text is right; P2's red is real, its text is not.

**Confidence.** CONFIRMED (traced in `cut.md` and in `gestures.rs`/`mod.rs`).

**Breaks.** Round-1 C1, reopened under the literal reading; `spec.md:84-86` ("the timer-fire check red under a
planted double fire"); KS-25 (`book/src/audit.md:574`); the cut's own `:531`, `:631-633` and `:636-637`.

**What is needed.** The cut must name the exact lines at which the collector appends, and they must be fire
sites only. It must say which reading holds, and re-derive P1's and P2's step and message from that list. If
the architect wants P2 to produce the already-fired message, the check itself must change so that a key-up
fire on a re-arming press is attributed to the press number the re-mint inherits before step 6 decides - a
design decision for the cut, not for the developer.

### C2. The positional pairing is crossed inside `on_timer`: the own record is removed before the closed windows fire, and the own action is pushed after them

**Where.** `cut.md:629-630` ("the collector appends at the moment a fire removes its record, which is the
moment the fire's action enters the decision, so the k-th marker fire and the k-th reported identity belong
together"), `:596` (`consumed[k - 1]`), `:634-636` ("the defect is the collector's order and the developer
fixes the collector, never the check"); `src/engine/gestures.rs:355-379` (`on_timer`), `:381-405`
(`fire_closed_windows`); `src/engine/schedule.rs:64-73` (`take_due`); `src/engine/testing.rs:624-646`
(`advance_ms`).

**Problem.** In `on_timer` the own record is removed first (`gestures.rs:361` for a due Hold, `:368` for a
press), then `fire_closed_windows` (`:376`) removes each closed window and pushes its Tap (`:399`, `:401`),
and only then is the own action pushed (`:377`). For a call that both finds its own record and closes a
window, the collector's order is `[own, window]` and the decision's fire order is `[window, own]`. The cut's
invariant is false at exactly this site. It holds at `press`, `other_key_down`, `fire_closed_windows` and
`release`, where the removal and the push are adjacent.

`advance_ms` collects every due timer into one step (`testing.rs:627-637`) and `take_due` hands out the
earliest timer, ties in start order (`schedule.rs:64-71`), so the crossing needs no mutation and no stalled
timer. Config `tap_double_tap` (`properties.rs:208-218`), Strict mode, markers on:

1. `down("CapsLock")` at +0 ms - press `seq 1` with Tap 200 / Hold 400 / DoubleTap 300, Hold timer at +400;
2. `down("LShift")` at +0 ms - `other_key_down` keeps the CapsLock press, whose key-down was swallowed
   (`gestures.rs:332-335`); press `seq 2` with Tap 200 / DoubleTap 300, no Hold, so no timer;
3. `up("LShift")` at +50 ms - Tap waits, window open: `AwaitSecond { due: +300, deferred_tap: Some(marker
   LShift) }` (`gestures.rs:271-283`), window timer `(LShift, 3, +300)`;
4. `up("CapsLock")` at +100 ms - Hold term not reached, Tap waits, window open: `AwaitSecond { due: +300,
   deferred_tap: Some(marker CapsLock) }`, window timer `(CapsLock, 4, +300)`;
5. `advance_ms(200)` to +300 ms - both timers are due at the same instant and the earlier-started one runs
   first: `on_timer(LShift, 3)` removes its own record (append 1 = `(LShift, 3)`), `fire_closed_windows(+300)`
   removes the CapsLock record and pushes its Tap (append 2 = `(CapsLock, 4)`), then pushes its own Tap.

The step's `fired` is `[CapsLock Tap, LShift Tap]` and `consumed` is `[(LShift, 3), (CapsLock, 4)]`. Step 3
pairs fire 1, a CapsLock binding, with `consumed[0]`, an LShift identity, and step 4 rejects it.

**Consequence.** `each_press_fires_at_most_one_of_its_gestures` fails on a correct engine with
`"{label}: Text(\"ks-gesture-2\") fired for a press of a key its binding does not name"` - a false red in
the lane's gate with nothing planted. If the two keys were the same, the pairing would be crossed rather than
rejected, and a real double fire of that shape would be attributed to the wrong press. The cut's escape hatch
(`:634-636`) tells the developer that "the defect is the collector's order" and to fix the collector; but the
collector is the cut's design, its stated invariant is what is wrong, and the only fix that keeps a positional
pairing is to append at the push instead of at the removal - a different contract at all seven sites. Two keys
with both a Tap and a DoubleTap exist in exactly one of the nine configs (`tap_double_tap`), and a key-down of
any third key cancels the other's window first (`gestures.rs:323-326`, `:344-346`), so at most two fires can meet in one
call: the shape above is the whole case, and it is a shape the generator can draw (`properties.rs:305-370` -
two presses, two key-ups, one advance).

**Confidence.** CONFIRMED (traced line by line in `gestures.rs`, `schedule.rs` and `testing.rs`).

**Breaks.** The lane's gate (a false red on correct code); `spec.md:84-86`; the cut's own surplus
bookkeeping (`:631-633`); round-1 C1's fix, of which this pairing is part.

**What is needed.** The pairing must not rest on a positional correspondence between two orders the engine
does not guarantee. The cut must state the invariant it does guarantee and where the collector appends, so
that the k-th fire and its identity provably belong together (append at the push, or pair by key and press
number instead of by index), and it must re-check P1 and P2 under the rule it chooses. The sentence that hands
the collector's order to the developer must go: the order is a property of the design.

## Important (must be resolved; options may be discussed)

### I1. The ledger names, for four rows, a tree on which the red cannot be produced

**Where.** `cut.md:946-952` (the closing paragraph of 9.4), `:677-678` ("Red-first, by mutation on the C7
tree"), `:140-163` (the commit table), `:114-138` (the touch set), `:666-668`.

**Problem.** The paragraph opens "The tree each red runs on" and then uses three different criteria.
M-FLAG is placed on the tree that holds both the mutated function and its test (C3). C6's count test is placed
on the tree that holds the test and still has `SYMMETRY_SEEDS = 64`. But P1, P2 and M-REP are placed on the C7
tree, X4 on the C8 tree and C10's planted names on the C9 tree, and none of those trees contains the test that
observes the red:

- P1, P2 and M-REP are observed by `each_press_fires_at_most_one_of_its_gestures` and by the taint check in
  `auto_repeats_fire_only_actions_that_repeat` (both C8), through `steps()`, `check_one_gesture_per_press`,
  `Step::consumed`, `Gestures::record_ids`, `take_fires` and the `fired` collector - all C8 (`:114-138`,
  `:478-531`, `:551-574`). C7 touches `properties.rs` only. `cut.md:666` says so itself: "Red on the parent:
  `steps()` does not exist (compile error)".
- X4 is observed by `a_swallowed_repeat_with_no_record_keeps_its_key_up_from_windows`, a C9 test; on the C8
  tree it does not exist.
- C10's planted names are observed by `the_decision_core_names_no_lock_thread_unsafe_log_or_clock`, a C10
  test; on the C9 tree it does not exist.

M-TICK's row (the C10 tree) is harmless: its test predates C11.

**Consequence.** The developer plants P1 on the C7 tree as the ledger says and runs
`cargo test --locked --lib engine::properties`: the crate does not compile (`steps`,
`check_one_gesture_per_press`, `take_gesture_fires`, `record_ids`, the `fired` field), so there is no
still-waits message to record in `impl.md`, which asks for "its real message". The same happens for X4 and
for the purity scan. Because `cut.md:666-668` states that P1, P2 and M-REP are the only evidence that the
check detects a double fire, a mis-stated tree leaves `spec.md:84-86` without its evidence, or pushes the
developer to demonstrate the red against a different test than the one named.

**Confidence.** CONFIRMED (commit table, touch set and the cut's own "red on the parent" lines).

**Breaks.** `spec.md:80-81`, `spec.md:84-86`; the orchestrator's M8 ruling, which asked for the tree each red
runs on.

**What is needed.** One criterion, applied to every row: the base tree the mutation is planted in *and* the
tree whose tests observe it, which is the base plus the commit's own test code. For P1, P2 and M-REP that is
"planted in C7's `gestures.rs` / `mod.rs`, observed with C8's tests"; for X4 "planted in C8, observed with
C9's property"; for the planted names "planted in C9, observed with C10's scan". C6's and M-FLAG's rows
already read that way.

## Minor (improvements, not blockers)

### M1. P1's second predicted red cannot be observed

**Where.** `cut.md:685` ("The timer then fires the same marker again, and that step fails with the
already-fired message"); `src/engine/testing.rs:1096` (`fn fail(&self, message: &str) -> !`).

**Problem.** Under P1 the check already fails at the key-up step with the still-waits message, and
`Scenario::fail` diverges, so the script stops there. The timer step that would carry the already-fired
message never runs.

**Consequence.** The developer is told to record P1's red "with its real message" and to expect a second one;
the second cannot be produced. Together with C1, no red the cut specifies reaches the already-fired branch of
step 6 (`cut.md:605-606`), so a defect in that branch would ship undetected.

**Confidence.** CONFIRMED.

**Breaks.** `spec.md:84-86`'s evidence, weakly; the cut's own ledger row for C8.

**What is needed.** Drop the second sentence, or name the mutation that reaches the already-fired message so
that the branch has an owner.

## Previous findings

| Round-1 finding | Status | Reason |
|---|---|---|
| C1 - the KS-25 oracle could not tell a fire from a re-arm | **PARTLY RESOLVED** | The mechanism closes the hole it aimed at: fire-removals are separated from non-fire removals, the press-number chain carries a press across the window re-arm (`:607-610`), and a fire with no engine-reported identity always fails (`:596-601`). The fire-site list contradicts that mechanism (C1 above) and the positional pairing is crossed in `on_timer` (C2 above). |
| I1 - the executor pin waited for a window procedure that cannot exist | RESOLVED | `wait_for_work` (`:316-318`) is production code that the test's own thread calls (`:308-313`); the observable second message is a `WM_CLOSE` posted to that thread's own message-only window and observed through `IsWindow`, so no window procedure is needed (`:337-340`); the test starts no `Executor`, installs no hook and injects nothing; M-FLAG reddens it on the C3 tree while the main loop's twin stays green (`:342-349`), which is what `spec.md:76-77` asks. Nothing is added to the hook path or to the normal loop (`:957-967`). |
| I2 - the bench plan kept an owner-present actor and a wrong manifest reason | RESOLVED | The bench is the tester's, with no owner presence and `answers.md` Q5 cited (`:973-975`); the manifest reason is gone. |
| M1 - R16's rule mis-stated | RESOLVED | `H R16 p50 <= H R12 p50 + 20 us` with R12 in the same run, p99 reported, R12 listed (`:987-988`). |
| M2 - the one-wait scan counted nothing per file | RESOLVED | Exactly one in `message_loop.rs` and exactly one in `watchdog/mod.rs`, over production lines (`:278-284`); the watchdog's two test-only waits (`mod.rs:2610`, `:2622`) are excluded, its tests module opens at `:1241` and its production wait is `:735` - all verified in the tree. |
| M3 - three further scans left on the line-based helper | RESOLVED as ruled | Not migrated; FU-S1 carries the `file:line` list (`:911-914`). |
| M4 - the harness limit sat on the consumed side | RESOLVED | The only bound is 8 marker fires per step; `gone` is unbounded and the developer records the maxima (`:613-615`). |
| M5 - `code_lines` one entry per source line was not pinned | RESOLVED | Stated and pinned by `every_source_line_yields_one_entry` (`:896-898`). |
| M6 - the guard's placement range included `main.refresh_foreground()` | RESOLVED | The guard is the first statement after `hook.install()?` (`app.rs:245`), before `main.refresh_foreground()` (`:248`), and the scan asserts that nothing sits between the two (`:825-827`, `:849`). |
| M7 - wrong `windows` path and feature for `WAIT_EVENT` | RESOLVED | `windows::Win32::Foundation::{HANDLE, WAIT_EVENT, WAIT_OBJECT_0, WAIT_FAILED}` with `Win32_Foundation` at `Cargo.toml:42` - verified; `Win32_System_Threading` dropped from that row (`:1004`). |
| M8 - the ledger did not name the tree each red runs on | **PARTLY RESOLVED** | The M-FLAG row names the C3 tree with the right reason (`:947-948`). The other four rows are I1 above. |
| M9 - `Pumped::Wake` invited a `PM_NOREMOVE` spin | RESOLVED | The doc says the wake is consumed and only the messages behind it stay queued. |
| M10 - `lines[wait + 1]` broke on a comment between the two statements | RESOLVED | The scan reads the next non-empty code entry, and `between` is built from non-empty trimmed entries (`:293-297`). |
| O1 - should the KS-25 check also run on the symmetry properties | RESOLVED | It runs on both at `SYMMETRY_SEEDS`, and the expected time is restated with it included (`:465-471`); the arithmetic checks out (10,008 + 576 = 10,584 checked of 12,888; 2,880 = 5 x 9 x 64). |
| O2 - R19w `NOT MEASURED` | RESOLVED | Carried into M-B1 (`:1038-1041`). |
| O3 - `push_step` clone or move | RESOLVED | It moves all three vectors with `std::mem::take`, pinned by `a_step_after_a_repeat_reports_no_armed_tokens` (`:576-581`). |

## Strengths to keep

- The executor pin's shape: a test-owned thread that calls the production `wait_for_work`, an observable
  `WM_CLOSE` behind the `WAKE`, no window procedure, no hook, no injection, and a mutation that reddens it
  while the main loop's twin stays green.
- The three C2 scans' new contract - per-file counts over production lines - and the shape scans' handling of
  empty code entries.
- `the_marker_rewrite_changes_only_the_fired_actions` as the oracle's neutrality proof, and the repeat-taint
  check reusing the existing property.
- The M-FLAG and C6 rows of the ledger: the two rows whose tree is right, with the reason given.
- The bench plan as revised: tester-run, no owner presence, R16 against R12 in the same run, R19w reported as
  `NOT MEASURED` and excluded from every gate.
- The purity of the additions: the collector is `#[cfg(test)]` with no production path (`:523-524`), and
  section 10.1 still states no key-path work for every item.

## Open questions

- **O1 (r2).** Does the generator actually draw the C2 shape - two Tap+DoubleTap keys released inside their
  windows with no third key-down between them, then one advance past both windows? A one-off scenario in
  `engine::scenarios` would settle it and would pin the crossing as a regression test. Not a blocker: the
  defect is in the cut's stated invariant, not in the odds.
- **O2 (r2).** Is the already-fired branch of step 6 reachable by any mutation this lane can plant? If not, it
  needs an owner or a note that it is unexercised (see M1).

## Absent topics (walked, no consequence)

- Key path: nothing added by the delta; the FU-1 guard runs only in `Drop` (`:957-967`).
- Thread ownership: the pin's thread owns its queue and its window; `wait_for_work` stays on the executor
  thread; no hook or WinEvent ownership moved.
- Injected-event sentinel, elevation and IPC boundary: untouched by the delta.
- Config and hot-reload semantics: untouched; no user-visible change except the CHANGELOG entry for FU-1.
- `src/engine` purity: the collector and `record_ids` are `#[cfg(test)]`; no lock, thread, clock or Win32 call
  enters the decision core.
- Test hygiene: no ignored test is added, and the manual checks M-B1 to M-B3 are unchanged.
- `TimerQueue::start` never refuses (`schedule.rs:77-81`), so `forget` is not drawn by the properties; the C2
  crossing does not depend on it.
- Cost arithmetic of 8.2: 2 x 9 x 556 = 10,008; 9 x 64 = 576; 10,584 checked; 13.9 s raised by 20 to 30 % is
  17 to 19 s; the 30 s stop rule stands.

## Verdict

**CHANGES_REQUESTED (Critical 2, Important 1, Minor 1)**

C1 and C2 are both about the same mechanism, the KS-25 oracle of C8, and both must be settled before the
developer writes the collector: the append sites, the invariant that makes a fire and its identity provably
belong together, and the two reds re-derived from whichever rule the cut chooses. I1 is a ledger correction.

