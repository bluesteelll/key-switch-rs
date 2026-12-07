Critical 0 / Important 1 / Minor 2

# Critique round 3: p3-3.1-input-module, the builder half of roadmap item 3.1

Examined `cut.md` (926 lines, Revision 2) in full against the second half of `rulings.md`, `critique_r2.md` and the tree
at `fc97949ba1037edf55eb24a41129fa2d460c8156`. Nothing was executed: no cargo command, no test, no build, no hook, no
injection, no registry write. Verdict: CHANGES_REQUESTED. Six of the seven items are closed; K2-I1 is still open, because
C1's own Files and Invariant were not updated. Two findings are new, K3-M1 and K3-M2, both Minor.

**One correction to my round-2 report.** Its "Lines they sit on" total said 174. The per-file line counts in that table
were right and their sum is 164, which is what the architect now states. The occurrence counts - 184 links, 165 on the
pages the lane edits, 19 on the pages it does not - were right, and I reproduce them below.

## 1. The seven items of this round

| Item | Status | Evidence |
|---|---|---|
| K1-I5 | closed | D15's table counts occurrences and gives both numbers, and they reproduce on the tree: 184 links on 164 lines, 165 on the pages the lane edits, 19 on the pages it does not (12 into files whose lines move, 7 into `src/config/default_config.ron`). The false sentence is gone, C9's record reconciles against the occurrence column, and every line of the hand-off list checks out (`overview.md:16`, `:17`, `:21` twice, `:22`, `:26`, `:29`; `roadmap.md:610`, `:1044`, `:1045`; `config/README.md:5`; `triggers-conditions.md:132`). One sentence of the hand-off summary still says 11: K3-M1. |
| K2-I1 | still open | D16 (`:571`, `:589`) and section 6's row for `src/hook/keyboard_hook_callback.rs` state the widening and P = `master` + C1, but C1's own Files (`:716`) and Invariant (`:718`) still read "`src/bench.rs`, `CHANGELOG.md`" and "no product code changes. `git diff --stat master..C1 -- src` lists `src/bench.rs` only", while Revision 2's table (`:41`) claims that C1's invariant says the visibility is the only product change. |
| K2-M1 | closed | Section 4 (`:656`) reads "The module's own `unsafe` count is three (D4): the `SendInput` call, the `MapVirtualKeyW` call and the slice `records_prefix` builds." |
| K2-M2 | closed | D9 defines `pub(crate) fn send_mask() -> u32` - what it builds, what it records, which counter it bumps, why it lives one commit - and D3 names it beside `send_press` as the hook path's other entries; section 6 lists it as "C4 only, deleted in C5" and its `CHANGELOG.md` row names C8; C4's What and C5's Files agree. |
| K2-M3 | closed | D12 item 3 and C2's What name all three watchdog scans; the third is described with its four whole files, its four signatures in two other files, its five tokens and its range `:2849-2904`; C2's Pins say "the three watchdog scans keep their assertions". |
| K2-M4 | closed | D6 declares `[u32; 256]` and `lookup -> u32` with a "One representation" paragraph, 1024 bytes and a `size_of::<ScanTable>() == 1024` pin; D7 derives `wScan = (raw & 0xFF) as u16` and the flag from the masked byte in `input_of` alone; R-7 names `ScanTable::ZERO`; a `[u16; 256]` table is a rejected alternative; Pause's `0xE11D45` is assertable, so no truncation can be absorbed as a machine disagreement. |
| K2-M5 | closed | D15 derives `#L17-L24` from the file as it will be (22 lines today, plus one doc line and `pub mod input;` after `pub mod foreground;`), section 6's row for `src/platform/mod.rs` says the same, the prose list gains `message_loop.rs`, and the developer re-derives the range from the committed file. The architect's `:17-24` is right; the `:17-23` in my round-2 finding and in the ruling covers seven of the eight declarations. |

### 1.1 Also settled, not findings

