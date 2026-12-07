# Rulings on the round-1 critique (p3-3.4-groundwork, 2026-12-06)

Critique: `critique.md`, verdict **CHANGES_REQUESTED (Critical 1, Important 2, Minor 10)**. Every finding below is
accepted as a **binding requirement** for the cut's revision 2; the architect chooses the mechanism where options are
given. Nothing here re-opens `answers.md`.

## Critical

| # | Finding | Ruling |
|---|---|---|
| C1 | The KS-25 oracle cannot fail for a Tap that fires at its key-up and also waits for its DoubleTap window: `gestures.rs:276` re-mints the press record's `seq` at that key-up, so one consumed record per step stays green; `P1` proves only the due-Hold path | **Implementation must not start.** The oracle must be sound for the window path: a fire must be impossible to satisfy with a record removed without one. Two acceptable mechanisms: (a) the record identity survives the re-arming, or (b) fire-removals are separated from non-fire removals. The cut must name which one it takes and must demonstrate a red for **both** paths - the due-Hold path (`P1`) and the Tap-fires-at-key-up-then-waits path - with the real failure message. |

## Important

| # | Finding | Ruling |
|---|---|---|
| I1 | C3's executor pin waits for "the second message's window procedure" after posting a *thread* message: a NULL-hwnd message has no window procedure, and `Executor::start` gives the test no window on the executor thread, so the test is red on correct code | **Allowed to change the actor:** C3 may call the shared loop on a **test-owned thread** with its own queue and its own message-only window, as the spec's "own queue, message-only window, no hook, no injection" reads. The cut must name the observable second message and what makes the test red when `MWMO_INPUTAVAILABLE` is replaced by `MWMO_DEFAULT`. |
| I2 | The bench plan keeps the actor that binding answer Q5 overruled, with a wrong reason (`--lib` builds no elevated harness) | **`answers.md` Q5 governs.** Rewrite section 10.2, section 12 `M-B1` and section 15 Q5 to "the tester runs it, no owner presence required", and drop the manifest reason. |

## Minor (all accepted)

| # | Requirement |
|---|---|
| M1 | The R16 row must state `R16 p50 <= R12 p50 + 20 us` **on HEAD, with R12 in the same run**, p99 reported - not an evidence row against the parent, and not the superseded ruling L2. |
| M2 | The one-wait scan must also assert the **count per allowed file**: exactly one `MsgWaitForMultipleObjectsEx(` in `src/platform/message_loop.rs` and exactly one in `src/hook/watchdog/mod.rs`. |
| M3 | **Do not migrate the three further scans** (`keyboard_hook_callback.rs:1656`, `system/system_function.rs:362`, `hook/watchdog/mod.rs:2816`). Correct section 1's wording ("every scan of the package" is false as planned) and record them as follow-up **FU-S1** with that file:line list. Lane 4 (`p3-3.1-input-module`) replaces the paste injection-site scan with its own `SendInput(` scan and is the natural place to absorb the two injection scans. |
| M4 | The backtracking bound goes on the **fires side only**; a step with no suspicious fire passes whatever the size of `consumed`. State how reachability was checked (the maximum `consumed` per step over the scripts). |
| M5 | `code_lines` must yield **exactly one entry per source line** (empty inside a multi-line string or a block comment), pinned by a unit test, because three scans take the vector index as the file's line number. |
| M6 | The FU-1 guard must be the **first statement after a successful `hook.install()?`**, and the scan must assert that nothing (`main.refresh_foreground()`, a `log::info!`) sits between the two. |
| M7 | State the verified import: `windows::Win32::Foundation::{HANDLE, WAIT_EVENT, WAIT_OBJECT_0, WAIT_FAILED}` with feature `Win32_Foundation`; drop `Win32_System_Threading` from that row. |
| M8 | The red-first ledger must name the **tree each mutation runs on**: `M-FLAG` runs on the C2 tree (or on the parent at `executor/mod.rs:740`). |
| M9 | `Pumped::Wake`'s doc must say the wake message is **consumed** (`PM_REMOVE`) and that only the messages behind it stay queued. |
| M10 | State whether the rewritten shape scan reads the next code entry or the next **non-empty** code entry after the wait, and that the second scan's `between[..4]` still holds when comment entries are present. |

## Open questions (critic's, ruled here)

