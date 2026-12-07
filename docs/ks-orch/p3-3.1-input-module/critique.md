Critical 0 / Important 6 / Minor 12

# Architecture critique: p3-3.1-input-module - roadmap item 3.1 "Single input module", part 1 of 2 (round 1)

Plan: `<orch>/p3-3.1-input-module/cut.md` (751 lines, 9 commits C1-C9, decisions D1-D16, verdict CUT READY)
Code read at: `C:\projects\switch-rs`, `master` = `origin/master` = `fc97949ba1037edf55eb24a41129fa2d460c8156`, working tree clean
Inputs read: `spec.md`, `notes-from-lane-3.md`, `phase-3/scope/3.1-input.md` (acceptance section and the cited anchors),
`phase-3/follow-ups.md`, `phase-3/plan_draft.md:226`
Nothing was compiled, run or benched. No hook, no injection, no registry write, no ignored test. Every statement about
behaviour below is read from the source or from a document.

## Verdict

CHANGES_REQUESTED (Critical 0, Important 6, Minor 12)

No finding blocks the design. The module shape, the one record writer, the sentinel, the two `unsafe` blocks, the
table built on main before the hook, the pure builder, the recorder seam, the early return in `carry_out`, the
`Text` rule and the commit order are all sound and are traced below under "Checked and found sound". The six
Important findings are gaps the developer would have to close by guessing: two of them are on the record the whole
lane exists to produce (the Unicode stroke's record, and the container `send_counted` builds), one is an acceptance
line the cut does not map and its recorder cannot satisfy as written, one is an instruction that cannot be carried
out (R-12), and two are the documentation sweep lane 3 asked for.

## Critical

None. I looked for a stuck key, a hook-thread hang, a suppression-lifetime break, a thread-ownership break and a
sentinel gap, and found none in the plan. The two places where a severe failure could enter are K1-I2 (a heap
allocation on the key path if `send_counted` builds a `Vec`) and K1-M1 (a spin on the hook thread if
`send_counted` does not empty the batch); both are gaps in the text that the cut's own pins would catch, so they
are Important and Minor respectively and not Critical.

## Important

### K1-I1. `input_of`'s Unicode arm is neither stated nor pinned

Where: cut D2 (the `Stroke` sketch), D3 ("the only place in `src` that writes `KEYBDINPUT {`"), D7 ("`input_of`
derives the flag; it never looks a key up in a list"), D3's Pins; `src/data/sequence.rs:167-180` (today's
`unicode_input`), `src/data/sequence.rs:134-165` (`type_text`).

Problem: D7 gives the rule for a virtual-key stroke only (`raw == 0` -> `wScan = 0`; high byte `0xE0` ->
`wScan = raw & 0xFF` plus `KEYEVENTF_EXTENDEDKEY`; any other high byte -> `wScan = raw & 0xFF`, no flag). The cut
never says what `input_of` writes for `Stroke::Unicode { unit, up }`, and no pin covers the Unicode record. D3's
pin list reads `dwExtraInfo` for "the mask key, a key press, a combo, a `Text` batch" and nothing else, and the
acceptance mapping of section 8 covers A2 (a `PressKey` record), A4 (the mask record) and A5 (the strokes of a
`Text`, not its records). Today's writer is explicit about three things the cut must preserve: `wVk: VIRTUAL_KEY(0)`,
`wScan: scan` (the code unit itself, not a scan code) and `dwFlags: KEYEVENTF_UNICODE | extra_flags`
(`src/data/sequence.rs:167-180`).

Consequence: if `input_of` applies D7's high-byte rule to a Unicode stroke, a `Text` that contains a code unit in
`0xE000`-`0xE0FF` (the Private Use Area: icon fonts such as Segoe UI Symbol and Font Awesome ranges, and some
symbol sets) goes out with `wScan = unit & 0xFF` and `KEYEVENTF_EXTENDEDKEY`, so the target receives a different
character plus an extended flag. If it writes a non-zero `wVk`, `KEYEVENTF_UNICODE` is documented to require
`wVk == 0` and the target receives a key press instead of a character. `Text` is the one path where arbitrary user
text reaches a record, and the lane's stated purpose is that one writer owns every record.

Confidence: CONFIRMED (the absence is traced: D2, D3, D7 and section 8 never mention the Unicode record's fields;
`src/data/sequence.rs:167-180` shows what today's writer writes).

Breaks: CLAUDE.md principle 3 (the sentinel on every record is pinned; the rest of the record is not), scope A2/A5
(the acceptance pins strokes, not the Unicode record), D3's claim that one writer makes the property structural.

What is needed: state the Unicode arm of `input_of` explicitly (`wVk` zero, `wScan` the code unit, the flags
exactly `KEYEVENTF_UNICODE` with `KEYEVENTF_KEYUP` on the up stroke, no table lookup and no extended flag, the
sentinel), and pin it with a record test that includes a code unit whose high byte is `0xE0`. The direction is
that the flag derivation of D7 applies to virtual-key strokes only.

### K1-I2. What `send_counted` builds is unstated, and the key-action cost in section 5 omits it

Where: cut D2 ("Cost"), D3 (`send_counted(&mut Batch)` and `send_strokes(&[Stroke])` "build their records with
`input_of` and hand them to the private `fn call_send_input(records: &[INPUT]) -> u32`"), section 5's table ("one
key action ... about 3 ns, same syscall count"), D2's rejected alternative "a batch of `[INPUT; 16]`"; scope A8
(`phase-3/scope/3.1-input.md:488-489`).

Problem: D2 rejects `[INPUT; 16]` as the batch container because it is 640 bytes against 64, and D3 makes
`call_send_input` take `&[INPUT]`. The cut never says what `send_counted` builds to produce that slice for a batch
of `len` strokes. A `Vec<INPUT>` is the obvious way to get a slice of variable length, and it would be a heap
allocation on the hook path at every key action. The alternative, a fixed `[INPUT; BATCH_CAPACITY]` on the stack,
initialises 640 bytes per send where today `press_vk` initialises 80 (`src/core/windows_actions.rs:316-350`) and
`menu_mask_inputs` 80 (`src/hook/keyboard_hook_callback.rs:360-374`). Section 5's table and D2's Cost do not
mention either.

Consequence: two outcomes, both on the owner's key path. If the developer reaches for `Vec<INPUT>`, every
`PressKey`, `Media`, `ToggleCapsLock` and mask decision allocates on the hook thread, which CLAUDE.md principle 1
forbids and which the cut's own D2 rejects for the stroke container. If the developer builds `[INPUT; 16]`, the
per-action cost is a 640-byte initialisation that the cut's latency table does not account for; R22's gate would
absorb it (R21 times the record build), but the cut's own statement of the effect on the key path would be wrong.

Confidence: CONFIRMED (D3 names `call_send_input(records: &[INPUT])`; no decision names the container
`send_counted` fills; section 5 and D2's Cost are silent).

Breaks: CLAUDE.md principle 1 (no new allocation on the hook path), the owner's binding rule that every cut states
its effect on the key-to-action path (per-event work, allocations), scope A8.

What is needed: state that `send_counted` fills a fixed stack array of at most `BATCH_CAPACITY` `INPUT` records and
never a heap container, give its size in the Cost of D2, and put the figure in section 5's row for a key action. The
direction is that the batch of strokes stays the only container the hook path owns and that the records are a
send-time stack array.

### K1-I3. The recorder cannot hold the batch the spec's acceptance line asks it to record, and the cut does not map that line

Where: cut D5 (`Recorded::Batch { strokes: [Stroke; BATCH_CAPACITY], len: usize, truncated: bool, sent: u32 }`),
D8, C7's Pins ("one `Batch` entry for the whole text"), section 8 (the acceptance mapping), `spec.md` acceptance
("a 2,000-character `Text`, through the action's entry and as the step, records one batch of 4,000 records and one
`SendInput` through the recorder"), `src/core/executor/mod.rs:145-165` (`Win32Runner::action`'s `Text` arm).

Problem: the spec has an acceptance line that the cut's section 8 does not map: a 2,000-character `Text` must record
one batch of 4,000 records and one `SendInput`, through the action's entry and as the macro step. D5's ring entry
holds `[Stroke; BATCH_CAPACITY]`, that is 16 strokes. The cut never says what the recorder stores for a slice longer
than 16 strokes: whether `len` carries 4,000 with `truncated: true`, whether `sent` carries the record count, or
whether the entry is dropped. C7's pin "one `Batch` entry for the whole text" is stated for the six-stroke case
only. The action's entry (`Win32Runner::action`, `src/core/executor/mod.rs:154`) is also not named in any pin: C7
pins `type_text`, and `Win32Runner::action` is the daemon's runner, whose `Text` arm calls `sequence::type_text`.

Consequence: the developer has to invent the semantics of `len`, `truncated` and `sent` for an over-long batch, and
the acceptance line as written ("one batch of 4,000 records") cannot be asserted literally against a 16-stroke entry.
If the entry is dropped or its count is not exposed, the one-`SendInput` guarantee for a long `Text` - the property
the paste lane's critique M5 asked for - has no test, and a future change that splits a long text into several calls
would pass the suite.

Confidence: CONFIRMED (`spec.md` acceptance line; D5's sketch; section 8 has no row for it; C7's Pins).

Breaks: `spec.md` item 4's note and its acceptance bullet, scope A5's sibling line, lane 3's lesson 2 (a rule must
stay pinned after a refactor), the "one `SendInput` for the whole text" rule.

What is needed: decide and state what the recorder stores for a batch longer than `BATCH_CAPACITY` (a count and a
truncation flag are enough), map the spec's 2,000-character line in section 8 to a named test, and say how the
action's entry is exercised under `cfg(test)`. The direction is that the count and the number of calls are
asserted even when the strokes do not fit.

### K1-I4. R-12 and D7 give opposite meanings to "pinned as measured", and R-12 leaves C6 with no permitted resolution

Where: cut D7 ("NumLock and the media keys are pinned as measured", "Every one of these values is UNVERIFIED until
the test runs"), D7's Pins, R-12, C6's Red-first and Verification; scope A3
(`phase-3/scope/3.1-input.md:474-479`: "The values for NumLock and the media keys are pinned as measured; they stay
UNVERIFIED until the test runs").

Problem: the scope says the NumLock and media-key values are "pinned as measured". D7 repeats that. R-12 then
redefines the phrase: "'pinned as measured' in D7 means the assertion states the value Microsoft's page gives for
that key, not whatever the machine returns", rejects "an assertion of the machine's own value, which pins nothing",
and ends: "If the first run contradicts a documented value, the developer records the measured value and the
contradiction in `impl.md` as a cut deviation and does not weaken the assertion". Recording the measured value and
keeping the assertion are the same edit; the sentence asks for both. And if the assertion is kept and the machine
disagrees, `cargo test --locked` is red and C6 cannot go green.

Consequence: C6 asserts about forty scan-code values that nobody has measured (D7 says so, and section 0 says no
scan-code value was verified). On the first run, one differing value - NumLock, a media key, Pause, or any key whose
documented code the running layout does not produce - leaves the lane with a red gate and two forbidden fixes
(neither weakening the assertion nor `#[ignore]` is allowed). The developer has no instruction for the one case the
cut itself predicts.

Confidence: CONFIRMED (the two sentences are in the cut; the contradiction is textual).

Breaks: the quality gate (green at every commit except the declared red commit, checklist item 18), scope A3's own
wording, the cut's own "nothing in this cut was executed".

What is needed: one rule for a contradiction, stated once. Either (a) the assertions cover only the keys whose
values are layout- and machine-independent and the rest are recorded as measured evidence in `impl.md` without an
assertion, or (b) an assertion that differs from Microsoft's table is corrected to the measured value and the
correction is recorded as a declared cut deviation. Whichever is chosen, the developer must be able to reach a green
gate. This is a question for the orchestrator if the cut prefers to keep the strict form: the options are (a) and
(b) above.

### K1-I5. The documentation re-pin rule covers four source files; the lane edits nine more that carry moving permalinks, and one sentence it makes false is not in the plan

Where: cut D15 ("The rule", the table's "Permalinks to re-pin" column, "Handed to the Phase 3 book sync", "Swept and
unchanged"), section 6's touch set, Q4; `book/src/architecture.md:30`, `:128`, `:190`, `:195`, `:198`, `:200`,
`:203`, `:224`, `:301`, `:314`, `:332`, `:364`, `:366`, `:370`, `:375`, `:389`, `:457`, `:536`,
`:575`, `:580`; `book/src/glossary.md:135`, `:277`, `:339`, `:365`, `:381`; `book/src/overview.md:26`;
`book/src/roadmap.md:610`, `:1025`, `:1050`; `book/src/build-and-run.md:146`, `:151`, `:152`, `:254`;
`book/src/config/known-issues.md:145`, `:147`, `:154`, `:158`.

Problem: the rule re-pins "every permalink into the four source files the lane edits". Section 6 lists thirteen
source files the lane edits. Four more of them carry `blob/f4c1fb6/...#L..` permalinks with line ranges, and the lane
moves lines in all four:

- `src/hook/main_thread.rs` - C6 inserts `init_scan_table()` into `MainThread::new` (`src/hook/main_thread.rs:703-752`),
  so every range below it shifts. About twenty links in `architecture.md` alone, plus `glossary.md:277`, `:365`,
  `:381`, `overview.md:26`, `roadmap.md:1025`, `:1050`, `build-and-run.md:146`, `:151`, `:152`, `:254` and
  `known-issues.md:145`, `:147`, `:154`, `:158`.
- `src/logging/counters.rs` - D11 rewrites the two doc comments at `src/logging/counters.rs:28-31`; if the new text
  has another line count, `architecture.md:370` (`#L134-L156`) and `glossary.md:135` (`#L1-L70`) shift.
- `src/bench.rs` - C1 and C8 add rows to the row doc at the top of the file, so `glossary.md:339` (`#L1-L30`) and
  `roadmap.md:610` (`#L82-L90`) shift.
- `src/platform/mod.rs` - C3 and C4 add `pub mod input;` and a sentence to the module doc, so
  `architecture.md:30` (`#L1-L15`) changes content.

Separately, `book/src/architecture.md:30` lists the `platform` module's files in prose ("`timers.rs`,
`priority.rs`, `foreground.rs`, `desktop.rs`, `focus.rs`, `clipboard.rs`") and the lane adds `input.rs` to that
module. D15's row for `architecture.md` names `:6`, `:251`, `:499-500`, `:506-507` and `:523`, not `:30`.

Consequence: after the merge, a reader who follows the book's link to `src/hook/main_thread.rs#L777-L861` (the main
loop) or `src/logging/counters.rs#L134-L156` (the counters) lands on shifted lines, and `architecture.md`'s module
table still says `platform` holds six files. That is the failure lane 3 paid a round for: a page the change makes
false that the plan does not list.

Confidence: CONFIRMED (every link above was read on the tree; the four files are in section 6's touch set).

Breaks: lane 3's lesson 4 (`notes-from-lane-3.md`), Q4's own premise, the book's permalink convention (a page's
links point at the commit its facts line names).

What is needed: widen the rule to every source file the lane edits (or to every file whose line numbers move), and
add `book/src/architecture.md:30` to D15's table with the sentence it must gain. The direction is that the docs
commit's checklist is derived from the touch set, not from the four builder files.

### K1-I6. Two sentences the lane makes false or stale are missing from D15's rows

Where: cut D15's rows for `book/src/config/actions.md` (`:3`, `:104`, `:175`, `:358`, `:430-431`, `:439`) and
`book/src/config/keys.md` (`:8`, `:219`, `:226`); `book/src/config/actions.md:441`; `book/src/config/keys.md:222`.

Problem: two items are not in the rows although the lane changes what they say.

- `book/src/config/actions.md:441` reads: "A real line break inside the literal also becomes part of the text. In a
  file with CRLF line endings (the default for editors on Windows) that is `"\r\n"`, that is, two characters." D8
  reasons about exactly this case ("a text taken from such a file would otherwise press Enter twice") and turns it
  into one Enter. The sentence stays literally true about the literal and becomes misleading about the result: a
  reader expects two line breaks. D15's row lists `:430-431` (the batch) and `:439` (the warning) and not `:441`.
- `book/src/config/keys.md:222` cites two ranges that the lane moves: "any of the 11 modifier codes,
  [src/data/sequence.rs:229-244]" (that is `is_modifier`, which D1 moves into the module) and
  "[src/data/sequence.rs:179-212]" (that is `press_combo`, which D14 keeps as a wrapper but whose line range moves).
  D15's row for `keys.md` lists `:8`, `:219` and `:226` and not `:222`. The permalink count for the page (8) does
  include the two links, so the count and the sentence list disagree.

Consequence: `actions.md` tells a user that a CRLF line break in a `Text` literal is two characters, after the lane
made it one Enter; `keys.md` 6.8 points at a function that no longer exists in `src/data/sequence.rs`. Both pages are
edited by the lane, so neither is the book sync's.

Confidence: CONFIRMED (both lines read on the tree; D15's rows read in the cut).

Breaks: lane 3's lesson 4 and lesson 5 (`notes-from-lane-3.md`), the checklist item "every book reference has been
re-located" (item 2 of section 13, ticked).

What is needed: add `actions.md:441` and `keys.md:222` to D15's rows with the sentence each must gain, and make the
"what the lane changes" column and the "permalinks to re-pin" column cover the same lines.

## Minor

### K1-M1. D10 does not say that `send_counted` empties the batch and its two kind flags

Where: cut D2 (`clear(&mut self)`, the `mask` and `keys` flags), D10's table ("if the batch is full, `send_counted`
and `push_press` again"), D11 (the counters bump "at most once per batch"), C5's Pins.

Problem: `send_counted(&mut Batch)` takes the batch by mutable reference, and D2 provides `clear`, but no decision
says that a send empties the batch or resets `mask` and `keys`. The overflow pin of C5 (the press is whole in the
second batch) would catch a missing clear, so the press is safe. The counter attribution is not pinned: a decision
that overflows into a second batch, where the first batch carried the mask and the second does not, would bump
`menu_mask_short` for a batch with no mask key.

Consequence: the owner reads `menu_mask_short=1` in `daemon.log` (manual check M5) for a batch that never carried
the mask key, and the counter's new meaning is wrong in the one case it was redefined for. `Decision.fire` can hold
several actions (`src/engine/mod.rs:1018` extends it), so a multi-action decision is not hypothetical.

Confidence: CONFIRMED (D2 and D10 are silent; the counter test of D11 covers one batch only).

Breaks: D11's definition of `menu_mask_short`, the scope's "per batch kind" allowance
(`phase-3/scope/3.1-input.md:146`).

What is needed: state that a send empties the batch and clears both kind flags, and extend the counter test of C5 to
a decision that produces two batches.

### K1-M2. D16's account of the rows the lane moves is wrong for R12, and it calls R28 evidence

Where: cut D16 ("Which rows the lane touches, and why": "R4 and R12 pay the 64-byte batch init of D2"), D10 (the early
return), section 5's table; `src/bench.rs:28-30` (R4), `:53-54` (R12), `:113-128` (R27, R27l, R28).

Problem: R12 is "the key-down and key-up callbacks of the unbound A: an ordinary key" (`src/bench.rs:53-54`), which is
the path D10's early return exempts from `Batch::new()`. R4 is F13 bound to `DoNothing` plus the unbound A
(`src/bench.rs:28-30`), so its F13 half pays the init and its A half does not. D16 says both pay it. D16 also says
"R27, R27l and R28 are reported as evidence", while the row doc gives R28 a declared bound: "p50 at most R27's p50
plus 1.0 us, and at most 20 us" (`src/bench.rs:126-128`).

Consequence: the tester's gate rationale for R12 is wrong (the row should be unchanged to within noise, not allowed
to grow by a batch init), and R28's declared bound is not applied because the cut called it evidence.

Confidence: CONFIRMED (the row doc and D10 are read on both sides).

Breaks: the bench rules of `CLAUDE.md:94-98`, D10's own early return.

What is needed: correct the R4/R12 sentence to name which half of R4 pays the init and that R12 does not, and list
R28 with its bound.

### K1-M3. The new module is a hook-path module and is not in the gesture path's thread scan

Where: cut D12 (the four scans), section 6's touch set; `src/hook/keyboard_hook_callback.rs`,
`the_gesture_path_starts_no_thread`, the `for file in [...]` list after `assert!(files.len() >= 15` (about `:1690`).

Problem: that scan reads every file under `src/hook` and `src/engine` plus a fixed list of seven files
(`src/core/windows_actions.rs`, `src/system/system_function.rs`, `src/platform/timers.rs`, `foreground.rs`,
`desktop.rs`, `focus.rs`). `src/platform/input.rs` is in none of those sets, although after this lane it runs on the
hook thread for every key action and every mask.

Consequence: a later edit that adds `thread::spawn`, `thread::Builder`, `thread::scope` or `use std::thread` to the
module that builds and sends every key record passes the suite that exists to keep the gesture path thread-free
(KS-33).

Confidence: CONFIRMED (the file list is read on the tree; the module's thread is the hook thread per section 4).

Breaks: KS-33's scan, CLAUDE.md principle 1.

What is needed: add `src/platform/input.rs` to that scan's file list in C4, and say so in D12.

### K1-M4. Scan 1's expected count for `force_real_send` depends on where the `cfg(test)` recorder sits

Where: cut D12 item 1 (the expected table: `force_real_send` -> `src/platform/input.rs` only), D5 (the recorder
sketch, all `#[cfg(test)]`); `src/scan.rs:262` (`production_lines`), `src/scan.rs:270-280` (its test).

Problem: `production_lines` returns the lines before the `#[cfg(test)]` + `mod tests {` pair, and its own doc says
so: "They are what the daemon compiles, the `#[cfg(test)]` items before the module aside". A `#[cfg(test)]` item
placed before the tests module is therefore counted. `force_real_send` is such an item, so the expected count of 1
holds only if the recorder block sits above `mod tests`; if it sits inside the tests module the scan finds 0 and
C4's scan is red for a reason that has nothing to do with the injection site. The same applies to any `SendInput(`
copy the seam needs under `cfg(test)`.

Consequence: a red scan at C4 that the developer can only fix by moving code, with no instruction that says where.

Confidence: CONFIRMED (`src/scan.rs:262-271` read; D5's sketch marks every recorder item `#[cfg(test)]`).

Breaks: C3's predicted red report and C4's "arrives green".

What is needed: state that the `#[cfg(test)]` recorder block sits before `mod tests`, and that the expected table
counts it.

### K1-M5. `send_press` has no caller under `cfg(test)` and needs the house attribute

Where: cut D9 ("`FastAction::run` keeps every arm: its three key arms call the module's `send_press`", "under test
it still only records"); `src/core/windows_actions.rs:201-219` (`run`), `src/core/windows_actions.rs:315`
(`press_vk`'s `#[cfg_attr(test, allow(dead_code))]`).

Problem: `run`'s match is inside `#[cfg(not(test))]`, so under `cfg(test)` the module's `send_press` has no caller:
`carry_out` pushes strokes and never calls `run` for a key action (D5, D10). `cargo clippy --all-targets --locked --
-D warnings` compiles the test target, so `send_press` is dead code there and the gate fails unless it carries
`#[cfg_attr(test, allow(dead_code))]`, the attribute `press_vk` and `release_unreleased` already carry
(`src/data/sequence.rs:275-276`). D9 does not mention it.

Consequence: a clippy failure at C4 that the developer fixes with the house attribute; no behaviour is at risk, but
the plan's "green at every commit" is not achievable as written.

Confidence: CONFIRMED (`run`'s `#[cfg(not(test))]` gate is read on the tree).

Breaks: the quality gate (checklist item 18).

What is needed: name the attribute for `send_press` in D9, or state which test-side caller keeps it alive.

### K1-M6. D1 and D14 disagree about which paste-path lines change

Where: cut D1 ("their callers re-point: `src/data/paste.rs:16`, `src/core/executor/paste.rs:18`, `:86`, `:166`,
`:170`, `:693`, `src/core/executor/testing.rs:24`, `:414`"), D14 ("Keeping the four wrappers keeps every caller as
it is: ... the paste desk (`src/core/executor/paste.rs:165-171`) and the tests"); `src/core/executor/paste.rs:18`,
`:86`, `:165-171`, `:693`, `src/core/executor/testing.rs:24`, `:414`.

Problem: `src/core/executor/paste.rs:166` and `:170` call `sequence::press_combo` and `sequence::release_unreleased`,
which D14 keeps in `src/data/sequence.rs`; they need no re-point. What changes is the `ComboSent` import at `:18` and
`:86` and the `sequence::is_modifier` call at `:693`, plus `src/core/executor/testing.rs:24` and the
`sequence::unreleased_keys` call at `:414`. D1 lists the two calls that do not change; D14 says no caller changes.

Consequence: a reviewer checking the paste path against D1's list expects edits at `:166` and `:170` and finds none;
the diff is larger in the plan than on the tree. No behaviour is at risk.

Confidence: CONFIRMED (both lists and the four lines read).

Breaks: internal consistency of the touch set (section 6).

What is needed: make D1's caller list and D14's "keeps every caller as it is" agree, naming the imports that change
and the calls that do not.

### K1-M7. D15's rule text is broader than its own counts, and one sentence about the pages not edited is garbled

Where: cut D15 ("The rule": "re-pins to the lane's sha every permalink into the four source files the lane edits"),
the table's counts (23, 8, 17, 0, 11, 40, 0, 1), and the sentence "the six pages the lane does not edit and that carry
links into the four files are untouched by this rule (`book/src/overview.md`: 4, `book/src/roadmap.md`: 2,
`book/src/gaps.md`: 1, which is edited)".

Problem: the counts reproduce exactly on one basis and on no other: lines holding a `blob/f4c1fb6/` permalink into
one of the four files. Measured on the tree: `actions.md` 23, `keys.md` 8, `known-issues.md` 17, `glossary.md` 11,
`architecture.md` 40, `gaps.md` 1, `overview.md` 4, `roadmap.md` 2, `errors.md` 0, `build-and-run.md` 0. On the
literal reading of the rule ("every permalink into the four files") the numbers are `gaps.md` 35, `roadmap.md` 27,
`audit.md` 98, `overview.md` 8, `glossary.md` 15, `actions.md` 27, because most of those links point at
`7cb3521`, `20af28d` and `6d67816`. The sentence about "six pages" then lists three, and one of the three
(`gaps.md`) is a page the lane edits.

Consequence: a developer who follows the rule as written would re-pin `audit.md`'s 98 links, which CLAUDE.md forbids
("Update only status lines"), and would leave the f4c1fb6 links the counts were derived from. The counts are right;
the rule that is supposed to produce them is not.

Confidence: CONFIRMED (both bases measured with the same pattern on the tree).

Breaks: CLAUDE.md's audit rule, D15's own table.

What is needed: state the basis of the counts ("the permalinks at the sha the page's facts line names") in the rule,
and rewrite the sentence about the pages the lane does not edit.

### K1-M8. C2 cannot keep both panic messages, and one watchdog assertion must change shape

Where: cut D12 item 3 ("`fn_lines` keeps its panic when the signature is missing"; "every assertion of the three
scans and of the no-`log::` scan stays, with its panic messages"), C2's Pins; `src/logging/mod.rs:298-317`
(`fn_lines`, panic "no complete function `{signature}` before the tests module"), `src/hook/watchdog/mod.rs:2828-2841`
(`fn_lines`, panic "no function `{signature}`"), `src/hook/watchdog/mod.rs` `no_key_data_leaves_the_raw_input_read`
(`allowed.contains(line)`).

Problem: the shared `fn_lines` can carry one panic message, not two. And the watchdog's scan does not use a range:
it builds `allowed` as a vector of lines and tests `!allowed.contains(line)`, and `the_buffered_read_answers_through_the_method_that_clears_its_buffer`
filters `reads.iter()` for `.take(` and `count_raw_keys(`. Both must be rewritten against a range over code lines.
The verdict is preserved - `code_lines` strips comments and string literals, which can only remove matches, and no
assertion in the three scans searches for a string literal (the tokens are `thread::spawn`, `PostMessageW(`,
`SendInput`, `VKey`, `MakeCode`, `.take(`, `count_raw_keys(`, `debug_hold::`, `#[cfg(debug_assertions)]`) - but the
mechanism changes.

Consequence: C2 is slightly larger than the cut describes, and a reviewer checking "the assertions stay" against the
diff sees two rewritten tests. No behaviour is at risk.

Confidence: CONFIRMED (both helpers and both watchdog tests read).

Breaks: C2's Pins as written.

What is needed: say that the watchdog's two scans are rewritten to a range check and that the shared helper's panic
message is the one that survives.

### K1-M9. A Phase-1 follow-up row this lane closes is not in the hand-off list

Where: cut D15 ("Handed to the Phase 3 book sync, with anchors": `book/src/roadmap.md:709-719` and `:1003`), Q7;
`book/src/roadmap.md:1002`.

Problem: `book/src/roadmap.md:1002` reads: "No test pins that the mask is sent before the actions of the same
decision; that needs a test seam for actions | ... | [3.1]". This lane builds exactly that seam (D5) and that test
(the order test of C5, scope A6). The cut names `:1003` (the mask's scan code) and not `:1002`.

Consequence: the book sync, handed only `:1003`, leaves `:1002` open, and the published roadmap lists a follow-up
that the lane closed.

Confidence: CONFIRMED (the row read on the tree; the cut's hand-off list read).

Breaks: lane 3's lesson 4.

What is needed: add `book/src/roadmap.md:1002` to the hand-off anchors, or edit it in C9.

### K1-M10. FU-I3's residual should name the wrong key Pause produces

Where: cut D7 ("The `0xE1` case, declared"), R-5, FU-I3, M7.

Problem: the cut says `PressKey("Pause")` "goes out as the low byte with no flag". The low byte of `0xE11D45` is
`0x45`, which is NumLock's scan code (D7 itself quotes Microsoft's `0x0045` for NumLock). A program that reads scan
codes and sees `wVk = VK_PAUSE` with `wScan = 0x45` and no extended flag can take it for NumLock.

Consequence: M7 asks the owner to "report what it receives" without saying what the wrong answer is, so the residual
cannot be judged from the manual check.

Confidence: PLAUSIBLE (the collision follows from the two documented values; no program was observed).

Breaks: nothing; it sharpens a declared residual.

What is needed: name `0x45` in R-5 and FU-I3, and make M7 compare against it.

### K1-M11. Where `init_scan_table()` sits inside `MainThread::new` is unstated

Where: cut D6 ("`init_scan_table()` is called from `MainThread::new` (`src/hook/main_thread.rs:706-752`)"), C6's
Red-first (the test calls `MainThread::new()`); `src/hook/main_thread.rs:703-752`.

Problem: `MainThread::new` returns `Err` when the calling thread is already a main thread (the `installed` check).
If `init_scan_table()` runs after that check, a `new()` that fails leaves the process table uninitialised; the C6
test itself depends on its own `new()` succeeding. If it runs before, the table is filled even on the error path,
which is harmless (`get_or_init` runs once).

Consequence: a test that calls `MainThread::new()` on a thread that already has a `MAIN` reads `ScanTable::ZERO` and
fails with `wScan is 0, expected 0x4B` for a reason unrelated to the code under test.

Confidence: CONFIRMED (the `installed` check is read at `src/hook/main_thread.rs:722-733`).

Breaks: C6's predicted red.

What is needed: state that the table is initialised before the `installed` check, or that the C6 test asserts on
`from_map_virtual_key()` rather than on the process table.

### K1-M12. `audit.md` and `known-issues.md` disagree between the merge and the book sync

Where: cut D15 ("`book/src/audit.md:680` (KS-36's status line, still true after part 1, so the lane leaves it and the
sync writes it after part 2)"), the known-issue rows (row 38 becomes **Partly fixed** in C9);
`book/src/audit.md:680`.

Problem: C9 turns `known-issues.md` row 38 into "Partly fixed" and links the merge commit, while `audit.md:680`
stays "not independently verified. Open: item 3.1" until the Phase 3 book sync. The cut's reason (the status line is
still true after part 1) holds, but the two pages then say different things about the same finding in the published
book.

Consequence: a reader of the audit sees KS-36 as fully open while the config reference says the builder half is fixed.

Confidence: CONFIRMED (both lines read; the hand-off is in the cut).

Breaks: nothing binding; it is an interim inconsistency the cut creates by deferring.

What is needed: either update `audit.md:680`'s status line in C9 to name part 1 (a status line is what CLAUDE.md
allows), or say in the hand-off that the sync must do it in the same batch as the merge.

## Checked and found sound

Traced in the plan and in the code; no finding.

**The token counts and C3's predicted red.** Outside tests `SendInput(` is on six lines in four files
(`src/core/windows_actions.rs:346`, `src/system/system_function.rs:138`, `src/data/sequence.rs:158`, `:188`,
`:294`, `src/hook/keyboard_hook_callback.rs:385`); `KEYBDINPUT {` on seven lines in four files
(`src/core/windows_actions.rs:321`, `:333`, `src/system/system_function.rs:113`, `:125`,
`src/data/sequence.rs:171`, `:301`, `src/hook/keyboard_hook_callback.rs:364`); `injected_sentinel()` on nine
production lines plus two in `src/core/constants.rs:15` and `:31`. All three match the deleted pin's table
(`src/data/sequence.rs:490-518`) and C3's predicted report, including `sequence.rs`'s three and two.
`MapVirtualKeyW` appears nowhere in `src` today, and `src/bench.rs` is skipped by the scan, so the two empty
predictions hold.

**The scan helpers.** `production_lines` (`src/scan.rs:262`) stops at `#[cfg(test)]` + `mod tests {`; `code_lines`
(`src/scan.rs:118`) is a real lexer with nested block comments, raw literals and lifetimes. The no-`log::` scan
already supports a `None` signature (`src/logging/mod.rs:485`: `None => 1..=tests_start(&lines)`), so
`("src/platform/input.rs", None)` works without a change to the scan. `tests_start` and `fn_lines` are private to
`logging`'s tests module (`src/logging/mod.rs:287`, `:298`), so a new test in `src/scan.rs` cannot see them on the
parent and C2's predicted compile-error red is right.

**The FU-S1 migration is verdict-preserving.** All three scans were read: the callback's `non_test_lines`
(`src/hook/keyboard_hook_callback.rs:1656`, used by `the_gesture_path_starts_no_thread` and
`the_debug_hold_is_compiled_only_into_debug_builds`), `system_function.rs`'s `non_test_lines` and `function_text`
(`:362`, `:377`) and the watchdog's pair (`src/hook/watchdog/mod.rs:2816`, `:2828`). None of them searches for a
string literal, and stripping comments and literals can only remove matches, so reading code instead of lines cannot
flip a verdict on this tree.

**The hot path, for every event class.** `decide_event` returns `Option<Decision>` and `carry_out` runs for every
decided event (`src/hook/keyboard_hook_callback.rs:451-458`); a decision with no mask and an empty `fire` returns
before `Batch::new()`, so an ordinary key builds no batch, allocates nothing, takes no lock and calls no Win32
function. `Batch` is a stack value of 64 bytes of strokes plus two flags; the recorder is `#[cfg(test)]`;
`table()` is a `OnceLock::get`; `input_of` is pure with one bounds-checked index. `Decision.fire` can hold several
actions (`src/engine/mod.rs:1018`), so the capacity rule is not dead design, and 16 strokes hold the mask plus seven
presses with no press split between two calls.

**Thread ownership and start-up order.** `MainThread::new` (`src/core/app.rs:252`) runs before
`hook.install()` (`src/core/app.rs:287`); the executor starts at `:247`, before the table exists, and `table()`'s
fallback to `ScanTable::ZERO` makes that safe. The table is read-only after init, `init_scan_table` is the only
`get_or_init`, and no path reaches `MapVirtualKeyW` from the hook thread. The lane adds no hook, no raw-input
registration and no timer, so `hook::installer` and KS-01 are untouched.

**The mask and the suppression lifetime.** `carry_out` keeps its signature, its destructuring without `..` and
`ran_action` (`src/hook/keyboard_hook_callback.rs:312-334`). The mask stays ahead of every key an action sends, a
non-input action flushes the batch before its `PostMessageW`, and a slow action flushes before `hook.submit`, so
the order Windows sees is unchanged. A press is never split between two calls. The sentinel is on every record
through one writer. `MENU_MASK_VK` stays `0xE8` (`src/core/constants.rs:34-48`) and `is_injected_event` still
short-circuits it.

**The counters.** `SLOTS = 15` (`src/logging/counters.rs:23`), the two variants' doc comments (`:28-31`),
`Counter::ALL` (`:91-107`), `warns` (`:114-132`), the `Display` names (`:138-139`) and the slots (`:202-203`)
are as the cut says; keeping the names keeps `counter_names_are_snake_case` and
`the_summary_names_every_counter_once_one_is_non_zero` green, so no log line changes.

**The deletion risk.** The pin the lane deletes counts three tokens per file and is replaced by a scan that counts
five, with the same skip list (`src/bench.rs`, `src/scan.rs`, `*/testing.rs`) and the same `concat!` trick. The two
sequence tests that move (`is_modifier_classifies_correctly`, `the_key_ups_left_after_a_cut_short_combo`) call
`unreleased_keys`, whose signature does not change. The modifier list is pinned from both sides, and `MODIFIERS` is
`pub(super)` so the engine-side pin can read it. `press_combo`'s empty-keys early return
(`src/data/sequence.rs:209-212`) and `type_text`'s empty-text return (`:146-148`) survive the wrapper shape. The
paste path needs only its `ComboSent` imports re-pointed (`src/core/executor/paste.rs:18`, `:86`,
`src/core/executor/testing.rs:24`) and its `sequence::is_modifier` call (`src/core/executor/paste.rs:693`,
`src/data/paste.rs:16`, `:55`); the `Desk` signatures, the panicking test twin and the fake desk do not change.

**The bench rows.** R21, R21v and R22 are free: the row doc (`src/bench.rs:22-160`) lists R1-R20, R27, R27l, R28
and the R17 family and nothing above R20 except R27/R28. R19 is at `:876` and R20 at `:1979`, so the cut is right
that the scope's names collide. `plan_draft.md:226` allocates R21/R21v/R22 to this lane. `CLAUDE.md:93` (the bench
counted apart) and `CLAUDE.md:99` (a new bound probes with a diagnostic row first) are the lines the cut cites.
`Cargo.toml:47` is `Win32_UI_Input_KeyboardAndMouse`, so no Cargo change is needed.

**The commit map.** C1 and C8 have no red and say so; C2's red is a compile error by construction; C3's red is the
five-line report; C4 to C7 each name a red test with a predicted message that follows from the previous commit's
state (C4 keeps `send_mask` and `send_press` separate, C5 joins them, C6 gives the table a value, C7 changes the
`Text` strokes). Every commit compiles and is green except C3, so the branch is bisectable. No commit mixes an
unrelated item. C4 is large (eleven files) but coherent.

**The anchors.** Spot-checked and correct: `carry_out` `:312`, `dispatch` `:343`, `menu_mask_inputs` `:360`,
`inject_menu_mask` `:379`, `send_menu_mask` `:395` and `:405`, `MASKS_SENT` `:412`, the two mask tests
`:1099` and `:1119`, the three `carry_out` tests `:1145`, `:1182`, `:1210`, the `fast_actions_run`
assertions `:1199-1203` and `:1229-1233`, the manual test `:1775`, `press_vk` `:316` with its callers
`:209` and `:215`, `FastAction::run` `:201`, `execute`'s callers `:206-208`, `toggle_caps_lock`
`:102-104`, `press_key` `:106-142`, `MainThread::new` `:703-752`, the drain's `carry_out` `:846`,
`Win32Runner::action`'s `Text` arm `:154`, `Decision` `src/engine/mod.rs:405`, `MODIFIERS`
`src/engine/modifiers.rs:16-28`, `platform/mod.rs:16-22`, `constants.rs:15` and `:34-48`, and the book anchors
D15 names (`actions.md:104`, `:175`, `:358`, `:429-441`, `keys.md:219`, `:226`, `known-issues.md:6`, `:8`,
`:78`, `:82`, `:171`, `:166`, `errors.md:272`, `:274`, `glossary.md:135`, `:203`, `:305`, `:321`,
`:453`, `architecture.md:251`, `:499-500`, `:506-507`, `:523`, `roadmap.md:709-719`, `:1003`,
`audit.md:680`, `overview.md:6`, `:16`, `:21`, `README.md:87-94`, `:157`, `:379`, `:383`, `:625`,
`:980`, `default_config.ron:109-111`, `:173-174`). The scope's A1-A10 sit at
`phase-3/scope/3.1-input.md:470-501` as cited, and FU-S1, FU-W1 and FU-B1 at `follow-ups.md:9`, `:8` and `:13`.

**The residual declarations.** FU-I2 (a layout switched while the daemon runs leaves the table stale) is a real
residual and correctly out of scope: a letter's scan code would follow the startup layout, which M8 asks the owner to
observe. FU-I3 (Pause) is correctly out of scope. The `0xE1` rule and the NumLock drift are handled as D7 says.

## Position on the seven questions

- **Q1 (one docs commit, C9).** Agree. Every facts line names a sha that exists only at the end of the lane, and a
  page edited in C4 would carry a sha later commits move. The declared deviation from "docs go in the commit that
  changes the meaning" is acceptable because the whole lane lands together; the cost is that C4 to C8 are
  user-visible without their prose until C9.
- **Q2 (the four non-config pages).** Agree with the cut: the lane should edit them. Handing them to the sync would
  leave `architecture.md`, `glossary.md`, `build-and-run.md` and `gaps.md` false at the merge, and the sync is a
  later batch. The doc-writer owns the book, so the orchestrator may prefer the alternative the cut offers (the lane
  writes the replacement sentences in `impl.md`); either way the sentences must land in this lane's merge.
- **Q3 (row names R21, R21v, R22).** Agree. R19 and R20 exist (`src/bench.rs:876`, `:1979`), R21/R21v/R22 are free,
  and `plan_draft.md:226` allocates them here.
- **Q4 (the permalinks re-pinned in C9).** Agree with the intent, with two corrections from K1-I5 and K1-M7: the file
  set must be every file whose lines move, not the four builder files, and the rule must state that the counts are
  the links at the sha the page's facts line names.
- **Q5 (FU-S1 as C2, before C3).** Agree. It keeps C3's red a report instead of a compile error, and C2's own red is
  a compile error because `tests_start` and `fn_lines` are private to `logging`'s tests module.
- **Q6 (the short batch declared as FU-I1).** Agree. Scope A7 asks this lane to count, and a repair would put a
  second syscall on the hook path in the case where the first already failed. The exposure is not new: today's
  two-record press already leaves a key down on a short count. One clarification for FU-I1's text: batching couples
  the mask and the key into one call, so one failure can now affect both, but the set of keys that can stay down is
  the same as today's.
- **Q7 (the `(Left, [LAlt])` half belongs to lane B).** Agree. This lane delivers `[E8 down, E8 up, Left down, Left
  up]` in one batch, which is the mask-and-payload half; the held set, the release and the restore are lane B's. An
  ACCEPT of this lane must be recorded as "part 1 done, part 2 open", and the roadmap item must not be closed.

## Position on the four follow-ups

- **FU-I1 (repair a short hook-thread batch).** Correctly out of scope, and it hides no defect of this lane: the
  exposure exists today and the scope asks to count. The owner it names (the next lane that touches the hook path's
  input) is right.
- **FU-I2 (a per-layout table through `MapVirtualKeyEx`).** Correctly out of scope. It is a real residual, not a
  cosmetic one: with both `wVk` and `wScan` set, a program that reads scan codes can take a letter for the startup
  layout's key after a layout switch. M8 is the right check. The cut's note that the signal must be noted by a window
  procedure and handled in the drain, with no registration bypassing `hook::installer`, is the right constraint.
- **FU-I3 (`PressKey("Pause")`).** Correctly out of scope; one `KEYBDINPUT` cannot carry `0xE11D45 0xE046 0x0045`.
  K1-M10 asks only that the residual name the wrong key it produces.
- **FU-I4 (the raw stroke for feature 5).** Correctly out of scope as a defect, but note that it is a declared
  deviation from `spec.md` item 1, which asks this lane's module to hold "a raw stroke with a given scan code and
  extended flag". The cut's reason is sound (a variant no production code constructs fails `-D warnings` without an
  `#[allow]`, and the house rules forbid one), and the acceptance list A1-A10 does not require it. The orchestrator
  should confirm the deviation rather than discover it at the merge; feature 6 needs no new variant, as D2 says.

## What I did not examine, and why

- The full 663 lines of `phase-3/scope/3.1-input.md`. I read the acceptance section (A1-A10) and every line the cut
  cites; I did not re-derive the scope's own evidence.
- `phase-3/uiaccess/plan_revision.md` (the cut cites `:37`, `:157`, `:185`). It concerns the deployment decision,
  which this lane does not touch; I checked only that the cut does not claim a change there.
- `p3-3.2-seq-chord-matching/cut.md`, `p3-3.4-groundwork/cut.md` and `p3-3.5-budget-bench/cut.md` beyond the row
  allocation and the R19 rules the cut cites.
- The R1-R18 comparison rules in `docs/ks-orch/p2-2.2-timers/cut.md`, `p2-2.3-control-window/cut.md`,
  `p2-2.4-watchdog/cut.md` and `p2-2.5-latency-trim/cut.md`. I checked that the rows exist and that the cut's
  citations point at real sections, not the arithmetic of each bound.
- The `windows` 0.62 item kinds of `KEYEVENTF_EXTENDEDKEY` and `MAPVK_VK_TO_VSC_EX`, and the `MAP_VIRTUAL_KEY_TYPE`
  fallback. The cut marks them unverified; I did not resolve them, so the cut's "the first compile is the proof"
  stands as written.
- No cargo command was run (`cargo check`, `cargo fmt --check`, `cargo clippy` included). Nothing was compiled,
  tested or benched, so no claim here rests on a measurement; the scan-code values remain unverified, as the cut says.
- `src/logging/writer.rs`, `src/hook/installer.rs`, `src/core/executor/runs.rs` and `src/data/paste.rs` beyond the
  lines the cut cites, and the bench's row bodies beyond the row doc and the registry.

CRITIQUE DONE