- **The `:222` slip.** Section 1.5's row and D15 name `book/src/config/keys.md:223` and say that `:222` is the `PressKey`/`Key` bullet; no citation in the cut uses `:222`.
- **Question 1, R21's table.** D16 and C8 state that R21's setup calls `input::init_scan_table()` once before the samples, so the row reads the real table.
- **Question 2, a second machine.** D7 has an "A second machine, CI included" paragraph (`:342`). It reconciles the developer's and the tester's machines and names CI without covering it: K3-M2.
- **Question 3, the K1-I1 bite output.** C4 records the failing output of the temporary edit in `impl.md`.
- **The two harmless inaccuracies.** D16 now says R19 reaches `carry_out`'s early return like R12, and D15's `keys.md` row names `:228-229`.
- **The architect's own consistency fixes.** D3 names `send_mask` beside `send_press`, and D12 item 3 says it re-points every user of the shared pair.

## 2. What is still open, and what is new

### 2.1 K2-I1, still open (Important): C1's Files and Invariant were not updated

**Where.** C1's Files (`cut.md:716`) and Invariant (`cut.md:718`); D16's "How R22 reaches `carry_out`" (`:571`) and "Where
the rows live" (`:589`); section 6's row for `src/hook/keyboard_hook_callback.rs`; Revision 2's table (`:41`).

**What is right.** The mechanism itself is sound and I checked it. `carry_out` is `pub(super)` at
`src/hook/keyboard_hook_callback.rs:312`; `src/hook/mod.rs:9` declares the module and re-exports nothing; the bench is
`crate::bench` (`src/lib.rs:16-17`) and already imports the module (`src/bench.rs:210`) and builds a `KeyboardHook`
(`:1597`); `Decision` is a `pub struct` with `pub` fields. Widening to `pub(crate)` is free of side effects the cut does
not mention: no scan pins a visibility (`pub(super)` appears in `src` only as declarations in `src/engine/*`,
`src/hook/*` and `src/logging/testing.rs`), `src/lib.rs` carries no crate-level lint, `pub(crate)` does not reach the
`swch` binary, and `carry_out` stays used in a release build by the callback and by the drain, so no dead-code warning
appears. The edit moves no line number, so P's line numbers equal master's in every file but `src/bench.rs`.

**Problem.** The ruling asks for three things: the mechanism, a sentence in C1's invariant that the parent differs from P
only in bench code and in that visibility, and R22's P measured on that tree. The cut has the first and the third, and the
second is not there. C1's Files still lists `src/bench.rs` and `CHANGELOG.md`, and C1's Invariant still reads "no product
code changes. `git diff --stat master..C1 -- src` lists `src/bench.rs` only." D16 and section 6 say the opposite, and
Revision 2's table says C1's invariant was changed.

**Consequence.** A developer who follows C1 writes a commit that does not compile: R22 calls `carry_out`, which is still
`pub(super)` on that tree, so P does not exist and the lane's only action-path gate has no parent measurement - the
round-2 failure, one commit later. A developer who follows D16 writes a commit that fails C1's own stated check, and the
tester running `git diff --stat master..C1 -- src` sees `src/hook/keyboard_hook_callback.rs` in a tree the cut says
touches bench code only.

**Confidence.** CONFIRMED (read in the cut; the mechanism checked in the code).

**Breaks.** The orchestrator's ruling on K2-I1, D16's own text, and section 6's touch set.

**What is needed.** C1's Files names `src/hook/keyboard_hook_callback.rs`; C1's What names the widening; C1's Invariant
says that the only product change is `carry_out`'s visibility, one word on one line, which moves no line number, so that
`git diff --stat master..C1 -- src` lists `src/bench.rs` and that file with a one-word diff.

### 2.2 K3-M1 (Minor): the hand-off summary still counts 11 links

**Where.** D15's "Handed to the Phase 3 book sync, with anchors" (`cut.md:553`).