1. **KS-25 on the symmetry properties too:** yes. The check runs at `SYMMETRY_SEEDS` (556) as well, and the cut restates the expected `engine::properties` time with that included.
2. **R19w:** carry lane 1's rule into `M-B1` - when the foreground window has no title the row is `NOT MEASURED` and is excluded from every gate, and the tester reports that status explicitly instead of skipping the comparison silently.
3. **`push_step`:** it **moves** the two per-step vectors out; a unit test pins that a step after a `repeat` step reports an empty `armed`.

## How revision 2 is delivered

- **Delta-scoped.** Patch `cut.md` in place with the edit tool; do not rewrite the file. A `write` over the whole file lost chunk 1 in round 1 - check the line count after every edit.
- Add a short **"Revision 2"** section near the top listing, per finding (`C1`, `I1`, `I2`, `M1`-`M10`, `O1`-`O3`), what changed and where.
- The last line stays `CUT READY`. The twelve-commit map keeps its shape unless a finding forces a change; if it does, say which commit moves and why.
- No repository file is touched.


## Addendum of 2026-12-06 (after revision 2): M8 as delivered

Revision 2 reports that ruling M8 could not be met literally: I1 moved the executor's `MWMO_INPUTAVAILABLE` flag into
a new production function `wait_for_work` that commit C3 adds, so the `M-FLAG` red can only be observed on the **C3
tree**, not on the C2 tree and not on the parent at `executor/mod.rs:740`. The architect states this with its reason in
sections 7.4 and 9.4 and in the Revision 2 table.

**Ruling:** accepted. M8's requirement is that the ledger names the tree each mutation runs on, so the developer does
not look for a line that is not there; the C3 tree is named, with the reason. The acceptance line "red with the flag
removed" is unchanged and is proven on the C3 tree. No other mutation's tree changes.

## Rulings on the round-2 critique (2026-12-06)

Critique: `critique_r2.md`, verdict **CHANGES_REQUESTED (Critical 2, Important 1, Minor 1)**. Every finding is accepted
as a binding requirement for revision 3. All other round-1 findings are recorded as RESOLVED as delivered and must not
be touched again.

