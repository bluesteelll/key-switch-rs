Critical 0 / Important 2 / Minor 4

# Critique round 2: p3-3.1-input-module, the builder half of roadmap item 3.1

Examined `cut.md` (893 lines, Revision 1) in full against `rulings.md`, `critique.md` and the tree at
`fc97949ba1037edf55eb24a41129fa2d460c8156`. Nothing was executed: no cargo command, no test, no build, no hook, no
injection, no registry write. Verdict: CHANGES_REQUESTED. Seventeen of the eighteen round-1 findings are closed;
K1-I5 is still open. Five findings are new: K2-I1 (Important) and K2-M1 to K2-M5 (Minor).

## 1. The eighteen findings of round 1

| ID | Status | Evidence |
|---|---|---|
| K1-I1 | closed | D3's table spells the Unicode record out (`wVk` 0, `wScan` the unit, `KEYEVENTF_UNICODE` plus `KEYEVENTF_KEYUP`, `time` 0, the sentinel, no table read) and D7 restricts the high-byte rule to `Stroke::Key`; D3's Pins pin `0xE000` down and `0xE0FF` up, C7 pins `text_strokes("a\u{E000}b")`, and C4 names the temporary edit that makes the pin fail and says it is never committed. |
| K1-I2 | closed | D3's sender table names the type and its home (`[MaybeUninit<INPUT>; BATCH_CAPACITY]` on `send_counted`'s own frame, `from_fn`, no heap), rejects `Vec<INPUT>` there and allows it in `send_strokes`; section 5's table states what each class builds (2 or 4 record writes, "no record buffer" for the two classes that send nothing) and the paragraph after it gives no nanosecond figure, pointing at R21. |
| K1-I3 | closed | D5 defines `len` (the true stroke count), `truncated` (`n > BATCH_CAPACITY`) and `sent` (forced, else `n`) for one ring entry per send call; D8 sends the whole text in one `send_strokes` call and its Pins run the 2,000-character test through `sequence::type_text` and through `Win32Runner::action`; section 8 maps the spec line. |
| K1-I4 | closed | D7's "When the machine disagrees" states one rule (the derivation, checked against what the table returned) and one expectation (the documented values), corrects the expectation before C6 is committed, records key, both values and the layout in `impl.md`, forbids `#[ignore]` and weakening, and opens FU-I5 when the measured value changes what is sent; R-12 and C6's Verification repeat it. |
| K1-I5 | still open | The file set is complete and verified (section 2.1), but D15's per-file numbers are line counts, not the permalink counts the rule claims, and the sentence that says the two coincide is false for five files; the hand-off to the Phase 3 book sync names 11 links where 12 exist. |
| K1-I6 | closed | D15's rows name `actions.md:441` and `keys.md:223`; on the tree the `Combo` bullet with the `is_modifier` and `press_combo` citations is `book/src/config/keys.md:223` (`:219` is the `wScan = 0` sentence, `:222` the `PressKey`/`Key` bullet). The cut's `:223` is right; the `:222` in my round-1 finding and in the ruling is the slip. |
| K1-M1 | closed | D10's "A send empties the batch" says `Batch::clear` sets `len = 0`, `mask = false` and `keys = false` and that an empty batch returns at once; D11's Pins add the decision that overflows into two batches. |
| K1-M2 | closed | D16 says R12, R12m and R12m2 return at D10's early return, R4's F13 half builds a batch, and R28 is gated by its own bound; the row doc agrees (`src/bench.rs:53-54`, `:55-59`, `:60` are the unbound A; `:28-30` is F13 plus unbound A; `:126-128` is R28's bound). |
| K1-M3 | closed | D12 item 5 and C4's Pins add `src/platform/input.rs` to the fixed list; on the tree that list is exactly six entries at `src/hook/keyboard_hook_callback.rs:1695-1704`, the assertion is `assert!(files.len() >= 15, ...)` at `:1706`, and the scan reads `non_test_lines` at `:1716`. |
| K1-M4 | closed | D5 puts the whole recorder block before `mod tests` and reads the flag through `real_send_requested()`; `production_lines` (`src/scan.rs:262-268`) returns the lines before the `#[cfg(test)]` + `mod tests {` pair, so a `#[cfg(test)]` item above the module is counted, and a `#[cfg(test)]` line followed by an item line does not match the pair. |
| K1-M5 | closed | D9 gives `send_press` the test caller `send_press_records_one_key_press` and says no `#[cfg_attr(test, allow(dead_code))]` is added; C4's Pins repeat it. |
| K1-M6 | closed | D1's Consequence and section 6's row for `src/core/executor/paste.rs` both say `:166` and `:170` do not change, because D14 keeps `press_combo` and `release_unreleased` in `src/data/sequence.rs`. |
| K1-M7 | closed | D15 states the basis (the permalinks at the sha the page's facts line names) and counts per file; `audit.md` is excluded with the reason, and on the tree no `f4c1fb6` link on that page points into a file the lane edits (the KS-36 location links at `book/src/audit.md:681` are at `7cb3521`). |
| K1-M8 | closed | D12 item 3 keeps `logging`'s single panic message (`src/logging/mod.rs:315`) in the shared `fn_lines`, deletes the watchdog's own `fn_lines` and its two messages, and turns `allowed.contains(line)` into a range test. A third watchdog test also uses the pair and is not named: K2-M3. |
| K1-M9 | closed | D15's hand-off list names `book/src/roadmap.md:1002` as closed by the order test of C5. |
| K1-M10 | closed | D7, R-5, FU-I3 and M7 all say `0x45` is NumLock's scan code. |
| K1-M11 | closed | D6 places `init_scan_table()` after `MainState` and before the `installed` check; on the tree `MainThread::new` is `src/hook/main_thread.rs:706-752`, `GestureTimers::new()?` at `:707`, `MainState` at `:713-717`, the check at `:718-730`. |
| K1-M12 | closed | D15 quotes one wording for known-issues row 38 and `audit.md:680` and says the audit page changes on that line only; on the tree the status line is `book/src/audit.md:680`, the location links are `:681`, and rows 34, 38 and 103 are at `book/src/config/known-issues.md:78`, `:82`, `:171`. |

## 2. What is still open, and what is new

### 2.1 K1-I5, still open (Important): the per-file table counts lines, not permalinks

**Where.** D15's "The permalinks to re-pin, per file" (`cut.md:492-521`), its hand-off paragraph (`cut.md:525-527`) and C9's
Invariant.

**What is right.** The file set is complete. Every source file section 6 lists is in the table, the four files with no links
really have none (`src/data/paste.rs`, `src/core/executor/paste.rs`, `src/core/executor/testing.rs`, `src/scan.rs`),
`CHANGELOG.md` carries no permalink, no page permalinks into `book/`, and `book/src/architecture.md:30` is edited and
re-pinned in this lane as the ruling asks.

**Problem.** The table's numbers are line counts. D15 says they are occurrences and adds: "for one file every occurrence
sits on its own line, so `rg -c` and `rg --count-matches` give the same number". On the tree that is false for five of the
fourteen files. Measured over the whole repository at `f4c1fb6` (occurrences, then lines):

| Source file | Occurrences | Lines | D15 says |
|---|---|---|---|
| `src/core/windows_actions.rs` | 31 | 27 | 27 |
| `src/data/sequence.rs` | 24 | 20 | 20 |
| `src/hook/keyboard_hook_callback.rs` | 46 | 38 | 38 |
| `src/hook/main_thread.rs` | 36 | 34 | 34 |
| `src/hook/watchdog/mod.rs` | 12 | 10 | 10 |
| the other nine files | 35 | 35 | 35 |
| **Total** | **184** | **174** | **164** |

Examples: `book/src/overview.md:21` holds two links into `src/core/windows_actions.rs` (`#L17-L51` and `#L182-L206`);
`book/src/architecture.md:230`, `:235` and `:236` hold two, two and three links into
`src/hook/keyboard_hook_callback.rs`. Twenty links are therefore unaccounted for, the second and third columns are line
counts too (165 links on the pages the lane edits, not 146; 12 on pages it does not edit, not 11), and the hand-off list
is wrong: it names `book/src/overview.md` 6 (`windows_actions.rs` 1, ...), where that page carries 7 links into files
whose lines move, two of them into `src/core/windows_actions.rs`.

**Consequence.** C9's Invariant asks the developer to record "per source file, how many links were re-pinned"; against
this table the record can never reconcile (27 against 31 for `windows_actions.rs`), so the completeness of the re-pin
cannot be checked from the cut. The Phase 3 book sync, working from the hand-off's per-file counts, re-pins 6 links on
`book/src/overview.md` and leaves one link into `src/core/windows_actions.rs` pointing at moved lines - the stale
permalink this finding exists to prevent.

**Confidence.** CONFIRMED (measured on the tree; the cut's numbers match my line counts exactly).

**Breaks.** The orchestrator's ruling on K1-I5 ("measured permalink counts per file"), Q4's amended recommendation, and
lane 3's convention that a page's links resolve at the sha its facts line names.

**What is needed.** Recount per file by occurrences (or say plainly that the table counts lines and give both numbers),
correct the three totals and the hand-off list, and delete the sentence that claims the two counts coincide.

### 2.2 K2-I1 (Important): R22 cannot call `carry_out` from the bench, and C1 forbids the change that would let it

**Where.** D16's row table and "How the rows are built"; C1's Files and Invariant; `src/hook/keyboard_hook_callback.rs:312`;
`src/hook/mod.rs`; `src/bench.rs:210`; `src/lib.rs:16-17`.

**Problem.** D16 defines R22 as "`carry_out` of `Decision { mask: true, fire: [PressKey(VK_LEFT)], .. }` through the
recorder, 2000 samples", with "the 2000 decisions ... built before the samples and moved out of a `Vec` one by one", and
makes it the gate `H R22 p50 <= P R22 p50 + H R21 p50`. C1 adds R22 to `src/bench.rs` on the parent tree and states
"Invariant: no product code changes. `git diff --stat master..C1 -- src` lists `src/bench.rs` only." On the tree
`carry_out` is `pub(super) fn carry_out(hook: &KeyboardHook, decision: Decision) -> bool`
(`src/hook/keyboard_hook_callback.rs:312`); `src/hook/mod.rs` declares the module and re-exports nothing;
`src/hook/main_thread.rs:97` imports it with a private `use`; `src/bench.rs:210` imports only `get_hook` and
`keyboard_hook_callback` from that module; and `mod bench;` is at the crate root (`src/lib.rs:16-17`). `pub(super)`
makes the function visible in `crate::hook` and its descendants, and the bench is `crate::bench`. Everything else R22
needs is reachable (`Decision` is a `pub struct` with `pub` fields, `src/engine/mod.rs:405-419`; `KeyboardHook::new()` is
already used by the bench at `src/bench.rs:1597`), so the visibility of `carry_out` is the only blocker.

**Consequence.** C1 as written does not compile. The lane's parent tree P = `master` + C1 does not exist, so R22 has no
parent measurement and the gate D16 calls "the explicit bound for the action path" cannot be computed. The developer must
either widen `carry_out` to `pub(crate)` inside C1 - breaking the stated invariant and putting a product change in the
bench commit - or drive `keyboard_hook_callback` with a synthetic event, in which case the row times `decide_event` plus
`carry_out` and the plan of 2,000 hand-built decisions is void. The cut says neither.

**Confidence.** CONFIRMED (traced in the plan and in the code).

**Breaks.** D16's R22 gate, C1's invariant, scope A9 (`phase-3/scope/3.1-input.md:490-495`), and the owner decision that
binds run with the lowest possible latency and that every cut states its effect on that path.

**What is needed.** State how R22 reaches `carry_out` on the parent tree: either the visibility change, in which commit,
and what it does to P, or a row that drives the callback and what it then times. Keep the gate's meaning - today's
`carry_out` with the mask, plus the build.

### 2.3 K2-M1 (Minor): section 4 still counts two `unsafe` blocks

**Where.** Section 4, "Two item kinds are unverified" (`cut.md:623`); D4; Revision 1 (`cut.md:14`); checklist item 13.

**Problem.** Section 4 ends with "The module's own `unsafe` count is two (D4)." Revision 1, D4 and checklist item 13 say
three: the `SendInput` call, the `MapVirtualKeyW` call and the slice `records_prefix` builds.

**Consequence.** D4's pin "the module has exactly three `unsafe` blocks" has no single source. A reviewer who checks the
module against section 4 counts the `records_prefix` slice as a fourth block and reports a defect that is not one, or
accepts a module that dropped the slice's invariant; the developer has no rule telling them which count the review uses.

**Confidence.** CONFIRMED (text of the cut).

**Breaks.** Rule 4 of `CLAUDE.md` as D4 applies it; nothing on the desktop.

**What is needed.** One count, in D4, and section 4 pointing at it.

### 2.4 K2-M2 (Minor): `send_mask` exists in two commits and in no decision, and section 6's commit list omits C8

**Where.** C4's What (`cut.md:719`), C5's Files (`cut.md:730`), section 6's module row and its `CHANGELOG.md` row
(`cut.md:670`), C8's Files and What (`cut.md:759-760`).

**Problem.** `send_mask` appears twice in the cut and nowhere else: no decision gives its signature, what it records or
which counter it bumps, and section 6's inventory of `src/platform/input.rs` (fourteen items plus the recorder and the
moved tests) does not list it. Section 6's `CHANGELOG.md` row lists C1, C4, C5, C6, C7 and C9, while C8 writes a
`CHANGELOG.md` **Added** entry.

**Consequence.** C4 must add a function the cut never specifies and C5 deletes it one commit later; a reviewer checking
section 6's inventory against C4's diff finds an item that is not there, and the touch set's commit column does not match
the commits' own file lists, so the "which commit touches what" check cannot be run from the cut.

**Confidence.** CONFIRMED (text of the cut).

**Breaks.** Section 6's purpose; nothing on the desktop.

**What is needed.** Either define `send_mask` in D3 or D5 - signature, what it records, which counter it bumps - and list
it in section 6, or state that C4 sends the mask through `send_counted` on a mask batch and that no `send_mask` exists;
and add C8 to the `CHANGELOG.md` row.

### 2.5 K2-M3 (Minor): a third watchdog test uses the helpers C2 deletes, and the cut names two

**Where.** D12 item 3; C2's What and Pins; `src/hook/watchdog/mod.rs:2849`, `:2869`, `:2886`; the cut's own section 1.1
row for the watchdog scans.

**Problem.** D12 item 3 and C2 say "the watchdog's two scans become range checks" and name
`no_key_data_leaves_the_raw_input_read` (`:2907-2935`) and
`the_buffered_read_answers_through_the_method_that_clears_its_buffer` (`:2938-2959`). A third test in the same file uses
both helpers the commit deletes: `the_watchdog_injects_no_input` (`src/hook/watchdog/mod.rs:2849`) calls `non_test_lines`
at `:2869` and `:2886` and `fn_lines` for four signatures in two other files (`src/hook/keyboard_hook.rs`,
`src/hook/main_thread.rs`), and collects a `Vec<(String, Vec<String>)>` of lines that the shared `fn_lines`'s
`RangeInclusive<usize>` return turns into a different shape. The cut's own section 1.1 records the four uses (`:2869`,
`:2886`, `:2914`, `:2944`).

**Consequence.** C2 as written does not compile in `src/hook/watchdog/mod.rs`: the helpers are gone while a third test
still calls them, and the developer migrates a scan the cut does not describe - one that reads five tokens (`SendInput`,
`keybd_event`, `mouse_event`, `KEYBDINPUT`, `INPUT_KEYBOARD`) across four files, which is the kind of scan a silent
reshape can weaken.

**Confidence.** CONFIRMED (traced in the plan and in the code).

**Breaks.** FU-S1's acceptance as C2 states it; nothing on the desktop.

**What is needed.** Name the third test and what it becomes, and say which of its five tokens the shared helpers must
still find.

### 2.6 K2-M4 (Minor): the scan table's value type is stated three incompatible ways

**Where.** D6 (`cut.md:273`, `:277`); R-7 (`cut.md:825`); D7's masked-form paragraph and Pins; D6's rejected alternative
(`cut.md:580`).

**Problem.** D6 declares `pub(crate) struct ScanTable { raw: [u16; 256] }` and `lookup(&self, vk: VIRTUAL_KEY) -> u16`.
R-7 says "`lookup` returns `ScanEntry::ZERO`", a type D6's rejected alternatives forbid and the cut never defines. D7
reasons about a 24-bit value - "`MapVirtualKeyW` may return a 24-bit value for Pause, `0xE11D45`, whose `raw >> 8` is
`0xE11D`" - and its Pins require, for every listed key, that "that value equals the documented one". A `u16` table cannot
hold `0xE11D45`: `from_map_virtual_key` must truncate to `0x1D45`, so the documented Pause value can never be asserted,
and D7's justification describes a value the table never holds.

**Consequence.** The read-only test of C6 - the lane's verification of the builder half of KS-36 - cannot be written as
specified for Pause: `assert_eq!(lookup(VK_PAUSE), 0xE11D45)` does not compile against `u16`. The developer must either
widen the table, which changes D6's type and its 512-byte figure, or assert a truncated value no documentation states,
which the cut's own rules forbid ("no assertion is ... weakened") or which the correction rule would absorb as a false
machine disagreement recorded in `impl.md`. The behaviour is the same either way (`wScan` `0x45`, no flag), so this is a
specification defect, not a behaviour change.

**Confidence.** CONFIRMED (text of the cut).

**Breaks.** D7's Pins as written, R-7's reference, and the K1-I4 rule the developer is told to follow.

**What is needed.** One type for the table's value - `u32` if the raw value is kept and compared with the documentation -
or an explicit statement that Pause's expectation is the low 16 bits and that the documented three-code sequence is not
asserted; and R-7 should name the type D6 defines.

### 2.7 K2-M5 (Minor): `architecture.md:30`'s permalink does not cover the module list it is cited for, and the list is already short

**Where.** D15's row for `book/src/architecture.md`; `book/src/architecture.md:30`; `src/platform/mod.rs`.

**Problem.** The `platform` row cites `[src/platform/mod.rs:1-15](.../src/platform/mod.rs#L1-L15)`. On the tree the file
is 22 lines: the module doc is `:1-14`, `:15` is blank and the seven `pub mod` lines are `:16-22`, so the cited range
shows the doc comment and none of the declarations; after D1 inserts `pub mod input;` they are `:17-23`. The same row's
prose list names six of the seven modules declared today (`timers.rs`, `priority.rs`, `foreground.rs`, `desktop.rs`,
`focus.rs`, `clipboard.rs`) and omits `message_loop.rs` (`src/platform/mod.rs:20`); the lane adds `input.rs`, so the row
will name seven of eight.

**Consequence.** The published architecture table's `platform` row lists module files that its own link does not show,
and the lane edits and re-pins exactly that line in C9, so both defects survive the re-pin unless the developer notices
them while making the edit.

**Confidence.** CONFIRMED (read on the tree).

**Breaks.** Nothing in the code; the published book's accuracy, on a line this lane owns for the next commit.

**What is needed.** While editing `:30`, re-derive the range so that it covers the declarations, and say whether the list
is meant to be exhaustive - then `message_loop.rs` joins it - or not, and say so in the sentence.

## 3. What I checked and found sound

1. **The module's import set (D1).** `src/platform`'s only `crate::` uses are in test modules (`foreground.rs:243`,
   `clipboard.rs:1048`, `message_loop.rs:74`, `priority.rs:54`), as D1 says. `names_the_log_crate`
   (`src/logging/mod.rs:320-328`) looks for `log::` not preceded by an identifier character, so
   `crate::logging::counters` does not trip the no-`log::` scan that takes the module with `None`.
2. **The recorder's placement and the scans (K1-M4, D12 item 1).** `production_lines` counts a `#[cfg(test)]` block above
   `mod tests`, and `code_lines` strips comments and literals, so the recorder's doc comments and the moved test's
   `#[ignore = "manual: ..."]` string cannot add a token. C3's predicted red matches my own count of the three tokens
   outside tests (`SendInput(` 1/3/1/1 in `windows_actions.rs`, `sequence.rs`, `keyboard_hook_callback.rs`,
   `system_function.rs`; `KEYBDINPUT {` 2/2/1/2; `injected_sentinel()` 2 in `constants.rs` plus 2/2/1/2), and
   `MapVirtualKeyW(` and `force_real_send` are absent from `src` today.
3. **The scan table's placement (K1-M11).** Verified in section 1; `table()` uses `get()` and never `get_or_init`, so no
   path reaches `MapVirtualKeyW` from the hook thread, and the 256-entry bound with `0` above `0xFF` degrades to today's
   `wScan = 0` instead of panicking.
4. **D16's row classification.** R4, R11, R12, R12m, R12m2, R27, R27l and R28 are what the cut says they are. One
   inaccuracy with no consequence: D16 says R19 "does not reach `carry_out`", but R19 is the unbound A and reaches the
   same early return as R12, so it is untouched either way.
5. **The migration's effect on the scans' ranges.** D12 item 3 argues that the verdict cannot change because no token is
   searched inside a literal; the ranges `fn_lines` returns are re-derived over code lines as well. On this tree they do
   not move: every brace inside a string or a comment in the scanned functions is balanced
   (`src/hook/watchdog/mod.rs:324`, `:591`, `:628`, `:645`, `:699`, `:746`; `src/hook/keyboard_hook.rs:235`, `:244`,
   `:319`), and the only comment that names `mod tests {` (`src/hook/watchdog/mod.rs:2815`) is inside the tests module
   and does not match the pair. C2's Verification checks it empirically as well.
6. **The batch arithmetic (D2, D10, D11).** Sixteen strokes hold the mask and seven presses, every push adds two strokes,
   so `len` is always even and a press is never split between two calls; a send empties the batch and clears both kind
   flags. The counters' new meaning is stated in three places (the doc comments, `book/src/config/errors.md:272`, the
   CHANGELOG). One consequence worth knowing, not a defect: a mask-plus-key batch cut after two records bumps
   `menu_mask_short` although the mask went in whole, which is what the stated meaning says.