**Problem.** The sentence reads "the 11 permalinks at `f4c1fb6` into files whose lines the lane moves, listed above".
The enumeration two paragraphs above names 12 (`book/src/overview.md` 7, `book/src/roadmap.md` 3,
`book/src/config/README.md` 1, `book/src/config/triggers-conditions.md` 1), R-16 says 12 and Q4 says 12.

**Consequence.** The Phase 3 book sync, told 11, re-pins 11 and leaves one link into `src/core/windows_actions.rs` on
`book/src/overview.md:21` pointing at moved lines - the stale permalink K1-I5 exists to prevent - and a reviewer checking
the summary against R-16 finds a contradiction in the same section.

**Confidence.** CONFIRMED (text of the cut; the 12 lines verified on the tree).

**Breaks.** The ruling on K1-I5 (the hand-off list), R-16, Q4.

**What is needed.** `11` becomes `12` in that sentence.

### 2.3 K3-M2 (Minor): D7's second-machine rule reconciles two runs on one machine and names CI without covering it

**Where.** D7's "A second machine, CI included" (`cut.md:342`); D16's "the tester runs the official set in its own
worktrees"; C6's Verification.

**Problem.** The paragraph says the documented values are asserted on the developer's, the tester's and CI's machines,
then corrects an expected value to "the value the developer's and the tester's machines both report" and stops the lane
only "if those two machines disagree with each other". D16 says the tester runs in its own worktrees, so those two runs
are on the same machine with the same layout and cannot disagree; the only genuinely different machine is CI, and the rule
gives no answer when CI alone reports a different value.

**Consequence.** A CI-only disagreement - an OS or driver difference for a key the cut itself calls layout-independent -
leaves the correction committed to the developer's value, CI's run of the same test red, and no stated path, while the cut
forbids `#[ignore]`, a weakened assertion and a red test at the end of C6. The phase's rule that a REWORK stops the phase
would then apply to a case the cut could have named.

**Confidence.** CONFIRMED that the rule does not cover CI (text). PLAUSIBLE that it bites: no value was measured, and the
keys are layout-independent by the cut's own claim.

**Breaks.** The ruling on K1-I4 ("state what happens when the machine reports a different value") and the cut's own "no
test may be left red at the end of this commit".

**What is needed.** One sentence for the third machine: either the same stop-and-report rule when CI's value differs from
the corrected one, or a statement that the correction is not committed until CI agrees.

## 3. What I checked and found sound

I re-read the whole revised cut, not only the sections Revision 2 touched, because a change in one section can break an
untouched one. The following were walked and are sound; none of them is a finding.

- **The hook path.** The module's two entries are `send_press` and `send_mask` (D3, D9). Both build their batch and hand
  it to `send_counted`; neither takes a lock, queries a process or reads a window. The only Win32 lookup the module adds,
  `MapVirtualKeyW`, runs when the table is built, not per event (D6, D7, C8). `send_mask` exists for one commit (C4) and
  is removed in C5, so the mask path is not a permanent addition to the callback.