| # | Finding | Ruling |
|---|---|---|
| C1 | The collector's fire-site list names two unconditional removals (`press` `gestures.rs:180`, `release` `:249`), which contradicts the cut's own "a re-arm appends nothing". Under the literal list P2's double fire passes at its key-up step; under the sound reading P2's red is real but carries the `unresolved` message, not the `already fired` one the cut predicts | **Accepted.** The collector appends **only at fire sites**; a removal without a fire appends nothing, and the cut says so at the list itself, not only in prose. The cut states P2's **real** failure message (`unresolved`), and keeps P1's message as verified. A second fire that `Engine::reset` (`mod.rs:745`) can prevent must not be the only thing that catches the defect. |
| C2 | The positional pairing is structurally crossed in `on_timer` (`gestures.rs:355-379`): own record removed first, closed windows fired, own action pushed last, so `consumed` and `fired` disagree; two Tap+DoubleTap keys released inside their windows in `tap_double_tap` make the check fail on a correct engine | **Accepted, with the critic's mechanism: pair by key and press number, not by index.** Each fire carries the `(key, press number)` it consumed, the harness chains the press number across the window re-arm, and the check is "no press number appears twice among the fires, and every fire names a press of the key its binding names". This removes the dependence on any removal/push adjacency and cannot be crossed by `on_timer`'s order. The cut must show that the `tap_double_tap` two-key case is green. |
| I1 | The ledger names, for four rows (P1/P2/M-REP on C7, X4 on C8, C10's names on C9), a tree that lacks the test observing the red, while C6's and M-FLAG's rows use the opposite criterion | **Accepted.** One criterion for every row: the tree named in the ledger must contain **both** the mutation site and the test that observes the red. Fix the four rows; keep C6 and M-FLAG as they are. |
| M1 | P1's promised second red cannot run: `Scenario::fail` diverges at the key-up step (`testing.rs:1096`) | **Accepted.** Either give the second red a mechanism that reaches it, or drop it. The cut must not promise a red that cannot occur. |
| O2 (critic's open question) | The "already fired" branch | **Accepted as recommended:** the branch either gets a mutation that reaches it, or the cut marks it unexercised and says so. |

### Scope of revision 3

- Delta only, confined to the oracle (section 8.3 and its sub-sections), the red-first ledger (section 9.4), the commit
  map rows the ledger change touches, and the Revision table. Nothing else in the cut moves.
- The Revision table gains a **"Revision 3"** entry per finding (`C1`, `C2`, `I1`, `M1`, `O2`).
- If the key-and-press-number pairing cannot be made sound within this scope, say so and fall back to the smaller check
  the spec literally asks for - "each press fires at most one of its Tap, Hold and DoubleTap", derived from harness-side
  press identity alone, with the engine-side collector removed. That fallback is a scope reduction and would be reported
  as such, not silently substituted.

## Rulings on the round-3 critique (2026-12-06)

Critique: `critique_r3.md`, verdict **CHANGES_REQUESTED (Critical 0, Important 1, Minor 2)**. The round-1 and round-2
Criticals are recorded as resolved and are closed. The three remaining findings are mechanical and are accepted as
binding fixes; they do not change the design, so no fourth critique round is run - the orchestrator verifies the fixes
directly and the developer re-checks them before implementing C10 and C11.

| # | Finding | Ruling |
|---|---|---|
| I1 | Under the single ledger criterion, `M-TICK` still names the C10 tree, whose Delay test makes one pass (`executor/mod.rs:1015-1035`), while the row's predicted red says "in all three attempts" - a retry only C11 adds | **Accepted.** The `M-TICK` row names the **C11 tree**. The acceptance line "the delay test ... still fails on a planted wait on the system tick" (`spec.md:87-88`) is then proven for the test C11 ships. |
| M1 | The coverage sentence names two defensive paths on a claimed identity, while the cut's own `unresolved` message names a third, and step 3 leaves that third undefined | **Accepted.** Either define the third path in step 3 and name all three in the coverage sentence, or state in one sentence why only two are reachable. No new mechanism. |
| M2 | Section 9.1 anchors `DelayTimer::arm` at `executor/mod.rs:714`, which is the run loop's `Arming` match; `arm` is at `:491` | **Accepted.** Correct the anchor to `executor/mod.rs:491`. |
| O1 | The claim-by-key rule could mis-assign when a multi-key gesture group shares a key with a single-key gesture binding that fires in the same timer step; the critic traced all nine configs and it is unreachable in this lane | **Accepted as recommended:** no change to C8's design. Recorded as follow-up **FU-O1**, to be settled by one synthetic config in lane 3 (`p3-3.2-seq-chord-matching`), which rewrites `gestures.rs`. Note written to `<orch>/p3-3.2-seq-chord-matching/notes-from-lane-2.md`. |

### Closing this round

After the three fixes the cut is **approved for implementation**.

## Ruling after review round 1 (2026-12-06)

Review: `review_r1.md`, verdict **APPROVED (Critical 0, Important 0, Minor 1)**.

**M1 - `spec.md:78-79` ("each error path (NoAnswer, Busy, ShuttingDown) keeps its test").** The reviewer found that
`NoAnswer` and `Busy` have no test on HEAD, exactly as on the parent, so nothing was lost, and `cut.md` section 11
maps the bullet to C4 alone. **Ruling: out of this lane.** The acceptance line is read as "no error path loses its
test", which holds. Adding the two tests is recorded as phase follow-up **FU-E1** in
`<orch>/phase-3/follow-ups.md`; nothing in this lane depends on it.

### After the tester's round 1 (2026-12-06)

Test: `test_r1.md`, verdict **GREEN**. Gate on `d692b65`: fmt 0, clippy 0, lib 1048 running / 1039 passed / 0 failed /
9 ignored, `ipc_roundtrip` 7, release build 0. Bench within every rule; R19w **MEASURED**. M-B2 20/20, M-B3 green.
Every ledger red reproduced verbatim; ten of the tester's own mutations, ten caught.

1. **Review M1 is closed in this lane, not deferred.** The tester found that `cut.md`'s claim that
   `main_thread.rs:2182`, `:2219` and `:2282` cover `NoAnswer`, `Busy` and `ShuttingDown` is wrong - all three
   assert `ShuttingDown` - and closed acceptance line A3 with a test-only commit `cfd2c5e` (two new tests, both
   proved able to fail, +2 s). The ruling above that put FU-E1 outside the lane is superseded: **FU-E1 is closed by
   `cfd2c5e`** and must be verified like any other commit. `review_r1.md` examined `d692b65`, so the reviewer
   reviews `cfd2c5e` as a delta.
2. **FU-T1 is in scope.** The main loop's twin test at `src/hook/main_thread.rs:1338` has no time bound and hangs
   under a planted pump mutation, while the executor's new twin reports within 1 s. A test that can hang stalls the
   gate of this lane and of the five after it. The tester adds the same kind of bound to the main loop's twin, test
   code only, as a second `Tests:` commit, and re-runs the three gates on the new HEAD.