7. **The long-text mapping (K1-I3).** One `send_strokes` call, `len == 4000`, `truncated == true`, `sent == 4000`, one
   ring entry, no drop; the ring's eight entries hold it.
8. **The documentation anchors.** `book/src/config/keys.md:219`, `:223`, `:226`; `book/src/audit.md:680` and `:681`;
   known-issues rows 34, 38 and 103 at `:78`, `:82`, `:171`; `book/src/architecture.md:30`. The KS-19 warning at
   `keys.md:228-229` cites `press_vk`, which the lane deletes; the rule's "plain path" clause and the re-pin sweep cover
   it, though D15's row for the page does not name the line.
9. **The permalink file set (the closed half of K1-I5).** Every file section 6 lists is in the table, the four files with
   no links have none, `CHANGELOG.md` carries no permalink, and no page permalinks into `book/`.
10. **D1's cycle argument.** `src/engine/mod.rs:274-276` imports `core::windows_actions` and `data::*`, and the module
    imports neither, so no cycle closes through `platform::input`.

## 4. What I did not examine

- Nothing was executed. Every scan-code value, the 40-byte `INPUT`, the item kinds of `KEYEVENTF_EXTENDEDKEY` and
  `MAPVK_VK_TO_VSC_EX` in `windows` 0.62, and every latency figure remain unverified, as the cut says.