- **Thread ownership.** `init_scan_table()` runs on the main thread before the hooks are installed (C8; D16's R21 setup),
  so no event can read a half-built table. D6, D7 and the commits show one writer at start-up and lookups afterwards: no
  new lock, no new borrow and no new shared mutable state on the callback. No hook, window or WinEvent callback changes
  owner in this cut.
- **The engine stays pure.** `ScanTable` and `input_of` live in `src/platform/input.rs`; nothing under `src/engine` gains a
  Win32 call, a clock, a lock or a thread. D7's derivation - `wScan = (raw & 0xFF) as u16` and the flag from
  `((raw >> 8) & 0xFF) == 0xE0` - is arithmetic on a table, not an OS query.
- **The injected-event sentinel.** The events the module synthesizes keep `dwExtraInfo: injected_sentinel()`, and the
  callback's `is_injected_event` test stays ahead of every decision. No new `SendInput` call site bypasses it, and no
  constant is hard-coded.
- **Suppression and key lifetime.** The cut moves the construction of inputs, not the decision that suppresses an event.
  Which key-up is suppressed, the auto-repeat ownership of the binding that won the key-down and the `PressKey` release
  of the trigger's own modifiers are unchanged by D7, D9 and the commits' What lines.
- **Gesture timing.** No timer token, no `Scheduler` method and no timer generation changes. The module has no clock and
  no deadline, so it cannot race a gesture window.
- **Config and hot reload.** No schema field, no loader path and no reload step is touched, so there is no user-visible
  config break and no reload semantics to get wrong.
- **IPC, elevation and the CLI.** `src/ipc.rs`, `src/bin/swch.rs` and the manifest are outside the commit matrix; the
  module is compiled into the daemon only.
- **The touch matrix.** Section 6's rows and the R-codes agree with the Files lines of C1..C9 everywhere I checked, and
  the row for `src/hook/keyboard_hook_callback.rs` names exactly the commits that touch it (C1, C2, C4, C5). The single
  disagreement is C1's own Files and Invariant, which is K2-I1.
- **The permalink arithmetic.** 184 links on 164 lines, 165 on the pages the lane edits, 19 on the pages it does not
  (12 into files whose lines move, 7 into `src/config/default_config.ron`), and every line of the hand-off list sits at
  the anchor the cut names on the tree at `fc97949`. The only stale number is K3-M1.
- **The visibility widening.** `pub(crate)` on `carry_out` is reachable from `crate::bench`, pins no scan, trips no
  crate-level lint, does not reach the `swch` binary, leaves no dead code in a release build and moves no line number.
  Only C1's text is missing.
- **Owner decisions.** Nothing in the cut reopens exact modifier matching, `allow_extra_modifiers`, the auto-repeat
  default, the RON config, the `log`-based logging, the AutoHotkey-style key output under held modifiers or the
  `uiAccess` deployment decision. The cut names no new dependency and no async runtime.

## 4. What I did not examine

- **Nothing was executed.** No `cargo check`, no `cargo fmt --check`, no `cargo clippy`, no test, no build, no hook, no
  injection, no registry write. Every claim about compilation - that the bench reaches `carry_out` through `pub(crate)`,
  that `size_of::<ScanTable>() == 1024` holds, that the module compiles on its own - is read from code and arithmetic,
  not from a compiler or a test run.
- **The latency rows.** R22 and the other bench rows are not measured here; the lane's bench comparison rules belong to
  the results-analyst, and the bench itself is an ignored test I must not run.
- **Windows behaviour on this machine.** What `MapVirtualKeyW` returns for Pause and for the `0xE0` flag, and whether the
  documented scan values hold on the owner's layout, were read from the cut and from the API contract, not observed.
- **The book as rendered.** The permalinks were counted with a text search, the same way C9 counts them. I did not build
  the book, did not check a rendered anchor and did not open the pages behind the links.
- **Files outside the cut's reach.** `src/bin/swch.rs`, the executor, the watchdog's decision logic, the logging writer
  and the IPC protocol are unchanged by this cut and were not re-examined in this round.
- **The git history.** I read the tree at `fc97949` only; I did not diff the lane's branch point against master and did
  not read any commit between them.
- **Round-1 material.** `spec.md`, `notes-from-lane-3.md` and `phase-3/follow-ups.md` were read in round 1 and were not
  re-read against Revision 2 except where a ruling cited them.

## 5. Open questions

1. **What after-count does C9 expect?** C9's Invariant counts occurrences "before the commit and again after it" and
   states the expected value only for the before-count (165 on the edited pages). The check that would settle it: the
   architect states the after-count, or says that the after-count is whatever the re-pointed links give and that only the
   before-count is asserted. I do not raise it as a finding, because the before-count is the number that must hold and it
   is stated; a developer following C9 literally, though, has no expected value for the second half of the check.
2. **Does CI report the same scan values as the owner's machine?** K3-M2's consequence depends on it. The check that
   would settle it: one CI run of the new test on the branch after C6, or a statement in the cut that the asserted
   values are independent of the OS build and the keyboard layout by documentation rather than by measurement.

CRITIQUE DONE