- The bodies of the functions whose ranges C2 re-derives, beyond the brace check of section 3.
- The executor's and the paste desk's code beyond the lines the cut names.
- `spec.md`, `notes-from-lane-3.md`, the scope report and the phase plan were read in round 1 and not re-read in round 2
  except where a ruling or a revised sentence cites them.
- The other lanes' cuts beyond the rows this cut cites.
- The bench: R21, R21v and R22 were not run.

## 5. Open questions

1. **Which table does R21 read?** C8 says R21 goes through `input::table()`, and the bench calls `MainThread::new()` in
   five places (`src/bench.rs:1596`, `:1621`, `:1700`, `:1812`, `:2259`), which after C6 fills the table. If R21 runs
   before any of them it measures the `ScanTable::ZERO` branch, which is cheaper than the production build, so the gate's
   second term is understated. Settled by one sentence in D16 naming the table R21 uses and, if it is the real one, saying
   the row initialises it before the samples.
2. **D7's correction rule on a second machine.** The rule corrects a documented value to the machine's measured one and
   forbids every other way out, but the same test runs in CI on another machine. D6 implies the listed keys are
   layout-independent (it restricts the layout residual to letters). Settled by saying so, and by saying what the
   developer does if the tester's or CI's machine reports a third value.
3. **The K1-I1 bite demonstration.** C4 says the temporary edit is reverted and never committed, but not where the failing
   output is recorded, so the reviewer cannot see that the pin bites. Settled by recording it in `impl.md`, as C6 does for
   a corrected scan code.

CRITIQUE DONE
