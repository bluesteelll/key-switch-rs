# Cut: p3-3.1-input-module - roadmap item 3.1 "Single input module", part 1 of 2 (KS-36, KS-12 batching, known issue 34, FU-S1)

## Verdict

CUT READY

## Revision 1

Round 2. `critique.md` (Critical 0 / Important 6 / Minor 12) and `rulings.md` were read in full, and every finding is applied below. The critic agrees with the seven questions of section 12, so their recommendations stand, with Q4 amended by K1-I5 and K1-M7. The orchestrator confirms FU-I4 as a declared deviation from `spec.md:11-12` (section 11).

| Finding | What changed | Where |
|---|---|---|
| K1-I1 | The Unicode arm of `input_of` is spelled out in full: `wVk` 0, `wScan` the UTF-16 unit, `KEYEVENTF_UNICODE` plus `KEYEVENTF_KEYUP` on the up stroke, `time` 0, the sentinel, no table lookup and no extended flag. D7's high-byte rule now applies to a virtual-key stroke only. A pin covers a unit in `0xE000`-`0xE0FF` and is shown to bite under a temporary edit that derives the flag from the high byte, which is never committed. | D3, D7, C4, C7, section 8 |
| K1-I2 | `send_counted` fills a fixed 16-slot `[MaybeUninit<INPUT>; BATCH_CAPACITY]` on its own frame and never a heap container; the executor's `send_strokes` may use a `Vec<INPUT>` (`spec.md:44-46`). The buffer's size is pinned, the module's `unsafe` count becomes three, and every event class that sends states its build instead of a nanosecond guess. | D3, D4, section 5, C4, C8 |
| K1-I3 | The recorder's `len`, `truncated` and `sent` are defined for a batch longer than one ring entry, and the spec's 2,000-character acceptance is mapped and pinned on both paths: the macro step and the action's entry `Win32Runner::action`. | D5, D8, C7, section 8 |
| K1-I4 | One rule for a contradiction, stated once: the rule under test is the flag derived from the high byte of whatever the table returns, the documented scan codes are the expected values, and a differing value is corrected in the test before C6 is committed, recorded in `impl.md` with the layout named, and opened as FU-I5 when it changes what the lane sends. No test is left red at the end of C6. | D6, D7, R-12, C6, section 11 |
| K1-I5 | The re-pin rule covers every source file the lane edits, with measured counts per file, and `book/src/architecture.md:30` gains `input.rs` in its prose list. `src/config/default_config.ron` keeps its line numbers, so its links on pages the lane does not edit stay correct. | D15, section 6, C9, Q4 |
| K1-I6 | `book/src/config/actions.md:441` and `book/src/config/keys.md:223` join D15's rows, the second re-pointed to where `is_modifier` and `press_combo` are after the move. | D15, C9 |
| K1-M1 | A send empties the batch and clears both kind flags, and the counter test covers a decision that makes two batches. | D10, D11, C5 |
| K1-M2 | R12 does not pay the batch initialisation, R4's F13 half does, and R28 is gated by its own bound at `src/bench.rs:126-128` instead of being called evidence. | D16, section 5 |
| K1-M3 | `src/platform/input.rs` joins the fixed file list of `the_gesture_path_starts_no_thread`. | D12, C4 |
| K1-M4 | The `#[cfg(test)]` recorder sits before `mod tests`, the seam calls `call_send_input` instead of a second `SendInput(`, and the flag is read through a second accessor so that `force_real_send` occurs once in production lines. | D5, D12, C4 |
| K1-M5 | `send_press` has a test caller, so it needs no `#[cfg_attr(test, allow(dead_code))]`. | D9, C4 |
| K1-M6 | D1's caller list names the imports that change and says that `src/core/executor/paste.rs:166` and `:170` do not. | D1, section 6 |
| K1-M7 | The rule states its basis - the permalinks at the sha the page's facts line names - and the per-page column is replaced by per-file counts measured on that basis. | D15, C9, Q4 |
| K1-M8 | The shared `fn_lines` keeps `logging`'s single panic message, and the watchdog's two scans become range checks over code lines. | D12, C2 |
| K1-M9 | `book/src/roadmap.md:1002` joins the closure list. | D15 |
| K1-M10 | FU-I3, R-5 and M7 name `0x45`, which is NumLock's scan code. | D7, R-5, section 9, section 11 |
| K1-M11 | `init_scan_table()` runs before `MainThread::new`'s `installed` check, so C6's red is an assertion and not a missing table. | D6, C6 |
| K1-M12 | `book/src/audit.md:680` and known-issues row 38 carry the same status wording; only the status line of the audit entry changes. | D15, section 6, C9 |

**One more fix, found while checking this table against the file (not a critic finding).** D16 and C4 cited D3 for the bench's `#[cfg(test)]` `build_records` wrapper, but D3 did not name it, and the private function the wrapper shares with `send_counted` had no name. D3 now defines `fill_records`, `records_prefix` and `build_records`, D4's third `unsafe` block names `records_prefix`, section 6's module row lists the three, and C8 says R21 goes through `build_records`. Nothing else changed.

## Revision 2

Round 3. `critique_r2.md` (Critical 0 / Important 2 / Minor 4) and the second half of `rulings.md` were read in full; every anchor they name was re-read on `fc97949`, and the permalink counts were measured again, as occurrences. Every finding is applied below.

| Finding | What changed | Where |
|---|---|---|
| K1-I5 (still open) | D15's per-file table counts permalinks, not lines: occurrences of the literal `blob/f4c1fb6/<file>` in every Markdown file, which is what `rg --count-matches -F` returns. It gives both numbers - 184 links on 164 lines, 165 on pages the lane edits and 19 on pages it does not - deletes the sentence that the two counts coincide, names the 12 moving links of the hand-off with their lines, and C9's record is reconciled against the occurrence column. | D15, C9, Q4, R-16 |
| K2-I1 | C1 widens `carry_out` from `pub(super)` to `pub(crate)` - one word on one line - so that `crate::bench` can time it; C1's invariant says that this visibility is the only product change, P exists and R22's P is measured on it. | D16, C1, section 6 |
| K2-M1 | Section 4 counts three `unsafe` blocks and points at D4. | section 4 |
| K2-M2 | D9 defines `send_mask` - signature, what it records, which counter it bumps, why it lives one commit; section 6's inventory lists it and its `CHANGELOG.md` row names C8. | D9, section 6, C4, C5 |
| K2-M3 | D12 item 3 and C2 name all three watchdog scans; the third, `the_watchdog_injects_no_input`, is migrated with its five tokens, its four whole files and its four signatures. | D12, C2, section 1.5 |
| K2-M4 | One representation for the scan table: `[u32; 256]`, `lookup -> u32`, the raw value stored untruncated, the derivation stated once in `input_of`. R-7 names the type D6 defines, a `u16` table is a rejected alternative, and Pause's documented `0xE11D45` is assertable. | D6, D7, R-7, section 3.1 |
| K2-M5 | `book/src/architecture.md:30`'s permalink becomes the range that covers the declarations after the lane, derived in D15, and its prose list gains `message_loop.rs`. | D15, section 6 |
| the `:222` slip | Every place that named `book/src/config/keys.md:222` now names `:223`. | section 1.5 |
| critic's question 1 | D16 and C8 state which table R21 reads and that its setup initialises it before the samples. | D16, C8 |
| critic's question 2 | D7 says what happens when a second machine, CI included, reports a third value. | D7 |
| critic's question 3 | C4 records the failing output of the K1-I1 bite demonstration in `impl.md`. | C4 |
| critic's section 3, item 4 | D16 no longer says that R19 does not reach `carry_out`. | D16 |
| critic's section 3, item 8 | D15's `keys.md` row names `:228-229`, whose `press_vk` citations become the plain path. | D15 |
## Revision 3

Round 4. `critique_r3.md` (185 lines, `Critical 0 / Important 1 / Minor 2`) and the round-3 rulings at the end of `rulings.md` were read in full. Six of the seven round-2 items are closed, the critic confirms `#L17-L24`, and three sentences changed.

| Finding | What changed | Where |
|---|---|---|
| K2-I1 (still open) | C1's Files, What, Invariant and Verification name the one-word widening of `carry_out` to `pub(crate)`, so C1 as written compiles for R22 and its own check passes. | C1 |
| K3-M1 | D15's hand-off summary says 12 permalinks, as the enumeration above it, R-16 and Q4 do. | D15 |
| K3-M2 | D7's second-machine paragraph states the path for a CI-only disagreement: the asserted values are the standard scan codes by documentation, one set of expected values for every machine, and a CI-only difference is recorded, reported and decided by the orchestrator instead of being corrected inside the lane. | D7 |
## 0. Base, inputs, and what was run

- Tree: `<repo>` = `C:\projects\switch-rs`, branch `master`, HEAD `fc97949ba1037edf55eb24a41129fa2d460c8156` = `origin/master`; `git status --short` is empty. The lane branch is `fix/input-module`, cut from `master` by the developer.
- Read: the role contract; `<orch>/p3-3.1-input-module/spec.md`; `<orch>/p3-3.1-input-module/notes-from-lane-3.md`; `<orch>/phase-3/scope/3.1-input.md` (all 663 lines); `<orch>/phase-3/uiaccess/plan_revision.md` (the lane's rows at `:37`, `:157`, `:185`); `<orch>/phase-3/follow-ups.md`; `<orch>/p3-3.2-seq-chord-matching/cut.md`; `<orch>/p3-3.4-groundwork/cut.md` (headings, the lexical helper, the D10 bench rules); `<orch>/p3-3.5-budget-bench/cut.md` (the row allocation and the R19 family rules).
- Ran: `git rev-parse`, `git status --short`, `git log --oneline -8`. No cargo command, no test, no build, no hook, no injection, no registry write, no push.
- Round 2: read `critique.md` (649 lines) and `rulings.md` in full, re-read on the tree every anchor the findings name (the builder regions, `MainThread::new`, the two watchdog scans, the bench row doc, the runner, the paste path, the scan helpers, the book rows), and measured the permalink counts of D15 with content searches over the repository's Markdown. Still no cargo command, no test, no build, no hook, no injection, no registry write, no push.
- Round 3: read `critique_r2.md` (292 lines) and the second half of `rulings.md` in full, re-read on the tree `carry_out`'s visibility and its callers (`src/hook/keyboard_hook_callback.rs:312`, `src/hook/mod.rs:9`, `src/bench.rs:210`, `src/lib.rs:16-17`), the three watchdog scans (`src/hook/watchdog/mod.rs:2849-2959`), `src/platform/mod.rs` and `book/src/architecture.md:30`, `book/src/config/keys.md:215-229` and `book/src/overview.md:14-27`, and measured the permalink counts again, as occurrences per file and per page. Still no cargo command, no test, no build, no hook, no injection, no registry write, no push.
- Round 4: read `critique_r3.md` (185 lines) and the round-3 rulings at the end of `rulings.md` in full, and re-read C1, D15's hand-off summary and D7's second-machine paragraph. No repository file was opened this round, and nothing was run: no cargo command, no test, no build, no hook, no injection, no registry write, no push.
- Read on the tree (every claim below carries its `path:line`): the four builder regions, `carry_out` and `dispatch`, the three FU-S1 scans, `src/scan.rs`, `src/logging/{mod,counters,writer}.rs`, the bench row registry, `src/core/executor/{mod,paste,testing}.rs`, `src/data/paste.rs`, `src/engine/{mod,modifiers}.rs`, and every book page and README row named in D15.
- Not verified, and marked where used: the `windows` 0.62 item kind of `KEYEVENTF_EXTENDEDKEY` and of `MAPVK_VK_TO_VSC_EX` (the function, its module and its signature are verified, section 4); the size of `INPUT` on x64, 40 bytes, the figure D3's arithmetic uses (pinned by a `size_of` test); every scan-code value (nothing was run, and no injection is allowed); the OS cost of an injected event (unmeasurable without injection). `KEYEVENTF_UNICODE` and `KEYEVENTF_KEYUP` need no verification: the tree already names them at `src/data/sequence.rs:174` and `:153`.

## 1. Spec re-located on `fc97949`

The spec and the scope report were read on `252daef`; three lanes have landed since (`p3-3.5-budget-bench`, `p3-3.4-groundwork`, `p3-3.2-seq-chord-matching`). Every anchor below was re-read at `fc97949`. The builder regions themselves were not touched by lanes 1-3, but every line number moved.

### 1.1 Code

| Spec reference (`252daef`) | Current `path:line` at `fc97949` | Status | Note |
|---|---|---|---|
| `press_vk`, `src/core/windows_actions.rs:252-291` (`SendInput` `:287`) | `src/core/windows_actions.rs:311-350`; `SendInput` `:346`; `wScan: 0` `:323`, `:335`; sentinel `:326`, `:338` | moved | callers: `FastAction::run` `:209`, `:215` only; named by the no-`log::` scan `src/logging/mod.rs:415` |
| `SystemFunction::toggle_caps_lock` `:119-121`, `press_key` `:123-159` (`SendInput` `:155`) | `src/system/system_function.rs:102-104`, `:106-142`; `SendInput` `:138`; `wScan: 0` `:115`, `:127`; sentinel `:118`, `:130` | moved | `SystemFunction::execute` (`:29-38`) is called only from `FastAction::run` `windows_actions.rs:206-208` |
| `sequence::type_text` `:119-146`, `unicode_input` `:148-161`, `press_key` `:163-174`, `press_combo` `:176-212`, `vk_input` `:214-227`, `is_modifier` `:229-244` | `src/data/sequence.rs:134-165` (`type_text`, `SendInput` `:158`), `:167-180` (`unicode_input`), `:182-193` (`press_key`, `SendInput` `:188`), `:195-230` (`ComboSent` `:197-201`, `press_combo` `:203-230`), `:232-251` (`combo_events`), `:253-270` (`unreleased_keys`), `:272-286` (`release_unreleased`), `:288-295` (private `send`, `SendInput` `:294`), `:297-310` (`vk_input`), `:312-329` (`is_modifier`) | moved | the paste lane added a third `SendInput(` in this file (`:294`); `is_modifier` has callers outside it: `src/data/paste.rs:16,55`, `src/core/executor/paste.rs:693` |
| `menu_mask_inputs` `:336-353`, `inject_menu_mask` `:355-365`, `send_menu_mask` `:367-392` | `src/hook/keyboard_hook_callback.rs:357-374`, `:376-386` (`SendInput` `:385`), `:388-399` (non-test), `:401-407` (test twin), `:409-413` (`MASKS_SENT`) | moved | the test twin only counts (`MASKS_SENT`), the raw `inject_menu_mask` is not gated, which is why the manual test can inject today |
| `carry_out` `:298-320`, `dispatch` `:322-334` | `src/hook/keyboard_hook_callback.rs:303-334`, `:336-355` | moved | callers: the callback `:454`, the drain `src/hook/main_thread.rs:846` |
| the pin `data::sequence::tests::the_paste_adds_no_injection_site` | `src/data/sequence.rs:479-561` | present | counts `SendInput(`, `KEYBDINPUT {`, `injected_sentinel()` per file with `scan::code_lines`; the spec deletes it with the move |
| the manual test `the_menu_mask_key_is_inserted_into_the_input_stream` `:1683-1687` | `src/hook/keyboard_hook_callback.rs:1773-1777` | moved | `#[ignore = "manual: ..."]`, asserts `inject_menu_mask() == 2` |
| the mask tests `:1068-1104` | `src/hook/keyboard_hook_callback.rs:1098-1116`, `:1118-1133` | moved | both read the callback's own record; both move into the module |
| the fast-action record | `src/core/windows_actions.rs:221-233` (`FAST_ACTIONS_RUN`, `fast_actions_run`); users `windows_actions.rs:467-482`, `keyboard_hook_callback.rs:1185,1200,1213,1230`, `src/bench.rs:198,896` | unchanged | it is the second record of the seam (D5) |
| the hook-path no-`log::` scan `src/logging/mod.rs:397-470` | `src/logging/mod.rs:407-...`; the function list `:409-476`; `press_vk` `:415`; `toggle_caps_lock` `:437`; `press_key` `:439`; helpers `tests_start` `:287-292`, `fn_lines` `:298-316`, `names_the_log_crate` `:320-328` | moved | `fn_lines` panics when a signature is gone, so a deleted function fails loudly |
| `menu_mask_short`, `key_press_short` `src/logging/counters.rs:24-28` | `src/logging/counters.rs:28-32` (variants), `:138-139` (`Display`), `:202-203` (slots), `SLOTS` `:23` | moved | 15 counters; `Counter::warns` `:114-132` |
| the lexical scan helper | `src/scan.rs:1-268`: `rust_files` `:16`, `scanned_sources` `:30`, `integration_sources` `:41`, `code_lines` `:118`, `cfg_not_test_block` `:218`, `doc_code_lines` `:238`, `production_lines` `:262` | new since the scope report | lane 2's leaf; `pub(crate) mod scan` at `src/lib.rs:22` |
| FU-S1's three scans | `src/hook/keyboard_hook_callback.rs:1656` (`non_test_lines`, used `:1716`, `:1755`), `src/system/system_function.rs:362` (used `:378`, `:436`), `src/hook/watchdog/mod.rs:2816` (used `:2869`, `:2886`, `:2914`, `:2944`) | unchanged | still line-based |
| `injected_sentinel` `src/core/constants.rs:15-32`, `MENU_MASK_VK` `:34-48` | `src/core/constants.rs:15-32`, `:34-48` | unchanged | `is_injected_event` `:30-32` |
| `ModifierSet::ALL` `src/engine/modifiers.rs:15-60` | `src/engine/modifiers.rs:16-28` (`MODIFIERS`, eleven codes), `:39` (`ALL`), `:108` (`contains`) | moved | `pub use modifiers::ModifierSet` at `src/engine/mod.rs:279`; the engine imports `core::windows_actions` (`src/engine/mod.rs:274`) and `data::*` (`:275-276`) |
| `src/platform/mod.rs:1-15` | `src/platform/mod.rs:1-23` | moved | seven modules declared `:16-22` |
| `Win32Runner::action` `src/core/executor/mod.rs:120-153` | `src/core/executor/mod.rs:146-173`; `Text` at `:154`; `step` `:175-177` | moved | the `Text` action and the `Text` step share `sequence::type_text` |
| the paste `Desk` | `src/core/executor/paste.rs:25-39` (trait), `:111-172` (the Win32 impl: `press` `:165-167`, `release_after` `:169-171`), `:184-204` (the test twin that panics) | new since the scope report | `src/core/executor/testing.rs:24` and `:414` use `sequence::{ComboSent, unreleased_keys}` |
| `MainThread::new` `src/hook/main_thread.rs:716` | `src/hook/main_thread.rs:702-752` | moved | the scan table is built here (D6) |
| `App::run` start order | `src/core/app.rs:247` (`Executor::start`), `:252` (`MainThread::new`), `:262` (watchdog), `:277` (control window), `:287` (`hook.install()`) | moved | the table must exist before the first injection (D6) |
| bench rows | `src/bench.rs`: `Row` `:216-224`; `latency_bench` `:1802-...`; R19 family `:1958-1977`; R20 `:1978-1983`; R17c/g/f/p `:1993-...`; R27/R27l/R28 `:2031-2055`; `r17a_async_key_state` `:796-799`; the row doc `:1-160` | new rows since the scope report | R21, R21v and R22 are free: the phase plan allocates them to this lane (`<orch>/phase-3/plan_draft.md:226`), R22m/R23 to `held-modifiers`, R24/R25 to the launch lane, R26 to `zero-alloc` (`<orch>/p3-3.5-budget-bench/cut.md:100`) |

### 1.2 Documentation

| Spec reference (`252daef`) | Current `path:line` at `fc97949` | Status |
|---|---|---|---|
| README module tree `:85-89` | `README.md:87-94` (`platform/` at `:87`) | moved |
| README `PressKey` row `:367`, `Text` row `:610` | `README.md:379` (`PressKey`), `:383` (`Text` action), `:625` (the `Text` macro step) | moved |
| `src/config/default_config.ron:158-161` | `src/config/default_config.ron:109-111` (the `Text` action), `:173-177` (the `Text`, `Key`, `Combo` steps), `:94` (`PressKey`) | moved |
| `book/src/config/actions.md` 13.3 `:97`, 13.5 `:168`, 14 `:342-344` | `book/src/config/actions.md:104` (13.3 `ToggleCapsLock`, `wScan = 0`), `:175` (13.5 `PressKey`, `wScan = 0`), `:426-441` (14.4 `Text`, the known-issue warning at `:439`), `:358` (13.11, the scan code of the paste keystroke) | moved |
| `book/src/config/keys.md` 6.8 `:219-226` | `book/src/config/keys.md:219` (`wScan = 0`, no extended flag), `:226` (the KS-36 warning), `:178` (what the adapter reads) | moved |
| `book/src/config/known-issues.md` rows 34 and 38 | `book/src/config/known-issues.md:78` (row 34), `:82` (row 38), `:171` (row 103, the paste keystroke) | moved | row 103 is not in the spec's list and states what this lane changes (D15) |
| `book/src/config/errors.md:231,233` | `book/src/config/errors.md:272` (the counters row) | moved |
| architecture "Input synthesis" `:467-469` | `book/src/architecture.md:523` (the four builders), `:251` (carry-out), `:500` (the `PressKey` row) | moved | book sync |
| audit KS-36 status | `book/src/audit.md:678-683` (status line `:680`) | moved | book sync |
| gaps "What no test exercises" item 4 `:285` | `book/src/gaps.md:285` | unchanged | book sync |
| roadmap 3.1 | `book/src/roadmap.md:709-719` (What `:711`, Why `:713`, Acceptance `:717`, Status `:719`), `:1003` (the mask row) | unchanged | book sync |
| pages the spec does not list that state the old behaviour | `book/src/glossary.md:135` (the counters), `:203` (extended key: "never sets the second"), `:305` (`KBDLLHOOKSTRUCT`), `:321` (`KEYEVENTF_UNICODE`), `:453` (scan code: "sends `wScan: 0`"); `book/src/build-and-run.md:147` (the counters line); `book/src/overview.md:16` (the mask) | new | lane 3's sweep rule (D15) |

### 1.3 Gone or moot

- The roadmap's "three copies ... five `SendInput` calls in three files" (`book/src/roadmap.md:713`) was already stale at `252daef`; at `fc97949` there are six `SendInput(` lines in four files (`windows_actions.rs:346`, `system_function.rs:138`, `sequence.rs:158`, `:188`, `:294`, `keyboard_hook_callback.rs:385`). Drift, not moot.
- The roadmap's acceptance line `(Left, [LAlt]) builds LAlt up, Left down (extended), ...` belongs to `p3-3.1-held-modifiers`; this lane builds no release or restore (section 2).
- `MapVirtualKeyW` is used nowhere in `src` today (`git grep` over `src`: no match); the whole table is new.

### 1.4 Anchors this cut adds to the spec's list

The spec's own anchor list does not name the lines below. The cut needs them, and every one was read on `fc97949`.

| Anchor | Why the cut needs it |
|---|---|
| `book/src/architecture.md:499`, `:506`, `:507` | the data-flow rows for `ToggleCapsLock`, `PressKey`/`Media`, `Text` and `Paste`, which D15 rewrites |
| `book/src/config/errors.md:274` | the exact text `SendInput sent {sent} of {of} inputs`, which D14 keeps byte for byte so that this line needs no edit |
| `book/src/config/actions.md:3`, `book/src/config/keys.md:8`, `book/src/config/known-issues.md:6`, `:8`, `book/src/config/errors.md:3`, `book/src/glossary.md:6`, `book/src/architecture.md:6`, `book/src/build-and-run.md:6`, `book/src/gaps.md:6`, `book/src/overview.md:6` | the facts lines the docs commit rewrites to the lane's sha (D15) |
| `book/src/gaps.md:9` | the page's own convention - the findings stay as the audit wrote them and a **Status** column or line says what changed - which D15 follows at `:285` |
| `book/src/overview.md:14-16`, `:21` | the Features rows and the "Implemented at" pin handed to the Phase 3 book sync (D15) |
| `book/src/glossary.md:209`, `:305` | the entries next to the ones D15 edits, swept so that the edit disturbs no neighbouring sentence |

### 1.5 Anchors added in revision 1

Every line below was read on `fc97949` for a finding of `critique.md`.

| Anchor | Why the cut needs it |
|---|---|
| `src/data/sequence.rs:167-180` | `unicode_input`, today's Unicode record: `wVk: VIRTUAL_KEY(0)`, `wScan: scan`, `dwFlags: KEYEVENTF_UNICODE | extra_flags`, `time: 0`, the sentinel (K1-I1) |
| `src/data/sequence.rs:145` | `type_text`'s capacity bound, two records per UTF-16 unit (K1-I3) |
| `src/core/windows_actions.rs:201-219`, `:315` | `FastAction::run`'s `#[cfg(not(test))]` match, and the house attribute `press_vk` carries (K1-M5) |
| `src/hook/main_thread.rs:706-752`, `:718-730` | `MainThread::new` and its `installed` check (K1-M11) |
| `src/hook/keyboard_hook_callback.rs:1675-1722`, `:1695-1704`, `:1706`, `:1716` | `the_gesture_path_starts_no_thread`, its fixed file list, its `>= 15` assertion and its `non_test_lines` (K1-M3) |
| `src/hook/watchdog/mod.rs:2816-2823`, `:2828-2841`, `:2849-2904`, `:2907-2935`, `:2938-2959` | the watchdog's `non_test_lines` and `fn_lines`, and the three scans that use them (K1-M8, K2-M3) |
| `src/logging/mod.rs:287-292`, `:298-316`, `:315`, `:481-486` | `tests_start`, `fn_lines`, its panic message, and how the no-`log::` scan turns a signature into a range (K1-M8) |
| `src/scan.rs:118`, `:262-268`, `:270-272` | `code_lines`, `production_lines` and the tests module that has `use super::*;` (K1-M4, C2) |
| `src/bench.rs:28-30`, `:51-54`, `:113-128` | the row doc of R4, R11, R12, R27, R27l and R28, with R28's bound (K1-M2) |
| `src/core/executor/mod.rs:144-173`, `:154` | `Win32Runner` and its `Text` arm, the action's entry (K1-I3) |
| `src/core/executor/paste.rs:18`, `:86`, `:166`, `:170`, `:693`; `src/core/executor/testing.rs:24`, `:414`; `src/data/paste.rs:16`, `:55` | which paste-path lines change and which do not (K1-M6) |
| `book/src/architecture.md:30` | the `platform` row's prose list of files and its `src/platform/mod.rs:1-15` permalink (K1-I5) |
| `book/src/config/actions.md:441` | the CRLF sentence, now one Enter (K1-I6) |
| `book/src/config/keys.md:223` | the `Combo` bullet's two citations, `is_modifier` and `press_combo`; the round-1 finding and its ruling cited `:222`, which is the `PressKey`/`Key` bullet - the true line is 223 (K1-I6) |
| `book/src/roadmap.md:1002` | the Phase 1 follow-up this lane closes (K1-M9) |
| `book/src/audit.md:680` | KS-36's status line, the only line of the audit the lane edits (K1-M12) |
| `book/src/config/known-issues.md:82` | row 38, whose status wording must match `audit.md:680` (K1-M12) |

## 2. Goal, non-goals, and what depends on this lane

**Goal.** After this lane `src/platform/input.rs` is the only place in `src` that builds a key record or calls `SendInput`. Every virtual-key stroke carries the scan code `MapVirtualKeyW(MAPVK_VK_TO_VSC_EX)` gives and `KEYEVENTF_EXTENDEDKEY` when that code's high byte is `0xE0`. `Text` presses Enter for `\n`, `\r` and `\r\n` and Tab for `\t`, in one `SendInput` for the whole text. `carry_out` sends the decision's menu mask key in the same `SendInput` as its first key-injecting action. The four builders are gone, one ordered test record pins the order of batches and non-input actions, and the counters count a short batch per batch kind. No engine rule changes.

**Revision 4 (review round 1 of the implementation).** The flag sentence of this goal is superseded by D17, in the Revision 4 section at the end of this file: the flag is set for the keys of Microsoft's documented extended-key list whether or not the OS gives the key's code the `0xE0` prefix.

**Non-goals.** Which modifiers an output is sent with (`p3-3.1-held-modifiers`: the held set, release and restore, the restore guard, `PressKey("Ctrl+S")`, known issues 30/35/66/68/75, the per-press mask). The replay buffer's raw stroke (new feature 5) and `HoldModifier`'s down-only and up-only strokes (new feature 6): `Stroke::Key` already carries one direction per stroke, so feature 6 needs no new variant, and a raw variant for feature 5 is one arm of `Stroke` and one arm of the exhaustive `input_of` match, added by the lane that needs it (D2). The app-level half of KS-36 (RDP, VM, games, AltGr) stays a manual check. `src/logging/writer.rs` (FU-W1).

**Depends on this lane.** `p3-3.1-held-modifiers` (it extends the builder with the held set and needs the module's batch and the ordered record); `p3-3.3-launch-de-elevate` (`platform/launch.rs` follows this module's shape); `p3-3.4-zero-alloc` and `p3-3.4-compiled-bindings` (they read this lane's bench rows); the Phase 3 book sync (D15).

## 3. Decisions

Sixteen decisions, D1-D16. Each states what is decided, why (with the evidence on `fc97949`), what it costs and what pins it. Signatures and type sketches only; no function bodies.

**Revision 4 (review round 1 of the implementation).** A seventeenth decision, D17, is in the Revision 4 section at the end of this file; D6 and D7 defer to it where they name the flag rule, and D16's rows R21 and R22 are measured again on the HEAD that carries it.

### D1: one module, and the three crate paths it may import

**What.** `src/platform/input.rs` is new, registered as `pub mod input;` in `src/platform/mod.rs` between `foreground` and `message_loop` (`src/platform/mod.rs:16-22` declares `clipboard, desktop, focus, foreground, message_loop, priority, timers`), with one sentence added to that file's module doc (`src/platform/mod.rs:1-14`). From the crate it imports exactly `crate::core::constants::{injected_sentinel, MENU_MASK_VK}` and `crate::logging::counters::{self, Counter}`; besides `std`, nothing else.

**Why.** The module must be reachable from `core::windows_actions`, which the engine imports (`src/engine/mod.rs:274`), and the engine also imports `data::*` (`src/engine/mod.rs:275-276`). A module that imported `engine` or `data` would close a cycle through `core::windows_actions`. The two paths it may import are leaves: `src/core/constants.rs:1-3` imports only `std::sync::OnceLock` and `GetCurrentProcessId`; `src/logging/counters.rs:18-20` imports only `std::fmt`, `std::sync::atomic` and `std::time::Duration`. `src/platform` imports no crate module outside its test modules today (`priority.rs:54`, `message_loop.rs:74`, `foreground.rs:243`, `clipboard.rs:1048` are its only `crate::` uses, all under `#[cfg(test)]`).

**Consequence.** Everything that needs `data` or `engine` stays out. `is_modifier` (`src/data/sequence.rs:312-329`) moves in with its own eleven-code list, and the pin that it agrees with the engine's list moves to the engine side (D12). `ComboSent` (`:195-201`), `combo_events` (`:232-251`) and `unreleased_keys` (`:253-270`) move in; their callers re-point: the `is_modifier` import and call at `src/data/paste.rs:16` and `:55`, the `ComboSent` imports at `src/core/executor/paste.rs:18` and `:86`, the `sequence::is_modifier` call at `src/core/executor/paste.rs:693`, the `ComboSent` import at `src/core/executor/testing.rs:24` and the `sequence::unreleased_keys` call at `:414`. `src/core/executor/paste.rs:166` and `:170` do not change: they call `sequence::press_combo` and `sequence::release_unreleased`, which D14 keeps in `src/data/sequence.rs` (K1-M6).

**Cost.** Nothing at run time. `data::paste` and `core::executor` gain one import of `platform::input`.

**Pins.** A scan test (C3) that the only `crate::` paths in `src/platform/input.rs` are the three named ones; `cargo check --all-targets --locked`.

### D2: `Stroke`, a pure builder of fixed capacity, and what happens when it is full

**What.**

```rust
pub(crate) const BATCH_CAPACITY: usize = 16;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Stroke {
    Key { vk: VIRTUAL_KEY, up: bool },
    Unicode { unit: u16, up: bool },
}

pub(crate) struct Batch {
    strokes: [Stroke; BATCH_CAPACITY],
    len: usize,
    mask: bool,
    keys: bool,
}

impl Batch {
    pub(crate) const fn new() -> Self;
    pub(crate) fn is_empty(&self) -> bool;
    pub(crate) fn strokes(&self) -> &[Stroke];
    pub(crate) fn push_mask(&mut self);
    pub(crate) fn push_press(&mut self, vk: VIRTUAL_KEY) -> bool;
    pub(crate) fn clear(&mut self);
}
```

`Stroke` has no `Raw` variant in this lane: it would be a variant no production code constructs, which the `-D warnings` gate rejects without an `allow`, and feature 5 is not in Phase 3. The executor path passes a slice instead of a second container, so there is one container type: `pub(crate) fn send_strokes(strokes: &[Stroke]) -> u32`. `type_text` and `press_combo` build a `Vec<Stroke>`; the sequence's `Key` and `Media` steps build `[Stroke; 2]`.

**Why.** The builders today write `INPUT` records directly: `src/core/windows_actions.rs:311-350` (`press_vk`), `src/system/system_function.rs:106-142` (`press_key`), `src/data/sequence.rs:142-165` (`type_text`), `:182-193` (`press_key`), `:203-230` (`press_combo`), `:272-286` (`release_unreleased`), `src/hook/keyboard_hook_callback.rs:360-374` (`menu_mask_inputs`) and `:376-386` (`inject_menu_mask`). Storing strokes instead of records keeps three properties: the builder is pure (no Win32 call and no table needed to build), it is small (`Stroke` is four bytes on x64, so a full batch is 64 bytes against 640 for `[INPUT; 16]`), and the test recorder records strokes without reading the `INPUT` union (D5). The records are written at send time by one writer (D3), which is where the scan table is read.

**Capacity and overflow.** 16 strokes hold the menu mask key and seven presses. `push_press` returns `false` and adds nothing when the batch is full; `carry_out` then sends the batch and pushes again (D10). A press is therefore never split between two calls: a key-down and its key-up are always in the same `SendInput`, so a short count can never leave a key-down in one call and its key-up in the next. `push_mask` is called on an empty batch only (D10), so it needs no overflow rule.

**Cost.** On the hook path, per decision that reaches `carry_out`: one 64-byte stack initialisation of the stroke batch and two flag stores, and no allocation. Per stroke: one array store. The `INPUT` records are not in the batch: they exist only in `send_counted`'s frame, in a fixed buffer that is never initialised beyond the records written (D3). A decision that sends nothing pays 64 bytes; a decision that sends one press pays those 64 bytes and the two records it writes, measured by R21 (D16).

**Pins.** A unit test that `size_of::<Stroke>() <= 8` and `size_of::<Batch>() <= 96`, so the stack figure cannot drift; `push_press` on a full batch returns `false` and leaves the batch unchanged; the `carry_out` test of D10 that overflows a batch and finds the press whole in the next one.

### D3: the sentinel, set by the one record writer

**What.** `pub(crate) fn input_of(stroke: Stroke, table: &ScanTable) -> INPUT` is the only place in `src` that writes `KEYBDINPUT {`, and it sets `dwExtraInfo: injected_sentinel()` on every record without exception. It is crate-visible because bench row R21 and the tests of C4 and C6 read a record. Both arms are spelled out (K1-I1):

| `Stroke` | `wVk` | `wScan` | `dwFlags` | `time` | table |
|---|---|---|---|---|---|
| `Key { vk, up }` | `vk` | the low byte of `table.lookup(vk)`, 0 when there is no translation | `KEYEVENTF_EXTENDEDKEY` when the byte above it is `0xE0` (D7), plus `KEYEVENTF_KEYUP` when `up` | 0 | read |
| `Unicode { unit, up }` | `VIRTUAL_KEY(0)` | `unit`, the UTF-16 code unit itself | `KEYEVENTF_UNICODE`, plus `KEYEVENTF_KEYUP` when `up` | 0 | not read |

The Unicode arm is what `unicode_input` writes today (`src/data/sequence.rs:167-180`): `wVk: VIRTUAL_KEY(0)`, `wScan: scan`, `dwFlags: KEYEVENTF_UNICODE | extra_flags`, `time: 0`, the sentinel. `KEYEVENTF_UNICODE` takes the character from `wScan` and requires `wVk == 0`, so a table lookup or an extended flag on that arm would send a different character; D7's high-byte rule therefore applies to a virtual-key stroke only.

Every send goes through `input_of` and hands its records to the private `fn call_send_input(records: &[INPUT]) -> u32`, the only line in `src` that contains `SendInput(`. The two senders differ in where the records live (K1-I2):

| Sender | Thread | Where the records live | Heap |
|---|---|---|---|
| `pub(crate) fn send_counted(batch: &mut Batch) -> u32` | the hook thread, and the main thread's drain | a fixed buffer of `BATCH_CAPACITY` slots on `send_counted`'s own frame: `[MaybeUninit<INPUT>; BATCH_CAPACITY]`, built with `std::array::from_fn(|_| MaybeUninit::<INPUT>::uninit())` | none |
| `pub(crate) fn send_strokes(strokes: &[Stroke]) -> u32` | the action executor only | `Vec<INPUT>` with capacity `strokes.len()` | yes, which `spec.md:44-46` allows the executor's `Text` |

`send_counted` writes exactly `batch.len()` records with `MaybeUninit::write` and builds the slice over that prefix with the module's third `unsafe` block (D4); nothing initialises the slots beyond them, so a two-record press writes 80 bytes and not 640. `send_strokes` is never called from the hook thread: the hook path's other entries are `send_press` (D9), which builds a two-stroke `Batch` and calls `send_counted`, and `send_mask` (D9, K2-M2), which does the same for the mask's two strokes between C4 and C5. A `Vec<INPUT>` in `send_counted` is rejected: it would put a heap allocation on every key action, which rule 1 of `CLAUDE.md` forbids.

**The one fill, the one slice, and the bench wrapper.** Two private helpers keep the build in one place: `fn fill_records(batch: &Batch, slots: &mut [MaybeUninit<INPUT>; BATCH_CAPACITY]) -> usize` writes `batch.len()` records through `input_of` and returns that count, and `fn records_prefix(slots: &[MaybeUninit<INPUT>; BATCH_CAPACITY], len: usize) -> &[INPUT]` builds the slice over the written prefix and holds the module's third `unsafe` block (D4). `send_counted` calls both, hands the slice to `call_send_input` and then empties the batch (`Batch::clear`, D10). `#[cfg(test)] pub(crate) fn build_records(batch: &Batch) -> usize` is the bench's only other caller: it calls `fill_records` on a local buffer of its own and `records_prefix` on the result, returns the slice's length and does nothing else, so R21 (D16) times the whole build and no syscall, no recorder entry and no counter. It is compiled only under `cfg(test)`, so the release binary does not contain it and no hook path reaches it.

**Why.** Rule 3 of `CLAUDE.md`: a `SendInput` path without the sentinel causes a feedback loop. Today the sentinel is written at seven production sites besides its definition and its use in `is_injected_event` (`src/core/constants.rs:15`, `:31`): `src/core/windows_actions.rs:326`, `:338`, `src/data/sequence.rs:176`, `:306`, `src/system/system_function.rs:118`, `:130`, `src/hook/keyboard_hook_callback.rs:369`. One writer makes the property structural instead of a convention seven places must remember.

**Cost.** One `OnceLock` load per record: `injected_sentinel()` is `SENTINEL.get_or_init` (`src/core/constants.rs:15-28`), so the initialiser runs once per process, on the first record ever built. Per send on the hook path: the construction of a 16-slot buffer of `MaybeUninit<INPUT>` on the frame, `len` record writes and one slice construction; the slots beyond `len` are never written. The buffer is 640 bytes of stack for a 40-byte `INPUT`, and that 40 is pinned by a `size_of` test and is UNVERIFIED until it runs. R21 (D16) measures this build, so the cut states no nanosecond figure for it.

**Pins.** The scan of D12; a unit test over every batch kind that reads each record's `dwExtraInfo` (the mask key, a key press, a combo, a `Text` batch); the Unicode record test of K1-I1 - `input_of(Stroke::Unicode { unit: 0xE000, up: false }, &ScanTable::ZERO)` has `wVk == 0`, `wScan == 0xE000`, `KEYEVENTF_UNICODE`, no `KEYEVENTF_EXTENDEDKEY`, `time == 0` and the sentinel, and the same for `0xE0FF` on the up stroke; `size_of::<INPUT>() == 40` and `size_of::<[MaybeUninit<INPUT>; BATCH_CAPACITY]>() == 640` on x64; a test that `send_counted` on a two-stroke batch hands `call_send_input` exactly two records.

### D4: three `unsafe` calls, each with its own invariant

**What.** The module has exactly three `unsafe` blocks: the `SendInput` call in `call_send_input`, the `MapVirtualKeyW` call that fills the scan table (D6), and the slice over the initialised prefix, built by `records_prefix` (D3). The `SAFETY` line of the first names the invariant: the records are a live, fully initialised slice of `INPUT_KEYBOARD` records on the calling frame, `cbSize` is `size_of::<INPUT>()`, the call only reads them, and every record carries the sentinel because `input_of` is the only writer. The second names its own: `MapVirtualKeyW` takes two scalars, reads no memory of ours and only reads the calling thread's keyboard layout. The third names its own: the first `len` slots were written by `fill_records` in this call, `len <= BATCH_CAPACITY`, `INPUT` is plain data with no drop glue, and the slice is only read: `SendInput` reads it, and the bench wrapper takes nothing from it but its length. The first two are `unsafe fn` in `windows` 0.62, in `windows::Win32::UI::Input::KeyboardAndMouse`; the third is `std::slice::from_raw_parts`.

**Why.** Rule 4 of `CLAUDE.md`. The five texts the lane replaces are at `src/core/windows_actions.rs:344-345`, `src/system/system_function.rs:136-137`, `src/data/sequence.rs:156-157`, `:290-293` and `src/hook/keyboard_hook_callback.rs:381-384`; three of them say "see type_text" or "a valid stack array", which is the shape the rule forbids.

**Cost.** None.

**Pins.** `cargo clippy --all-targets --locked -- -D warnings`; the review item "every `unsafe` block names a concrete invariant".

### D5: the test seam: one ordered record and two switches

**What.** Under `cfg(test)` the module never calls `SendInput`; it appends to one thread-local ring instead:

```rust
#[cfg(test)]
pub(crate) enum Recorded {
    Batch { strokes: [Stroke; BATCH_CAPACITY], len: usize, truncated: bool, sent: u32 },
    NotInput,
    Queued,
}

#[cfg(test)] pub(crate) fn record(entry: Recorded);
#[cfg(test)] pub(crate) fn recorded() -> (Vec<Recorded>, u32); // entries in order, and how many the ring dropped
#[cfg(test)] pub(crate) fn force_sent(n: Option<u32>);
#[cfg(test)] pub(crate) fn force_real_send(on: bool);
#[cfg(test)] fn real_send_requested() -> bool; // the read side, so `force_real_send` occurs once
```

`carry_out` records `NotInput` for a fast action that sends no key and `Queued` for an action it submits to the executor, so that one log pins the order of the batches and of everything else. The ring holds 8 entries of fixed size, counts what it dropped and allocates nothing in steady state, so bench row R22 measures no allocation. `force_sent(Some(n))` makes the seam report `n` inserted records, which is how a short count is tested. `force_real_send(true)` makes the seam call `SendInput`; only the moved ignored manual test uses it (D13).

**Where the recorder sits (K1-M4).** The whole `#[cfg(test)]` recorder block - `Recorded`, `record`, `recorded`, `force_sent`, `force_real_send`, `real_send_requested` and the ring - sits **before** `mod tests` in `src/platform/input.rs`. `production_lines` stops at the `#[cfg(test)]` + `mod tests {` pair and counts what comes before it (`src/scan.rs:262-268`), so the block is part of the module's production lines, and that is why scan 1 of D12 expects `force_real_send` exactly once there. The seam holds no second `SendInput(`: under `cfg(test)` `call_send_input` records instead of calling, and calls the same single `SendInput` line when `real_send_requested()` is set. The token `force_real_send` therefore occurs once in production lines (its definition); the moved ignored test calls it from inside `mod tests`, which the scan does not read.

**What a long batch records (K1-I3).** One ring entry is one `send_counted` or `send_strokes` call, whatever its length. For a batch of `n` strokes the entry is `Recorded::Batch { strokes, len: n, truncated: n > BATCH_CAPACITY, sent }`: `strokes` holds the first `BATCH_CAPACITY` of them, `len` is the true stroke count, `truncated` says that `strokes` is a prefix, and `sent` is the record count the seam reports inserted - `force_sent(Some(k))` when a test forces one, and `n` otherwise. The ring holds 8 entries, so a 4,000-stroke `Text` records one entry with `len == 4000`, `truncated == true` and `sent == 4000`, and `recorded()` reports no drop.

**Why.** Rule 9 of `CLAUDE.md`: under test `FastAction::run` only records, so a test that carries out a decision must not type into the machine that runs it. Today that is two records in two files: `MASKS_SENT` (`src/hook/keyboard_hook_callback.rs:409-413`, written by the test twin at `:404-407`) and `FAST_ACTIONS_RUN` (`src/core/windows_actions.rs:221-233`). `FAST_ACTIONS_RUN` stays, unchanged, for the identity of the actions that still run through `FastAction::run`; the ring takes the batches. The ring's entries name neither `FastAction` nor `BindAction`, because the module may not import `core::windows_actions` (D1).

**Consequence.** `carry_out` no longer calls `FastAction::run` for the three actions that inject keys (D9), so `FAST_ACTIONS_RUN` no longer receives them and their identity is pinned by their strokes. No existing assertion depends on that: the two assertions on `fast_actions_run()` at `src/hook/keyboard_hook_callback.rs:1199-1203` and `:1229-1233` expect `[FastAction::DoNothing]`, and the bench drains the list at `src/bench.rs:896` without asserting its content.

**Cost.** None in a release build: every item is `#[cfg(test)]`.

**Pins.** The order test of D10; a test that a batch is recorded and nothing reaches Windows; a scan that `force_real_send` appears nowhere but in `src/platform/input.rs` and the moved ignored test (D13).

### D6: the scan-code table, built once on main and read by index

**What.**

```rust
pub(crate) struct ScanTable { raw: [u32; 256] }

impl ScanTable {
    pub(crate) const ZERO: ScanTable;
    pub(crate) fn lookup(&self, vk: VIRTUAL_KEY) -> u32;   // what MapVirtualKeyW returned, untruncated; 0 above 0xFF
    pub(crate) fn from_map_virtual_key() -> ScanTable;     // the only MapVirtualKeyW call site
}

static ZERO_TABLE: ScanTable = ScanTable::ZERO;            // C4: what table() returns before C6
static SCAN_TABLE: OnceLock<ScanTable> = OnceLock::new();  // C6

pub(crate) fn init_scan_table() -> &'static ScanTable;     // get_or_init; main thread, before the hook
pub(crate) fn table() -> &'static ScanTable;                // get(), or &ZERO_TABLE
```

`table()` exists from C4, where it returns `&ZERO_TABLE`; C6 adds the `OnceLock` and `init_scan_table()` and changes `table()` to `SCAN_TABLE.get().unwrap_or(&ZERO_TABLE)`. That is what makes C6's red an assertion and not a compile error: the test calls `table()`, which before C6 is all zeros.

**Where `init_scan_table()` runs (K1-M11).** It is called inside `MainThread::new` **before** the `installed` check (`src/hook/main_thread.rs:718-730`), after `GestureTimers::new()?` (`:707`) and after `MainState` is built (`:713-717`); `App::run` calls `MainThread::new` at `src/core/app.rs:252`, before `hook.install()` at `src/core/app.rs:287`. A `new()` that fails on the `installed` check still fills the table, and `get_or_init` runs once; a `new()` that fails earlier, on the timer, leaves `ZERO_TABLE`, which is today's behaviour. C6's test therefore calls `let _ = MainThread::new();` and reads `table()` whatever that call returned.

`table()` uses `get()` and never `get_or_init`: a lookup before the table exists reads all zeros and makes no Win32 call, so no path can reach `MapVirtualKeyW` from the hook thread.

**One representation (K2-M4).** The table stores the value `MapVirtualKeyW` returned, as `u32`, untruncated and underived: 256 entries of four bytes, 1024 bytes in all, built once on main. An `0xE1` code is stored whole, so Pause's documented `0xE11D45` fits and C6 can assert it; nothing truncates and nothing derives at build time. The derivation happens in one place, `input_of` (D3, D7): `wScan = (raw & 0xFF) as u16`, and `KEYEVENTF_EXTENDEDKEY` when `((raw >> 8) & 0xFF) == 0xE0`. There is one value type (`u32`), one storage rule (the raw value) and one flag rule (the masked byte above the low one); `ScanEntry`, a `u16` table and a derived entry are all rejected (section 3.1).

**Why.** `wScan` comes from `MapVirtualKeyW(vk, MAPVK_VK_TO_VSC_EX)`, which is 4 and, for an extended scan code, "the high byte of the returned value will contain either 0xe0 or 0xe1"; "If there is no translation, the function returns 0" ([MapVirtualKeyW](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-mapvirtualkeyw)). Looking the code up per press would put a user32 call on the hook path; a table built at startup makes it an index. 256 entries cover the whole virtual-key space, whose codes are 0x01-0xFF. The table is a parameter of the pure builder (`input_of(stroke, table)`), so the builder's tests and bench row R21 need no Win32 call at all. The table holds the raw value as `u32` and nothing derived, so the rule under test stays in `input_of` (D7) and a test can assert the rule against whatever the machine returned and the documented value separately, Pause included (K1-I4, K2-M4). `MapVirtualKeyW` is already in the enabled feature `Win32_UI_Input_KeyboardAndMouse` (`Cargo.toml:41-47`); no Cargo change.

**Residual, declared.** `MapVirtualKeyW` translates with the calling thread's keyboard layout: "To specify a handle to the keyboard layout to use for translating the specified code, use the MapVirtualKeyEx function" (same page). The table is therefore the daemon's layout at startup, and a letter's scan code follows it; a layout switched while the daemon runs leaves the table as it was. A per-layout table through `MapVirtualKeyEx` is a follow-up (FU-I2, section 11), not this lane.

**Cost.** Startup: 256 `MapVirtualKeyW` calls on the main thread, once, before the hook exists, and a 1024-byte table. Per record: one bounds-checked index into a 256-entry array of `u32`. No Win32 call, no lock, no allocation on the key path.

**Pins.** A read-only unit test on `from_map_virtual_key()` for the layout-independent keys (D7); a test that a batch built with `ScanTable::ZERO` has `wScan == 0` and no extended flag; a test that `table()` equals `from_map_virtual_key()` after `init_scan_table()`; a test that `lookup` returns 0 for a code above `0xFF`; a test that `size_of::<ScanTable>() == 1024`; row R21v (D16) measures one `MapVirtualKeyW` call on the parent tree.

**Revision 4 (review round 1 of the implementation): D17.** The table's type, its build and its place are unchanged; what changes is that the flag no longer comes from the table alone. See D17 in the Revision 4 section.

### D7: the extended flag comes from the high byte, and `0xE1` gets none

**What.** `input_of` derives `wScan` and the flag from what the table holds; it never looks a key up in a list. The table holds the raw value `MapVirtualKeyW` returned, as `u32` and untruncated (D6, K2-M4), and the rule is:

- `raw == 0` -> `wScan = 0`, no `KEYEVENTF_EXTENDEDKEY`. This is the no-translation case, and the menu mask key's case (D12).
- `((raw >> 8) & 0xFF) == 0xE0` -> `wScan = (raw & 0xFF) as u16`, `KEYEVENTF_EXTENDEDKEY`.
- any other byte above the low one, `0xE1` included -> `wScan = (raw & 0xFF) as u16`, no flag.

The masked form matters: `MapVirtualKeyW` may return a 24-bit value for Pause, `0xE11D45`, whose `raw >> 8` is `0xE11D` and not `0xE1`; the byte above the low one is `0x1D`, so the flag is not set either way. The table stores that 24-bit value whole, so the test can assert it (K2-M4). The rule applies to `Stroke::Key` only; `Stroke::Unicode` never reads the table (D3, K1-I1).

**Why.** Microsoft's list is longer than the roadmap's. The roadmap names the arrows, Ins, Del, Home, End, PgUp, PgDn, RCtrl, RAlt, Win and Apps; the same documentation also names Print Screen, Break and the numpad Divide and Enter, and its scan table gives `0xE0`-prefixed codes for the media keys (`Volume Increment 0xE030`, `Play/Pause 0xE022`). The flag itself is documented as `isExtendedKey ... 1 if scancode has 0xE0 prefix`, with `scanCode = MAKEWORD(scanCode, 0xE0)` ([About Keyboard Input](https://learn.microsoft.com/en-us/windows/win32/inputdev/about-keyboard-input)). A hand-written list would go stale against the table the OS gives.

**The `0xE1` case, declared.** Pause is the only `0xE1` key and it is not one scan code: the same page gives it as `0xE11D45 0xE046 0x0045`. One `KEYBDINPUT` per stroke cannot carry that sequence, so `PressKey("Pause")` goes out as the low byte with no flag. The low byte of `0xE11D45` is `0x45`, which is NumLock's scan code (Microsoft's `0x0045`), so a program that reads scan codes can take the press for NumLock (K1-M10). That is a residual of this lane (FU-I3, section 11) and a manual check, not a defect of the builder: M7 compares against `0x45`, or against the low byte of whatever `raw` the machine returns for `VK_PAUSE`, which the developer records in `impl.md`. The read-only test asserts the documented `0xE11D45` as the table's value for `VK_PAUSE`, which the `u32` table holds whole; no truncation happens anywhere in the module, so a differing value is a machine disagreement under the correction rule below and never a truncation artefact (K2-M4).

**NumLock, declared.** KS-36's text lists Num Lock among the extended keys; Microsoft's page says Num Lock "is not considered an extended key despite appearing in the extended key name table" and gives it as `0x0045`, with `0xE045` "as seen in legacy keyboard messages". The module sends what the table returns, and the read-only test asserts the documented `0x0045` like any other key, under the correction rule below. `book/src/audit.md` keeps its finding (only status lines change).

**When the machine disagrees (K1-I4).** The rule under test is the derivation above, checked against whatever `from_map_virtual_key()` returned; the documented scan codes are the expected values. Both are asserted. If a documented value differs on the machine that runs the suite, the developer corrects that key's expected value to the measured one **before C6 is committed**, so that no test is left red, and records in `impl.md` the key, the documented value, the measured value and the layout (`GetKeyboardLayout(GetCurrentThread())` with its name) as a declared cut deviation. No assertion is deleted, no test is ignored and none is weakened; the rule assertion stays for every key. If the measured value changes what the lane sends - a different scan code, or an extended flag the documentation does not give - the developer opens FU-I5 (section 11) instead of changing the behaviour silently.

**A second machine, CI included (critic's question 2, K3-M2).** The keys D6 lists as layout-independent are those whose scan code does not follow the keyboard layout: the modifiers, the navigation block, F1-F24, the numpad digits, Pause, NumLock and the media keys. By documentation rather than by measurement - nothing in this cut was run - their values are the hardware scan codes of the standard scan code set: `MapVirtualKeyW` returns the scan code the calling thread's layout holds for the key, a layout's table for a non-character key is that standard set, and no documented behaviour makes it depend on the OS build (unverified: no Microsoft page states it either way). The cut therefore asserts one set of expected values for every machine, and the correction rule above applies only to the machine that runs the suite before C6 is committed. The developer's run and the tester's run are two runs on the owner's machine with the owner's layout - the tester works in its own worktrees, not on another machine - so they cannot disagree; a value that differs there is corrected as the rule says, and a value that changes what the lane sends is FU-I5. A CI-only disagreement is a different case: it contradicts the documented property this paragraph relies on, so no correction inside the lane can make one suite green on both machines without weakening an assertion, which the rule forbids. The lane's commits stand, the developer records the key, all three values, the machine and the layout in `impl.md` and reports it at once, and the orchestrator chooses between two follow-ups - a table per OS build, or a table per layout through `MapVirtualKeyEx` (FU-I2). The lane cannot learn of it earlier: only the merge step pushes, so no CI run of this branch exists inside the lane.

**Cost.** One shift and one compare per record.

**Pins.** The read-only test on `from_map_virtual_key()`: for every key below, the flag is set or not as the rule says, computed from the value the table returned, and that value equals the documented one. The flag is set for RCtrl, RAlt, Ins, Del, Home, End, PgUp, PgDn, the four arrows, LWin, RWin, Apps, PrintScreen and Divide; it is never set for LCtrl, LAlt, LShift, RShift, F1-F24, Esc, Tab, Enter or the numpad digits; Pause has none and its table value is the documented `0xE11D45`; NumLock is `0x0045` with no flag, and the media keys carry their `0xE0` prefixes. Every one of these values is UNVERIFIED until the test runs: nothing in this cut was executed, and no scan code here comes from a measurement. A differing value is handled by the correction rule above, not by weakening the test.

**Revision 4 (review round 1 of the implementation): D17 supersedes this decision's rule.** The high byte alone leaves ten navigation keys without `KEYEVENTF_EXTENDEDKEY` on the Windows build this lane measured, and two keyboard layouts agree, so the flag rule is D17's. This decision's correction rule, its second-machine paragraph and its `0xE1` and NumLock paragraphs stay in force where D17 does not say otherwise; its Pins sentence about PrintScreen does not, and Q10 of Revision 4 is the orchestrator's lever on that.

### D8: `Text` presses Enter for `\n`, `\r` and `\r\n`, and Tab for `\t`, in one call

**What.** A pure `pub(crate) fn text_strokes(text: &str) -> Vec<Stroke>` walks the text once:

| In the text | Strokes |
|---|---|
| `\r\n` | one Enter press: `VK_RETURN` down, then up |
| `\n` | one Enter press |
| `\r` | one Enter press |
| `\t` | one Tab press: `VK_TAB` down, then up |
| any other scalar value | its UTF-16 units as `Stroke::Unicode` down and up (two units for a surrogate pair) |

The whole text is one batch and one `SendInput`, in the text's order. `data::sequence::type_text` builds it for the `Text` macro step (`src/data/sequence.rs:117`) and `Win32Runner::action` calls the same function for the `Text` action (`src/core/executor/mod.rs:154`), so the action and the step get the same batch and the same single call. An empty text builds no stroke and sends nothing, as today (`src/data/sequence.rs:146-148`).

**One call whatever the length (K1-I3).** `text_strokes` returns `Vec<Stroke>` with capacity `s.encode_utf16().count().saturating_mul(2)`, the bound `type_text` uses today (`src/data/sequence.rs:145`); the Enter and Tab rules can only make a text shorter, never longer. The whole text is sent by one `send_strokes` call, which builds one `Vec<INPUT>` on the executor (D3) and calls `SendInput` once. The hook path's fixed capacity never applies to a `Text`, because a `Text` runs on the action executor: `spec.md:44-46` gives it a heap buffer of any length and forbids splitting it into several calls, which would let the user's keys land between the chunks.

**Why.** Known issue 34 (`book/src/config/known-issues.md:78`): `\n`, `\t` and `\r` are sent as the characters U+000A, U+0009 and U+000D, so "anything that reacts to the key itself (sending in a messenger, submitting a form, moving the focus with Tab, autocompletion, terminals) does not see it" (`book/src/config/actions.md:439`). `\r\n` must be one Enter and not two: a real line break in a file with CRLF endings is two characters (`book/src/config/actions.md:441`), and a text taken from such a file would otherwise press Enter twice.

**Cost.** Off the hook path: `Text` runs on the action executor. A text without controls builds the same number of records as before; a text with `\r\n` builds two fewer.

**Pins.** The unit test on `text_strokes`: `Text("a\nb\tc\r\nd")` builds unicode `a`, one Enter press, unicode `b`, one Tab press, unicode `c`, one Enter press, unicode `d` - fourteen strokes in one batch; the same test for a lone `\r`, for a text that ends in `\r\n`, and for a surrogate pair; `text_strokes("a\u{E000}b")` yields the two Unicode strokes of U+E000, whose record carries no extended flag (the record is pinned in C4, K1-I1). The long-text test of the spec's acceptance (`spec.md:75-76`): a text of 2,000 `a` characters records exactly one `Recorded::Batch` with `len == 4000`, `truncated == true`, `sent == 4000`, the first sixteen strokes intact, and no dropped ring entry - once through `sequence::type_text`, the macro step, and once through `Win32Runner::action(&BindAction::Text(..))`, the action's entry (`src/core/executor/mod.rs:147-173`, whose `Text` arm calls `sequence::type_text` at `:154`). The manual check that `Text("a\nb")` gives two lines in Notepad (section 9).

### D9: which fast actions inject a key, and where `VK_CAPITAL` lives

**What.**

```rust
impl FastAction {
    /// The key this action presses, or `None` when it sends no key.
    pub(crate) fn strokes(&self) -> Option<VIRTUAL_KEY>;
}

impl SystemFunction {
    /// The key this function presses, or `None` when it sends none.
    pub(crate) fn key(self) -> Option<VIRTUAL_KEY>; // ToggleCapsLock => Some(VK_CAPITAL)
}
```

`FastAction::strokes` spells out every arm: `PressKey(vk) => Some(*vk)`, `Media(key) => Some(key.as_vk())`, `ToggleCapsLock => SystemFunction::ToggleCapsLock.key()`, and `SwitchLanguage | SwitchLanguageBackward | PostMessage { .. } | DoNothing => None`. `SystemFunction::key` names `VK_CAPITAL` in `src/system/system_function.rs`, the one place that names it, and `FastAction::strokes` delegates to it.

**Why.** `carry_out` has to know, without running anything, whether an action adds strokes to the batch (D10). The house style for that decision already exists three times in the same file - `as_fast` (`src/core/windows_actions.rs:236-239`), `repeats_by_default` (`:281-285`) and the arm list at `:296-307` - each with "every arm is spelled out, so a new action does not compile until its place is decided". Both key builders send exactly one press, which is what `Batch::push_press` builds: `press_vk` (`src/core/windows_actions.rs:311-350`) and `SystemFunction::press_key` (`src/system/system_function.rs:106-142`).

**Consequence.** `SystemFunction::toggle_caps_lock` (`src/system/system_function.rs:102-104`) and `SystemFunction::press_key` (`:106-142`) are deleted. `execute`'s `ToggleCapsLock` arm (`:36`) sends one counted press through the module, so `execute` stays total for a direct caller. `FastAction::run` (`src/core/windows_actions.rs:201-219`) keeps every arm: its three key arms call the module's `send_press`, so `run` stays total, and under test it still only records (rule 9 of `CLAUDE.md`).

**`send_press` has a test caller (K1-M5).** `run`'s match is inside `#[cfg(not(test))]` (`src/core/windows_actions.rs:204-217`) and `carry_out` no longer calls `run` for a key action (D5, D10), so under `cfg(test)` nothing would call `send_press`: clippy compiles the test target and would fail on dead code. The module's test `send_press_records_one_key_press` calls `send_press(VK_LEFT)` and asserts one recorded batch `[Left down, Left up]` with `sent == 2`. No `#[cfg_attr(test, allow(dead_code))]` is added, so the house attribute that `press_vk` carries today (`src/core/windows_actions.rs:315`) is not needed here.

**`send_mask`, the mask's own sender for one commit (K2-M2).** Between C4 and C5 the mask still goes out in its own call, so C4 adds `pub(crate) fn send_mask() -> u32`: it builds `Batch::new()`, calls `push_mask()` and hands the batch to `send_counted`, which sends the two mask strokes, records one `Recorded::Batch { strokes: [E8 down, E8 up], len: 2, truncated: false, sent }` and bumps `MenuMaskShort` at most once on a short count (D5, D11). It holds no counter logic and no recorder logic of its own, and its only caller is `carry_out` in C4, so it is neither dead code nor a second injection path. C5 deletes it, because `carry_out` then pushes the mask into the decision's batch (D10) and the mask has no call of its own. It lives for exactly one commit because C4 must keep the mask and the key in separate calls - that is C5's red - and section 6's inventory lists it under C4.

**Cost.** One `Option<VIRTUAL_KEY>` return per action on the hook path: a compare and a branch. No allocation, no call into the module, no Win32 call.

**Pins.** A unit test over all seven `FastAction` variants and all six `SystemFunction` variants: `ToggleCapsLock` maps to `VK_CAPITAL`, `PressKey` and `Media` map to their own codes, and the four non-key actions map to `None`.

### D10: `carry_out` batches the mask with the first key action; four things end a batch

**What.** `carry_out` (`src/hook/keyboard_hook_callback.rs:312-334`) keeps its signature, its destructuring without `..` and its `ran_action` result. It creates one `Batch`, pushes the mask when the decision asks for one, then walks `fire` in order:

| Step, in order | What `carry_out` does | Ends the batch |
|---|---|---|
| the decision's `mask` | `push_mask()`, before every action | no |
| a fast action whose `strokes()` is `Some(vk)` | `push_press(vk)`; if the batch is full, `send_counted` and `push_press` again | only when it was full |
| a fast action whose `strokes()` is `None` (`SwitchLanguage`, `SwitchLanguageBackward`, `PostMessage`, `DoNothing`) | `send_counted`, then `fast.run()`, then `record(NotInput)` | yes |
| a slow action (`Launch`, `OpenUrl`, `Text`, `Paste`, `Sequence`) | `send_counted`, then `hook.submit(action, target)`, then `record(Queued)` | yes |
| the end of `fire` | `send_counted` | yes |

`send_counted` on an empty batch sends nothing, records nothing and bumps nothing. `carry_out` returns `false` at once when the decision asks for no mask and its `fire` is empty, so an ordinary key builds no batch at all; that is the path R12 measures, and the unbound-A half of R4 (D16). `ran_action` keeps its meaning: the mask or a fast action ran on this thread; a queued action does not count (roadmap item 3.5).

**A send empties the batch (K1-M1).** `send_counted` sends and then calls `Batch::clear()`, which sets `len = 0`, `mask = false` and `keys = false`; on an empty batch it returns at once and changes nothing. `carry_out` therefore never re-sends a batch, and a second batch in the same decision carries only its own kinds: a decision whose first batch held the mask and whose second does not cannot bump `menu_mask_short` for the second batch.

**Why.** The mask belongs to the event being decided, so it goes ahead of every key an action sends (`src/hook/keyboard_hook_callback.rs:303-307`), and the scope asks for it to share the call with the first key action (scope A6 and F4). A non-input action must not run while a batch is pending: its `PostMessageW` could be handled by the target before the keys that were decided before it. A slow action must not be queued behind an unsent batch for the same reason. The split lives today in `dispatch` (`src/hook/keyboard_hook_callback.rs:343-355`), which returns `false` for a queued action.

**Cost.** A decision with the mask and one key action makes one `SendInput` instead of two, so one syscall less on the hook path. A decision with no key action pays the 64-byte init of D2 and one `is_empty` check. No allocation, no lock, no Win32 call beyond the one send.

**Pins.** The order test of scope A6: `Decision { mask: true, fire: [PressKey(Left), PostMessage(WM_NULL), PressKey(Home)] }` records `[E8 down, E8 up, Left down, Left up]`, then `NotInput`, then `[Home down, Home up]`. The same decision with `mask: false` records two batches and no mask stroke. A decision with only `DoNothing` records one `NotInput` and no batch. A decision whose actions overflow `BATCH_CAPACITY` records the overflowing press whole in a second batch. An empty batch records nothing.

### D11: the two counters count a batch kind, once per batch

**What.** `Counter::MenuMaskShort` and `Counter::KeyPressShort` stay, with their `Display` names `menu_mask_short` and `key_press_short` (`src/logging/counters.rs:138-139`), their slots (`:202-203`) and `SLOTS = 15` (`:23`). Their meaning becomes: `menu_mask_short`, a batch that carried the menu mask key was not inserted whole; `key_press_short`, a batch that carried a key press was not inserted whole. `Batch` remembers which kinds it holds (the `mask` and `keys` flags of D2), and `send_counted` bumps each counter at most once per batch, so a short batch that carried both kinds bumps both. The doc comments at `src/logging/counters.rs:28-32` are rewritten; `Counter::ALL` (`:91-107`) and `warns` (`:114-132`) do not change.

**Why.** The scope allows either documenting the new meaning or keeping one counter per batch kind (`phase-3/scope/3.1-input.md:146`). Keeping both names means that no log line changes and no slot is added. "At most once per batch" is what keeps the counters comparable with today's: today's mask is one two-record call and today's key press is one two-record call, so one bump each.

**A short count is counted, not repaired.** The scope asks for exactly that (`3.1-input.md:487`, A7), and a second `SendInput` on the hook path would be a second syscall in the one case where the first one already failed. The residual is declared: a hook-thread batch cut short can leave a key-down inserted without its key-up, and batching adds the mask key to that exposure. The executor's combo path repairs its own short batch (`unreleased_keys`, `src/data/sequence.rs:253-270`, reached through `Desk::release_after` at `src/core/executor/paste.rs:169-171`); the hook path does not. FU-I1 (section 11) proposes the same repair for hook-thread batches, with its own latency statement and its own decision.

**Cost.** Two flag reads per send and, only on a short count, one atomic RMW per counter.

**Pins.** A unit test through the seam: `force_sent(Some(1))` on a mask batch bumps `MenuMaskShort` once and `KeyPressShort` not at all; on a key batch the reverse; on a mixed batch both once; a full count bumps nothing; an empty batch bumps nothing; and a decision that overflows into two batches, the first with the mask and the second without, bumps `menu_mask_short` only when the first batch is the short one (K1-M1). The counters line of `book/src/config/errors.md:272` is rewritten to the new meaning (D15).

### D12: five scans, and the shared `fn_lines` of FU-S1

**What.**

1. **`the_input_module_is_the_only_injection_site`**, in the tests of `src/platform/input.rs`, replaces the pin this lane deletes (D13). It reads `code_lines` and `production_lines` (`src/scan.rs:118`, `:262`) over every `.rs` file under `src` (`rust_files`, `src/scan.rs:16`), sorted, skipping `src/bench.rs`, `src/scan.rs` and every `*/testing.rs` exactly as the deleted pin did. Its expected table, per file:

| Token | Expected outside tests |
|---|---|
| `SendInput(` | `src/platform/input.rs`: 1 |
| `KEYBDINPUT {` | `src/platform/input.rs`: 1 |
| `injected_sentinel()` | `src/core/constants.rs`: 2, `src/platform/input.rs`: 1 |
| `MapVirtualKeyW(` | `src/platform/input.rs`: 1 |
| `force_real_send` | `src/platform/input.rs`: 1, counted because the `#[cfg(test)]` recorder sits before `mod tests` (D5, K1-M4); the seam calls `call_send_input`, so no second `SendInput(` exists |

   The tokens are assembled with `concat!`, so the file does not match itself, as the deleted pin did (`src/data/sequence.rs:484-485`). A second assertion in the same test pins the import set of D1: every `crate::` path in the module's production lines is `crate::core::constants` or `crate::logging::counters`.

2. **The no-`log::` scan** `the_functions_on_the_hook_path_log_nothing` (`src/logging/mod.rs:407-...`) changes three entries. `("src/core/windows_actions.rs", Some("fn press_vk("))` (`:415`) is replaced by `("src/platform/input.rs", None)`, which scans the whole non-test part of the new module - the module is `log::`-free by D14, so `None` is the strongest form. `("src/system/system_function.rs", Some("fn toggle_caps_lock("))` (`:437`) and `("src/system/system_function.rs", Some("fn press_key("))` (`:439`) are removed, because both functions are gone (D9). `fn as_fast(`, `fn run(` and `fn execute(` stay.

3. **FU-S1.** `phase-3/follow-ups.md:9` asks this lane to move three scans off a line-based helper that still has the lexical holes lane 2 closed: `src/hook/keyboard_hook_callback.rs:1654-1663` (`non_test_lines`, over `text.lines()`), `src/system/system_function.rs:361-391` (`non_test_lines` and `function_text`, both over raw lines) and `src/hook/watchdog/mod.rs:2814-2841` (`non_test_lines` and an `fn_lines` that returns lines). C2 moves the pair into `src/scan.rs`, which already owns the lexical `code_lines`, `production_lines`, `cfg_not_test_block` and `doc_code_lines` (`src/scan.rs:1-10`), and re-points every user: `logging`'s no-`log::` scan, the gesture-path scan, the `system_function` scan and the watchdog's three scans (K2-M3). The shared pair is `pub(crate) fn tests_start(lines: &[&str]) -> usize` and `pub(crate) fn fn_lines(text: &str, signature: &str) -> RangeInclusive<usize>`, both moved from `src/logging/mod.rs:287-292` and `:298-316` (K1-M8). The shared `fn_lines` keeps `logging`'s single panic message, `no complete function `{signature}` before the tests module` (`src/logging/mod.rs:315`), which also covers a function whose braces never balance; the watchdog's own `fn_lines` (`src/hook/watchdog/mod.rs:2828-2841`) and its two messages - `no function `{signature}`` at `:2832` and `the function `{signature}` does not end` at `:2840` - are deleted. The watchdog's three scans read code lines, two of them as range checks: `no_key_data_leaves_the_raw_input_read` (`:2907-2935`) replaces `allowed.contains(line)` (`:2924`) with `allowed.iter().any(|range| range.contains(&number))` over the numbers of `production_lines`, and `the_buffered_read_answers_through_the_method_that_clears_its_buffer` (`:2938-2959`) counts `.take(` and `count_raw_keys(` inside the range instead of filtering a `Vec<&str>`. The third, `the_watchdog_injects_no_input` (`:2849-2904`), uses both helpers too - `non_test_lines` at `:2869` and `:2886`, and `fn_lines` for four signatures in two other files (`reinstall_keyboard_hook(`, `reinstall_keyboard_hook_with(` in `src/hook/keyboard_hook.rs`; `reinstall_if_silent(`, `dispatch_sent_messages(` in `src/hook/main_thread.rs`) - and collects a `Vec<(String, Vec<String>)>` of lines (`:2861`, `:2871-2874`, `:2887-2893`). It becomes the same shape: `production_lines` for its four whole files (`src/hook/watchdog/mod.rs`, `src/hook/watchdog/decision.rs`, `src/hook/health.rs`, `src/hook/installer.rs`), the shared `fn_lines` range indexed into `code_lines` for the four signatures, and its five assembled tokens (`SendInput`, `keybd_event`, `mouse_event`, `KEYBDINPUT`, `INPUT_KEYBOARD`, `:2854-2860`) searched in code lines only, so a token inside a comment or a string no longer counts (K2-M3). The verdict cannot change: `code_lines` only removes comments and literals, and none of the tokens - `VKey`, `MakeCode`, `.take(`, `count_raw_keys(`, `thread::spawn`, `thread::Builder`, `thread::scope`, `use std::thread`, `PostMessageW(`, `SendInput`, `keybd_event`, `mouse_event`, `KEYBDINPUT`, `INPUT_KEYBOARD`, `debug_hold::`, `#[cfg(debug_assertions)]` - is searched inside a literal.

4. **The modifier pin** moves to the engine side, into the tests of `src/engine/modifiers.rs`: every code in `MODIFIERS` (`src/engine/modifiers.rs:16-28`) is `platform::input::is_modifier`, and every code `is_modifier` accepts is in `MODIFIERS`. It cannot live in the module, which may not import `engine` (D1).

5. **The gesture path's thread scan (K1-M3).** `the_gesture_path_starts_no_thread` (`src/hook/keyboard_hook_callback.rs:1675-1722`) reads every file under `src/hook` and `src/engine` plus a fixed list of six files (`:1695-1704`). `src/platform/input.rs` is in none of those sets, although after this lane it runs on the hook thread for every key action and every mask. C4 adds it to that list, which then holds seven entries; `assert!(files.len() >= 15)` (`:1706`) stays true. The scan is rewritten by C2, because it reads `non_test_lines` (`:1716`).

**Why.** Lane 3's lesson: a refactor can silently unpin a rule, so before anything is deleted the behaviour it pinned must be pinned elsewhere. The three tokens of the deleted pin are pinned again by scan 1 with the new counts; the mask's records are pinned by a module test (D13); the modifier list is pinned from both sides by scan 4.

**Cost.** Test-only.

**Pins.** Scan 1 is red on the parent tree, where the counts are today's - `SendInput(` in four files, `KEYBDINPUT {` in four, `injected_sentinel()` in five (`src/data/sequence.rs:490-518`) - and green after the port. Scan 2 fails at once if a function on the hook path names `log::`. Scan 3's red is a compile error (C2): `src/scan.rs` has no `fn_lines` and no `tests_start` on the parent, and the new test in its tests module calls both. Scan 5 fails at once if the module names a way to start a thread.

### D13: the moved manual test, and the pin this lane deletes

**What.**

- The ignored manual test `the_menu_mask_key_is_inserted_into_the_input_stream` (`src/hook/keyboard_hook_callback.rs:1773-1777`) moves into the tests of `src/platform/input.rs`. It sets `force_real_send(true)`, builds a mask batch, sends it and asserts that both records were inserted. Its `#[ignore = "manual: ..."]` reason is rewritten to name the mechanism: it injects vk 0xE8 down and up into the live input stream through `force_real_send`, and a human checks that nothing is typed and no menu opens. It stays ignored and is never run by an agent.
- `menu_mask_inputs_are_vk_e8_down_then_up_tagged_with_the_sentinel` (`src/hook/keyboard_hook_callback.rs:1098-1116`) becomes a module test that reads the two records of a mask batch: `wVk == 0xE8`, `wScan == 0` (the table has no translation for 0xE8, D7), no `KEYEVENTF_EXTENDEDKEY`, `KEYEVENTF_KEYUP` on the second, `time == 0`, and the sentinel on both.
- `carry_out_sends_the_menu_mask_only_when_the_decision_asks` (`src/hook/keyboard_hook_callback.rs:1118-1133`) becomes a `carry_out` test on the recorder: `mask: true` records exactly one batch whose strokes are `[E8 down, E8 up]`, `mask: false` records none.
- The pin `the_paste_adds_no_injection_site` (`src/data/sequence.rs:479-561`) is deleted in the commit that ports the builders. Its replacement is scan 1 of D12, which pins the same three tokens with the new counts, together with the module tests that read the records.

**Why.** The manual test exists because no automated test may inject input; it has to keep working after the mask moves, or the lane loses its only live check of the mask key. The pin says so itself: "The input-module lane of roadmap item 3.1 replaces this pin by its scan" (`src/data/sequence.rs:483-485`).

**Cost.** None in a release build.

**Pins.** The three tests above; scan 1 of D12; the checklist item "every ignored test is listed under Manual checks".

### D14: the executor path keeps its four wrappers and its three warning texts

**What.** `src/data/sequence.rs` keeps `type_text`, `press_key`, `press_combo` and `release_unreleased` as thin callers of the module, and gains one helper:

```rust
pub(crate) fn type_text(s: &str);
fn press_key(vk: VIRTUAL_KEY);
pub(crate) fn press_combo(keys: &[VIRTUAL_KEY]) -> ComboSent; // ComboSent now lives in platform::input
pub(crate) fn release_unreleased(keys: &[VIRTUAL_KEY], sent: u32) -> u32;
pub(crate) fn send_or_warn(label: &str, sent: u32, of: usize);
```

`type_text` builds `text_strokes` (D8) and sends it; `press_key` builds `[Stroke::key_down(vk), Stroke::key_up(vk)]`; `press_combo` builds `combo_events`, which now returns `Vec<Stroke>` and lives in the module with `unreleased_keys` and `is_modifier` (D1); `release_unreleased` sends the key-ups `unreleased_keys` names and keeps its `#[cfg_attr(test, allow(dead_code))]` (`src/data/sequence.rs:276`). Each of the three warns through `send_or_warn`, whose texts stay byte for byte what they are today: `type_text: SendInput sent {sent} of {of} inputs`, `press_key: SendInput sent {sent} of {of} inputs` and `press_combo: SendInput sent {sent} of {of} inputs` (`src/data/sequence.rs:160-163`, `:191`, `:221-224`). `ComboSent.of` is the number of strokes, which is the number of records today (`src/data/sequence.rs:226-229`).

**Why.** The module must stay `log::`-free so that the no-`log::` scan can take its whole non-test part with `None` (D12); the executor thread may log, and it does today. Keeping the four wrappers keeps every caller as it is: the macro steps (`src/data/sequence.rs:117`, `:121`, `:123`, `:130`), the `Text` action (`src/core/executor/mod.rs:154`), the paste desk (`src/core/executor/paste.rs:165-171`) and the tests (`src/core/executor/testing.rs:24`, `:414`). Keeping the three texts means that `book/src/config/errors.md:274` needs no edit and no log line changes.

**Cost.** None on the hook path. On the executor, one `Vec<Stroke>` where there was one `Vec<INPUT>`.

**Pins.** A test that forces a short count on the executor path and captures the line: `type_text: SendInput sent 1 of 4 inputs`, and the same for `press_key` and `press_combo`. The two sequence tests that move with the code - `is_modifier_classifies_correctly` (`src/data/sequence.rs:371-378`) and `the_key_ups_left_after_a_cut_short_combo` (`:417-457`) - move into the module's tests unchanged, and the engine-side pin of D12 is added beside them.

### D15: what the lane writes, and what it hands to the phase book sync

**The rule.** The lane edits a page exactly when the lane changes a sentence on it. On every page it edits, the docs commit re-pins, to the lane's sha, every permalink **at the sha that page's facts line names** (`f4c1fb6` on all of them) into a source file the lane edits, and re-derives each range from the new file; a range that did not move comes out identical, and the developer says so in `impl.md`. Permalinks at any other sha (`7cb3521`, `20af28d`, `6d67816`) are citations into an immutable commit and are left exactly as they are, which is why `book/src/audit.md`'s links are not touched: `CLAUDE.md` allows only its status lines to change (K1-I5, K1-M7). Each edited page's facts line names the lane's sha, taken as `git rev-parse HEAD` at the start of the docs commit, as lane 3's C16 did: the branch merges with `--no-ff`, so that sha is an ancestor of the merge commit and its links resolve. The docs commit moves no source line, so the re-pinned ranges are the merge commit's ranges. Where a cited function no longer exists - `press_vk`, `SystemFunction::press_key`, `menu_mask_inputs`, `inject_menu_mask` - the citation becomes the plain path `src/platform/input.rs`, which the phase book sync may turn into a permalink. No heading and no `<a id=...>` anchor changes on any edited page, so no intra-book link breaks; the developer checks that `git diff` shows no removed `-### ` or `-<a id=` line.

| Page | What the lane changes |
|---|---|
| `book/src/config/actions.md` | `:3` (facts line); `:104` (`ToggleCapsLock`: `wScan = 0` and the file it cites); `:175` (`PressKey`: `wScan = 0`, no extended flag, the counter); `:358` ("the scan code of the keystroke" among the limits); `:430-431` (the `Text` batch); `:439` (the known-issue warning closes); `:441` (the CRLF sentence gains that `"\r\n"` is now one Enter press) |
| `book/src/config/keys.md` | `:8` (facts line); `:219` (section 6.8: `wScan = 0`, no `KEYEVENTF_EXTENDEDKEY`); `:223` (the `Combo` bullet's two citations are re-pointed: `is_modifier` now lives in `src/platform/input.rs` and `press_combo`'s range moves); `:226` (the warning that the flag is missing); `:228-229` (the KS-19 warning's citations of `press_vk`, which the lane deletes, become the plain path `src/platform/input.rs`) |
| `book/src/config/known-issues.md` | `:6`, `:8` ("as of ..."); `:78` (row 34); `:82` (row 38, with the wording below); `:171` (row 103) |
| `book/src/config/errors.md` | `:3` (facts line); `:272` (what `menu_mask_short` and `key_press_short` count) |
| `book/src/glossary.md` | `:6` (facts line); `:135` (the two counters); `:203` (Extended key: "never sets the second"); `:321` (`KEYEVENTF_UNICODE`: one pair per code unit); `:453` (Scan code: "sends `wScan: 0`") |
| `book/src/architecture.md` | `:6` (facts line, without its `252daef` sentence); `:30` (the `platform` row's file list gains `input.rs` and `message_loop.rs`, which the row omits today, its responsibility gains the input module, and its `src/platform/mod.rs:1-15` permalink becomes the range that covers the declarations after the lane, derived below, because `#L1-L15` shows the module doc and no declaration) (K2-M5); `:251` (step 16, carry-out); `:499-500` (`ToggleCapsLock`, `PressKey`/`Media`); `:506-507` (`Text`, `Paste`); `:523` (the whole "Input synthesis" section) |
| `book/src/build-and-run.md` | `:6` (facts line); `:147` (what the counters line reports) |
| `book/src/gaps.md` | `:285` (item 4: `press_vk` is gone and the builders have tests; a **Status** line, the page's own convention) |
| `book/src/audit.md` | `:680` only: KS-36's status line, with the wording below. The finding text at `:678-683`, the location links at `:681` and every other line of the page stay as they are (K1-M12) |
| `README.md` | `:87-94` (the module tree gains `input.rs`); `:157` (the mask shares the call with the first key action); `:379` (`PressKey`); `:383` (`Text`); `:625` (the `Text` step); `:980` (key output carries the scan code) |
| `src/config/default_config.ron` | `:109-111`, `:173-174` (the `Text` comments gain the Enter and Tab rule). No config value changes, and no line number moves (below) |
| `CHANGELOG.md` | `## [Unreleased]`, see below |

**The permalinks to re-pin, per file.** The numbers are permalink counts: occurrences of the literal `blob/f4c1fb6/<file>` in every Markdown file of the repository, which is what `rg --count-matches -F "blob/f4c1fb6/<file>" -g '*.md'` returns. They are not line counts: `rg -c` counts lines, and five files carry more than one link on a line - `src/core/windows_actions.rs` 31 links on 27 lines, `src/data/sequence.rs` 24 on 20, `src/hook/keyboard_hook_callback.rs` 46 on 38, `src/hook/main_thread.rs` 36 on 34, `src/hook/watchdog/mod.rs` 12 on 10. The table gives both, occurrences first, and C9's record is reconciled against the occurrence column. The previous revision's per-page column is gone: the rule is per file, because the lane moves lines in every file it edits (K1-I5, K1-M7).

| Source file the lane edits | Links at `f4c1fb6` (occurrences) | Lines they sit on | On pages the lane edits | On pages the lane does not edit |
|---|---|---|---|---|
| `src/platform/input.rs` (new) | 0 | 0 | 0 | 0 |
| `src/platform/mod.rs` | 1 | 1 | 1 | 0 |
| `src/core/windows_actions.rs` | 31 | 27 | 29 | 2 (`overview.md:21`) |
| `src/system/system_function.rs` | 5 | 5 | 5 | 0 |
| `src/data/sequence.rs` | 24 | 20 | 23 | 1 (`overview.md:22`) |
| `src/hook/keyboard_hook_callback.rs` | 46 | 38 | 43 | 3 (`roadmap.md:1044`, `:1045`; `overview.md:16`) |
| `src/hook/main_thread.rs` | 36 | 34 | 35 | 1 (`overview.md:26`) |
| `src/logging/mod.rs` | 6 | 6 | 5 | 1 (`overview.md:29`) |
| `src/hook/watchdog/mod.rs` | 12 | 10 | 11 | 1 (`overview.md:17`) |
| `src/bench.rs` | 2 | 2 | 1 | 1 (`roadmap.md:610`) |
| `src/engine/modifiers.rs` | 3 | 3 | 3 | 0 |
| `src/logging/counters.rs` | 3 | 3 | 3 | 0 |
| `README.md` | 3 | 3 | 1 | 2 (`config/README.md:5`, `triggers-conditions.md:132`) |
| `src/data/paste.rs`, `src/core/executor/paste.rs`, `src/core/executor/testing.rs`, `src/scan.rs` | 0 | 0 | 0 | 0 |
| `src/config/default_config.ron` | 12 | 12 | 5 | 7, none of which moves |
| **Total** | **184** | **164** | **165** | **19** |

**`src/config/default_config.ron` keeps its line numbers.** The two `Text` comment edits add no line, so no line number in the file moves: the 5 links on pages the lane edits are re-pinned with unchanged ranges, and the 7 on `book/src/overview.md`, `book/src/config/README.md`, `book/src/config/structure.md` and `book/src/config/triggers-conditions.md` need nothing. The check is `git diff --numstat -- src/config/default_config.ron`, which must show equal insertions and deletions. No cited range contains the edited lines: the ranges are `#L1-L13`, `#L124-L132`, `#L236-L246`, `#L278` and `#L318-L329`.

**`src/platform/mod.rs`'s cited range (K2-M5).** The file is 22 lines today: the module doc is `:1-14`, `:15` is blank and the seven `pub mod` lines are `:16-22`. The lane adds exactly one doc line and one `pub mod input;`, placed after `pub mod foreground;` (section 6), so the declarations afterwards are `clipboard` `:17`, `desktop` `:18`, `focus` `:19`, `foreground` `:20`, `input` `:21`, `message_loop` `:22`, `priority` `:23` and `timers` `:24`. `book/src/architecture.md:30` therefore cites `#L17-L24`, which covers every declaration and no blank line; the developer re-derives it from the file and records it in `impl.md`, as the rule requires. The row's prose list names all eight modules after the lane, `message_loop.rs` included.

The 165 links on pages the lane edits are re-pinned in C9. The 12 that move on pages the lane does not edit go to the Phase 3 book sync: `book/src/overview.md` 7 (`windows_actions.rs` 2, both at `:21`; `sequence.rs` 1 at `:22`; `keyboard_hook_callback.rs` 1 at `:16`; `main_thread.rs` 1 at `:26`; `logging/mod.rs` 1 at `:29`; `watchdog/mod.rs` 1 at `:17`), `book/src/roadmap.md` 3 (`keyboard_hook_callback.rs` 2 at `:1044` and `:1045`; `bench.rs` 1 at `:610`), `book/src/config/README.md` 1 (`README.md` at `:5`) and `book/src/config/triggers-conditions.md` 1 (`README.md` at `:132`). The other 7 links on pages the lane does not edit point into `src/config/default_config.ron`, whose line numbers do not move (below). `book/src/audit.md` carries none at `f4c1fb6`: its only link at that sha points into `src/engine/keys.rs` (`book/src/audit.md:409`), which the lane does not edit, and its other links are at `7cb3521` and `20af28d`.

**Known-issue rows, and the one audit status line (K1-M12).** Row 34 (`book/src/config/known-issues.md:78`) becomes **Fixed** and links the merge commit: the lane writes the branch name and the merge step replaces it, as lane 3 did. Row 38 (`:82`) and KS-36's status line (`book/src/audit.md:680`) carry the same wording, so that the two pages do not disagree between the merge and the book sync:

> **Partly fixed** (roadmap item 3.1): every synthesized key press carries its scan code and the extended-key flag; the app-level half - RDP, VM, games, AltGr - is not verified.

Row 103 (`:171`) keeps its UIPI half and loses its first clause, with the same link. The audit page changes on that one line only: the finding text at `:678-683`, the location links at `:681` and every other line stay as they are, which is what `CLAUDE.md` allows.

**CHANGELOG.** Under `## [Unreleased]`: **Changed** - every synthesized key press carries its scan code and the extended-key flag (roadmap item 3.1, KS-36, known issue 38); the menu mask key is sent in the same `SendInput` as the first key-injecting action of its decision (roadmap item 3.1, KS-12); `menu_mask_short` and `key_press_short` count a batch that was not inserted whole. **Fixed** - `Text` presses Enter for `\n`, `\r` and `\r\n` and Tab for `\t` (roadmap item 3.1, known issue 34). **No Breaking entry**: no config field, no key name and no default changes; the three behaviour changes repair declared defects. The one a user can notice is the `Text` newline, which in a messenger now sends the message instead of inserting U+000A.

**Handed to the Phase 3 book sync, with anchors.** `book/src/overview.md:6` (facts line), `:14-16`, `:21` (the Features rows and the "Implemented at" pin; both sentences stay true, the pin moves); `book/src/roadmap.md:709-719` (item 3.1's What, Files, Acceptance and Status, which part 1 does not finish), `:1002` (the Phase 1 follow-up "no test pins that the mask is sent before the actions of the same decision", which the order test of C5 closes, K1-M9) and `:1003` (the follow-up row "the menu mask key is sent with scan code 0 and no extended flag", which this lane closes as by design); the 12 permalinks at `f4c1fb6` into files whose lines the lane moves, listed above. `book/src/audit.md:680` is no longer handed over: C9 writes that status line itself. Swept and unchanged: `book/src/config/README.md:74` (the RON escapes are unchanged), `book/src/glossary.md:209` and `:305`, `book/src/config/keys.md:178` and `:187`, `book/src/config/actions.md:353` and `:356`, `book/src/config/known-issues.md:166` (row 98, lane B).

### D16: bench rows R21, R21v and R22, and the gates they join

**The row names are the phase plan's, not the scope's.** The scope names its new rows R19, R19v, R20, R20m and R21 (`phase-3/scope/3.1-input.md:266-273`, `:492-495`); two of those ids already exist - R19 is the unbound A with fifty bindings (`src/bench.rs:876`) and R20 is the engine's sequence start (`src/bench.rs:1979`) - and the phase plan's central allocation supersedes them (`phase-3/plan_draft.md:170`, `:223-231`):

| Row | What it times | Kind | Tree |
|---|---|---|---|
| R21 | the build half of `send_counted` for the masked `PressKey` batch, through `input::build_records`: `Batch::new()`, `push_mask()`, `push_press(VK_LEFT)`, the 16-slot buffer, the four `input_of` writes and the slice over them; no `SendInput` | evidence | HEAD only: the parent has no builder |
| R21v | one `MapVirtualKeyW(VK_LEFT, MAPVK_VK_TO_VSC_EX)` call, 1000 calls per sample, 2000 samples | probe | parent and HEAD, no gate |
| R22 | `carry_out` of `Decision { mask: true, fire: [PressKey(VK_LEFT)], .. }` through the recorder, 2000 samples | gate | parent and HEAD |

**R21v is the diagnostic row `CLAUDE.md:99` asks for.** The new bound is "a key action makes no Win32 call: a table index instead of `MapVirtualKeyW`". R21v measures the call the table replaces, on the parent tree, before the module exists. It is a read-only Win32 query: no injection, no hook, no registry write.

**Which table R21 reads (critic's question 1).** R21's setup calls `input::init_scan_table()` once before the samples, so the four `input_of` writes read the real table and the row measures the production build. A row that ran before any `MainThread::new()` (`src/bench.rs:1596`, `:1621`, `:1700`, `:1812`, `:2259`) would read `ScanTable::ZERO`, which is cheaper, and would understate the gate's second term.

**R22's gate.** `H R22 p50 <= P R22 p50 + H R21 p50`, the median of three runs' p50s on each tree, which is the scope's bound: "no more than today's `carry_out` with the mask, plus the build" (`3.1-input.md:494-495`).

**How R22 reaches `carry_out` (K2-I1).** `carry_out` is `pub(super) fn carry_out(hook: &KeyboardHook, decision: Decision) -> bool` (`src/hook/keyboard_hook_callback.rs:312`), and `pub(super)` makes it visible in `crate::hook` and its descendants only, while the bench is `crate::bench` (`src/lib.rs:16-17`). C1 therefore widens it to `pub(crate)` in the commit that adds R21v and R22: a one-word edit on one line, which moves no line number, adds no behaviour and changes no call site. Everything else R22 needs is reachable today - the module is `pub mod keyboard_hook_callback` (`src/hook/mod.rs:9`), the bench already imports it (`src/bench.rs:210`) and already builds a `KeyboardHook` (`:1597`), and `Decision` is a `pub struct` with `pub` fields (`src/engine/mod.rs:405-419`). **P** is `master` + C1 with that change in place, so P exists, it compiles, and R22's P is measured on the parent tree. Rejected: driving `keyboard_hook_callback` with a synthetic event, because the row would then time `decide_event` plus `carry_out` and the gate would no longer mean today's `carry_out` with the mask plus the build.

**How the rows are built, so that neither tree allocates inside a timed region.** The 2000 decisions are built before the samples and moved out of a `Vec` one by one; `samples` is created with `Vec::with_capacity`; the recorder and `FAST_ACTIONS_RUN` are drained after every sample, outside the timing, as R19b does (`src/bench.rs:888-898`). One asymmetry is declared in the row's text: on the parent, `carry_out` pushes the fast action into a thread-local `Vec` that the drain empties, so a parent sample contains one small allocation; on HEAD the ring write is a fixed-array store. The gate is therefore conservative in HEAD's favour, and the tester reports both numbers with the asymmetry.

**What the rows cannot show.** The saved syscall - one `SendInput` instead of two for a masked decision - is an unmeasured OS cost: the bench injects nothing (`src/bench.rs:614-625` builds its events itself). The cut states it as a saving and does not claim a number.

**The rows the lane must not move.** R1-R18 keep their rules: 2.2 D10 at `docs/ks-orch/p2-2.2-timers/cut.md:194` (R1-R3: p50 <= 1.25 x parent + 100 ns; R4: p50 <= 1.25 x parent + 0.5 us and p99 <= 1.5 x parent + 2 us; R5-R7 as written there), 2.3 D14 at `docs/ks-orch/p2-2.3-control-window/cut.md:405-414` (R9-R13), 2.4 at `docs/ks-orch/p2-2.4-watchdog/cut.md:356-370` with ruling L2 (R14 p50 <= R14c p50 + 300 ns, R15 and R16 evidence) and 2.5 D13 at `docs/ks-orch/p2-2.5-latency-trim/cut.md:842-854`. The R19 family gates on p99 <= 100 us, the median of three runs' p99, and a later lane compares its p50 with its parent by D10's R4 rule (`p3-3.5-budget-bench/cut.md:435`, `:488`). R27 and R27l are evidence (`src/bench.rs:113-120`); R28 keeps its own declared bound, p50 at most R27's p50 plus 1.0 us and at most 20 us (`src/bench.rs:126-128`), and is gated by it, not reported as evidence (K1-M2). Parent and HEAD, three runs each, counted apart and never as a pass.

**Which rows the lane touches, and why (K1-M2).** R4, R11, R12, R12m, R12m2, R19b, R19c, R19w, R27, R27l and R28 reach `carry_out`; the rest do not.

- R4 (`src/bench.rs:28-30`) is F13 bound to `DoNothing` plus the unbound A, down and up: its F13 half builds a `Batch` (64 bytes of strokes, two flag stores) and finds it empty, its A half returns at D10's early return and builds nothing.
- R11 (`src/bench.rs:51-52`) is a swallowed F13 bound to `DoNothing` with no mask held: it builds a `Batch` and finds it empty.
- R12, R12m and R12m2 (`src/bench.rs:53-61`) are the unbound A: D10's early return, so no batch, no record buffer and no recorder entry. These rows must not move, and the cut's earlier claim that R12 pays the batch initialisation was wrong.
- R19b, R19c and R19w pay a ring write where they paid a `FAST_ACTIONS_RUN` push, when their binding injects a key.
- R27, R27l and R28 fire a slow action: `Batch::new()` and one empty `send_counted`, then `hook.submit` as today.

Every one of those is a few nanoseconds against D10's R4 allowance of 0.5 us. R1-R3, R5-R10, R13-R18, R19e and R20 do not reach `carry_out` and are untouched. R19 is the unbound A and reaches `carry_out`'s early return like R12, so it builds nothing and is untouched as well.

**Where the rows live.** C1 adds R21v and R22 to `src/bench.rs`, and widens `carry_out` to `pub(crate)` (K2-I1), so that the parent tree P = `master` + C1 exists, compiles and has both rows; C8 adds R21, which needs the module and its `#[cfg(test)]` `build_records` wrapper (D3): the wrapper fills a local buffer through the same private function `send_counted` uses and returns the record count, so R21 times the build and nothing else. The developer runs the bench once per bench commit and records the numbers in the lane's `bench-dev-probe.md`; the tester runs the official set in its own worktrees.

**Revision 4 (review round 1 of the implementation): D17.** R21 and R22 are measured again on the HEAD that carries D17, because both timed regions build records through `input_of`; the rows, the gate formula and P are unchanged. See D17's cost paragraph.

### 3.1 Rejected alternatives

One row per decision, and more than one where a decision rejects several shapes. No rejected alternative is left open.

| # | Rejected | Why it is rejected |
|---|---|---|
| D1 | the module in `src/core/` or in `src/hook/` | `data::paste` and `core::executor` must call it, and `core::windows_actions` is already imported by the engine (`src/engine/mod.rs:274-276`); `core` is where the cycle would close and `hook` is the wrong layer for the executor's calls. `platform` is the only layer that imports no crate module outside its test modules today (`src/platform/mod.rs:16-22`). |
| D2 | a batch of `[INPUT; 16]` | 640 bytes against 64, and the test recorder would have to read the `INPUT` union instead of strokes. |
| D2 | a `Vec<Stroke>` on the hook path | a per-key-down allocation, which rule 1 of `CLAUDE.md` forbids. |
| D2 | a second `HeapBatch` container | two container types and two send paths to keep equal; the executor path takes a slice instead. |
| D2 | a `Stroke::Raw` variant now | no production code would construct it, so `-D warnings` rejects it without an `allow`, and feature 5 is not in Phase 3 (FU-I4). |
| D3 | keeping seven sentinel writers with a shared helper | the property stays a convention seven call sites must remember; one writer makes it structural and lets the scan of C3 assert a single count. |
| D3 | a `Vec<INPUT>` in `send_counted` | a heap allocation on the hook thread for every key action, which rule 1 of `CLAUDE.md` forbids; the executor's `send_strokes` keeps the heap buffer `spec.md:44-46` allows. |
| D3 | a fully initialised `[INPUT; BATCH_CAPACITY]` in `send_counted` | 640 bytes written per key action where a press needs 80, on the path the owner ranks first; the `MaybeUninit` prefix writes only the records that are sent. |
| D4 | one `unsafe` block around both Win32 calls | the invariants differ: `SendInput` reads our stack records, `MapVirtualKeyW` reads only the calling thread's keyboard layout. Rule 4 of `CLAUDE.md` wants one concrete invariant per block. |
| D5 | a third record list beside `MASKS_SENT` and `FAST_ACTIONS_RUN` | three lists to drain in every test and no single order to assert. |
| D5 | a `Mutex<Vec<Recorded>>` | a lock would sit on the hook path under test and inside bench row R22. |
| D5 | the recorder inside `mod tests` | `production_lines` stops at the tests module, so scan 1 would find `force_real_send` zero times and C4's scan would be red for a reason that has nothing to do with the injection site. |
| D6 | `MapVirtualKeyW` per record | a user32 call on the hook path for every key that is sent. |
| D6 | `get_or_init` in `table()` | 256 Win32 calls from whichever thread looks up first, which may be the hook thread. |
| D6 | a hand-written table of scan codes | the keyboard layout and the OS decide the value; `MapVirtualKeyW` is the documented source and needs no Cargo change (`Cargo.toml:41-47`). |
| D6 | a `ScanEntry` that stores the derived scan code and flag | the rule under test would move into the table build, and a test could not check it against whatever the machine returned (K1-I4). |
| D6 | a `[u16; 256]` table that truncates the raw value | Pause's documented `0xE11D45` would not fit, so C6's assertion for it could not be written and the correction rule would absorb the truncation as a machine disagreement; the table stores the raw value as `u32` (K2-M4). |
| D7 | a list of extended keys taken from the roadmap | Microsoft's page is longer than the roadmap's list and its scan table gives `0xE0` prefixes the roadmap does not name; a list goes stale, the high byte cannot. |
| D7 | `(raw >> 8) == 0xE0` unmasked | `MapVirtualKeyW` may return a 24-bit value for Pause, whose `raw >> 8` is `0xE11D`; the masked byte above the low one answers the same for every other key and is the form a test can check against whatever the machine returns. |
| D7 | deriving the flag from the high byte of a Unicode stroke | `KEYEVENTF_UNICODE` takes the character from `wScan` and requires `wVk == 0`, so a unit in `0xE000`-`0xE0FF` would go out as a different character plus an extended flag (K1-I1). |
| D8 | sending `\n`, `\r` and `\t` as code units | known issue 34 (`book/src/config/known-issues.md:78`): nothing that reacts to the key itself sees them. |
| D8 | `\r\n` as two Enters | a line break taken from a file with CRLF endings is two characters and would press Enter twice. |
| D8 | one `SendInput` per character | the batch exists to make one call for the whole text; per-character calls add a syscall per character on the executor path. |
| D9 | matching on `FastAction` inside `carry_out` | the callback would hold a second copy of the action list, and a new action would compile without its place being decided. |
| D9 | a `bool` field on `BindAction` | state to keep in step, where the house style is a decision every arm states (`src/core/windows_actions.rs:236-239`, `:281-285`, `:296-307`). |
| D9 | `VK_CAPITAL` inside the module | the module may not import `system` (D1); `SystemFunction::key` stays the one place that names it. |
| D10 | the mask in its own `SendInput` | that is today's shape and costs one syscall more on the hook path for every masked decision; scope A6 and F4 ask for one call. |
| D10 | a batch that spans two decisions | a key-down would wait for a later event that may never come, which is added latency and a stuck key. |
| D10 | a non-input action before the flush | its `PostMessageW` could be handled by the target before the keys that were decided before it. |
| D11 | new counters for the new meanings | a new slot, a new `SLOTS` value and a new log line, where the two names already carry the meaning. |
| D11 | dropping the two counters | they are the only signal that an injection was not inserted whole. |
| D11 | repairing a short hook-thread batch with a second `SendInput` | a second syscall in the one case where the first already failed, against scope A7 (`phase-3/scope/3.1-input.md:487`). |
| D12 | leaving the deleted pin's tokens unpinned | lane 3's lesson: a refactor can silently unpin a rule. |
| D12 | copying the lexical helpers into each scan | three more copies of the hole that FU-S1 asks to close. |
| D13 | keeping `the_paste_adds_no_injection_site` in `src/data/sequence.rs` | its expected counts (`src/data/sequence.rs:490-518`) are wrong the moment the module lands, and it would count tokens in files the module now owns. |
| D13 | deleting the ignored manual test with the builder | it is the only live check that the mask key reaches the input stream. |
| D14 | moving the three warnings into the module | the no-`log::` scan takes the module's whole non-test part with `None` (D12 item 2). |
| D14 | rewording the three warnings | a log line users grep for would change, and `book/src/config/errors.md:274` would move for nothing. |
| D14 | re-pointing the wrappers' callers | a wider diff in the executor, the paste desk and their tests for no behaviour. |
| D15 | re-pinning every permalink in the book | pages whose sentences do not change would get new shas and re-derived ranges for no reason, and `overview.md` and `roadmap.md` belong to the Phase 3 book sync. |
| D15 | spreading the prose over the code commits | every facts line names the lane's sha, which exists only at the end of the lane. |
| D15 | writing the merge commit's sha into the facts lines | the branch merges with `--no-ff`, so that sha does not exist when the docs commit is written. |
| D16 | the scope's row names R19, R19v, R20, R20m and R21 | R19 and R20 already exist (`src/bench.rs:876`, `:1979`); the phase plan's central allocation supersedes them (`phase-3/plan_draft.md:170`, `:223-231`). |
| D16 | one row that times the build and the send together | the gate's second term would not be measurable. |
| D16 | a row that calls the real `SendInput` | injection is forbidden for every agent and for the bench. |
| D16 | gating on R21v | the probe times a call HEAD no longer makes, so it can only be evidence. |
| D16 | R21 timing only the four `input_of` calls | the record buffer is part of the build `send_counted` does, and R22 runs through the recorder, which never builds records; without the buffer in R21 the gate's second term would miss it. |

**Revision 4 (review round 1 of the implementation).** The D7 row `a list of extended keys taken from the roadmap` is superseded by D17: the list is Microsoft's documented list, kept as membership only, and the reason the high byte alone is not enough is measured. The D6 rows and the other D7 rows stand.

## 4. Win32 API choices

| API | `windows` 0.62 path | Feature in `Cargo.toml` | Thread | On failure | Reference |
|---|---|---|---|---|---|
| `SendInput` | `windows::Win32::UI::Input::KeyboardAndMouse::SendInput` | `Win32_UI_Input_KeyboardAndMouse` (`:47`) | hook thread (mask and fast key actions), main thread (a timer that fires a key action), action executor (`Text`, `Key`, `Combo`, the `Paste` keystroke) | returns the number inserted; a short count is counted on the hook path (`menu_mask_short`, `key_press_short`) and warned on the executor | [SendInput](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-sendinput) |
| `MapVirtualKeyW` | same module | same | main thread, 256 calls once in `MainThread::new`; read-only in two tests | returns 0 when there is no translation; it cannot fail | [MapVirtualKeyW](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-mapvirtualkeyw) |
| `KEYEVENTF_EXTENDEDKEY`, `KEYEVENTF_KEYUP`, `KEYEVENTF_UNICODE`, `KEYBD_EVENT_FLAGS` | same module | same | - | constants | [KEYBDINPUT](https://learn.microsoft.com/en-us/windows/win32/api/winuser/ns-winuser-keybdinput), [About Keyboard Input](https://learn.microsoft.com/en-us/windows/win32/inputdev/about-keyboard-input) |
| `INPUT`, `INPUT_0`, `KEYBDINPUT`, `INPUT_KEYBOARD`, `VIRTUAL_KEY`, `VK_RETURN`, `VK_TAB`, `VK_CAPITAL` | same module | same | - | - | - |

**No new dependency and no new Cargo feature.** `MapVirtualKeyW` is in the feature the crate already enables (`Cargo.toml:41-47`). Nothing else changes: `GetAsyncKeyState`, `SetWaitableTimer` and `PostMessageW` are untouched, and this lane registers no hook and no raw input, so `hook::installer` is not involved. The Unicode arm of D3 needs no new constant: `KEYEVENTF_UNICODE` and `KEYEVENTF_KEYUP` are already named in the tree (`src/data/sequence.rs:174`, `:153`). The record buffer of D3 is `MaybeUninit<INPUT>`, which is `std` and not `windows`.

**Two item kinds are unverified.** The `windows` 0.62 item kind of `KEYEVENTF_EXTENDEDKEY` and of `MAPVK_VK_TO_VSC_EX` could not be read: docs.rs returned an error page for every URL tried. What is confirmed is the function, its module and its signature - `pub unsafe fn MapVirtualKeyW(ucode: u32, umaptype: MAP_VIRTUAL_KEY_TYPE) -> u32` - on [windows-docs-rs](https://microsoft.github.io/windows-docs-rs/doc/windows/Win32/UI/Input/KeyboardAndMouse/fn.MapVirtualKeyW.html), and the value 4 for `MAPVK_VK_TO_VSC_EX` on Microsoft's page. The developer's first compile is the proof; if the constant is not exported under that name, `MAP_VIRTUAL_KEY_TYPE(4)` is the same value. The module's own `unsafe` count is three (D4): the `SendInput` call, the `MapVirtualKeyW` call and the slice `records_prefix` builds.

## 5. Latency on the key path

`carry_out` runs for every decided event (`src/hook/keyboard_hook_callback.rs:451-458`), so the first question is what an ordinary key pays. It pays two compares: the early return of D10. Nothing on the hook path allocates, takes a lock, blocks, queries a process or names `log::`; `keyboard_hook_callback.rs` still names no `log::` outside its tests, and the new module names none at all.

| Event class | Today | After the lane | Net |
|---|---|---|---|
| an injected event (the daemon's own) | passes before `decide_event` (`:451`) | unchanged | 0 |
| no decision (`decide_event` returns `None`: remapping off, a refused `with_main`) | no `carry_out` | unchanged | 0 |
| an ordinary key: no mask, empty `fire` | `carry_out` returns `false` | the early return: two compares | 0 |
| a fast action that sends no key (`SwitchLanguage`, `SwitchLanguageBackward`, `PostMessage`, `DoNothing`) | `dispatch` runs it | `Batch::new()` (64 bytes of strokes, two flag stores), one `strokes()` call, an empty `send_counted` (one `is_empty` check, no record buffer), then the same action | the batch only |
| the mask alone (a swallowed event under Alt or Win, no action) | one `SendInput` of 2 records | the same call; the build is 2 `input_of` writes into the 16-slot buffer of `send_counted` and one slice over them; the other 14 slots are never written | 2 record builds, same syscall count |
| one key action (`PressKey`, `Media`, `ToggleCapsLock`), no mask | one `SendInput` of 2 records | the same call; the build is 2 record writes and one slice | 2 record builds, same syscall count |
| the mask and one key action | two `SendInput` calls | one call of 4 records; the build is 4 record writes and one slice | one syscall less, 4 record builds |
| a slow action (`Launch`, `OpenUrl`, `Text`, `Paste`, `Sequence`) | `hook.submit` | `Batch::new()`, an empty `send_counted` (no record buffer), then `hook.submit` | the batch only |
| an auto-repeat of a `PressKey` binding | one `SendInput` per repeat | the same per repeat, with the 2-record build | 2 record builds per repeat |
| a timer on the main thread that fires a key action | `carry_out` in the drain (`src/hook/main_thread.rs:843-848`) | the same path as the callback's | as above |
| start-up | - | 256 `MapVirtualKeyW` calls on the main thread, before `hook.install()` | once, off the key path |

**The record build is measured, not estimated (K1-I2).** This cut states no nanosecond figure for the build, because nothing was run: R21 times the build half of `send_counted` for the masked `PressKey` batch - the buffer, the four `input_of` writes and the slice - and R22's gate is `H R22 p50 <= P R22 p50 + H R21 p50` (D16). The one figure the cut does state is the buffer's size: 640 bytes of stack for 16 slots of a 40-byte `INPUT`, pinned by a `size_of` test and UNVERIFIED until it runs. The event classes that pay the build are the four that send - the mask alone, one key action, the mask with one key action, and an auto-repeat - and each pays exactly the records it sends, because nothing initialises the slots beyond them.

**The bound.** The remaining additions are a few nanoseconds against a callback whose measured p50 is about 5 us (`docs/ks-orch/p2-2.4-watchdog/cut.md:747`), and inside D10's R4 allowance of 0.5 us. The explicit bound for the action path is R22 (D16). The largest single change is the one the bench cannot see: a masked decision makes one `SendInput` instead of two. That is an OS cost the bench does not measure, because the bench injects nothing; the cut states it as a saving and claims no number for it.

**What would have cost more.** Looking the scan code up per press would put one `MapVirtualKeyW` call on the hook path; R21v measures that call, and the table removes it. Building `INPUT` records in the batch instead of strokes would make the no-action path initialise 640 bytes instead of 64 (D2). A `Vec<INPUT>` in `send_counted` would put a heap allocation on every key action, and a fully initialised `[INPUT; 16]` would write 640 bytes where a press needs 80 (D3).

## 6. Touch set

| File | Why | Commits |
|---|---|---|
| `src/platform/input.rs` (new) | the module: `Stroke`, `Batch`, `ScanTable`, `table`, `init_scan_table`, `input_of`, `fill_records`, `records_prefix`, `call_send_input`, `send_counted`, `send_strokes`, `send_press`, `send_mask` (C4 only, deleted in C5, K2-M2), `text_strokes`, `is_modifier`, `combo_events`, `unreleased_keys`, `ComboSent`, the `#[cfg(test)]` `build_records` (C8), the `cfg(test)` recorder, which sits before `mod tests`, and the moved tests | C3, C4, C5, C6, C7, C8 |
| `src/platform/mod.rs` | `pub mod input;` after `pub mod foreground;`, and exactly one new line in the module doc, so the declarations afterwards are `:17-24` (D15, K2-M5) | C3, C4 |
| `src/core/windows_actions.rs` | `FastAction::strokes`, the three key arms of `run`, `press_vk` deleted, the import of the module | C4 |
| `src/system/system_function.rs` | `SystemFunction::key`, `press_key` and `toggle_caps_lock` deleted, `execute`'s arm; its scan reads code (FU-S1) | C2, C4 |
| `src/data/sequence.rs` | the four wrappers and `send_or_warn`; the moved builders and the pin deleted; two tests moved | C4 |
| `src/data/paste.rs` | the `is_modifier` import at `:16` and its call at `:55` now come from the module | C4 |
| `src/core/executor/paste.rs` | the `ComboSent` imports at `:18` and `:86` and the `sequence::is_modifier` call at `:693` now come from the module; the `press_combo` and `release_unreleased` calls at `:166` and `:170` do not change, because D14 keeps those wrappers in `src/data/sequence.rs` (K1-M6) | C4 |
| `src/core/executor/testing.rs` | the `ComboSent` import at `:24` and the `sequence::unreleased_keys` call at `:414` in the test double | C4 |
| `src/hook/keyboard_hook_callback.rs` | `carry_out` widened from `pub(super)` to `pub(crate)` so the bench can time it (C1, K2-I1); `carry_out` batches (C5); the mask builder and `MASKS_SENT` deleted and three tests moved (C4); its scan reads code (C2) | C1, C2, C4, C5 |
| `src/hook/main_thread.rs` | `init_scan_table()` in `MainThread::new` | C6 |
| `src/logging/counters.rs` | the two doc comments of the counters | C5 |
| `src/logging/mod.rs` | the no-`log::` scan's three entries (C4); the shared `tests_start` and `fn_lines` (C2) | C2, C4 |
| `src/scan.rs` | `tests_start` and `fn_lines` for FU-S1, with their test | C2 |
| `src/engine/modifiers.rs` | the two-way modifier pin, in its tests | C4 |
| `src/hook/watchdog/mod.rs` | its scan reads code, not lines (FU-S1) | C2 |
| `src/bench.rs` | R21v and R22 (C1); R21 and the `cfg(test)` build helper (C8) | C1, C8 |
| `src/config/default_config.ron` | the two `Text` comments | C7 |
| `CHANGELOG.md` | the entries of D15 | C1, C4, C5, C6, C7, C8, C9 |
| `README.md` | the module tree, the mask sentence, four rows | C9 |
| `book/src/config/actions.md`, `keys.md`, `known-issues.md`, `errors.md`; `book/src/glossary.md`, `architecture.md`, `build-and-run.md`, `gaps.md`; `book/src/audit.md` (KS-36's status line only) | D15's table | C9 |

**Must not change.** `src/engine/mod.rs` and the rest of `src/engine/*` - no engine rule changes, and only `modifiers.rs`'s tests gain a pin. `src/core/constants.rs` - the sentinel and `MENU_MASK_VK` stay. `src/core/app.rs` - the table is built in `MainThread::new`, which `App::run` already calls before the hooks. `src/core/executor/mod.rs` and `runs.rs` - the `Text` action still calls `sequence::type_text`. `src/hook/installer.rs`, `keyboard_hook.rs`, `health.rs` - no hook or raw-input registration and no health change. `src/logging/writer.rs` - FU-W1 belongs to the next lane that touches it. `src/config/schema.rs`, `loader.rs`, `parsing.rs`, `src/data/vk_name.rs`, `key_combination.rs`, `trigger.rs`, `condition.rs` - no config change. `src/platform/clipboard.rs`, `foreground.rs`, `desktop.rs`, `focus.rs`, `message_loop.rs`, `priority.rs`, `timers.rs`. `Cargo.toml`, `Cargo.lock`, `build.rs`, `app.manifest`, `tests/ipc_roundtrip.rs` - no dependency, no feature, no manifest change, no IPC change. `book/src/overview.md`, `book/src/roadmap.md`, `book/src/config/README.md` - the phase book sync. `book/src/audit.md` - every line but KS-36's status line at `:680`, which C9 writes (D15, K1-M12); its permalinks into `src` stay at their own shas.

## 7. Commits, in order

Nine commits on `fix/input-module`, cut from `master`. One coherent item each, the subject `<Area>: <what>`, every message ending with a blank line and `Co-Authored-By: Claude <model> 5.5 <noreply@anthropic.com>` naming `Opus`. No amend, no force, no reset. The working copy is CRLF: restore CRLF before every commit and say so in `impl.md`. The gate is `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings` and `cargo test --locked`, green at every commit.

### C1: `Bench: rows R21v and R22, the probe and the carry-out row`

- **Red-first:** none is available. The bench is `#[ignore = "bench: ..."]` and is counted apart, never as a pass (`CLAUDE.md:93`). The commit's proof is the three gates plus one bench run.
- **Files:** `src/bench.rs`, `src/hook/keyboard_hook_callback.rs` (one word), `CHANGELOG.md`.
- **What:** R21v and R22 as D16 defines them, with their lines in the row doc at the top of `src/bench.rs`; `carry_out` widened from `pub(super)` to `pub(crate)`, so that `crate::bench` can call it and R22 compiles (K2-I1); and a `CHANGELOG.md` **Added** entry naming both rows and roadmap item 3.1.
- **Invariant:** the only product change is that visibility. `git diff master..C1 -- src/hook/keyboard_hook_callback.rs` shows one line, `pub(super)` replaced by `pub(crate)`, no other line of the file changed and no line number moved; `git diff --stat master..C1 -- src` lists `src/bench.rs` and `src/hook/keyboard_hook_callback.rs` and nothing else. No behaviour, no signature and no call site changes, so the parent tree differs from P only in bench code and in that visibility.
- **Verification:** the three gates; the developer runs the bench once on this commit and records R21v and R22 in the lane's `bench-dev-probe.md`. This tree, `master` + C1, is **P** for every later comparison, and R22's P is measured on it.

### C2: `Scan: the three line-based scans read code, not lines (FU-S1)`

- **Red-first:** a new test in the tests module of `src/scan.rs` (`:270-272`, which has `use super::*;`), `fn_lines_and_production_lines_read_code_not_lines`. It feeds one text whose function body holds a string containing `{`, a comment containing `}`, and a comment that mentions `mod tests {` before the real tests module, and asserts the range `fn_lines` returns and the slice `production_lines` returns.
- **Predicted red on the parent:** the test does not compile - `error[E0425]: cannot find function `fn_lines` in this scope` and `error[E0425]: cannot find function `tests_start` in this scope`, one diagnostic each, because `src/scan.rs` has neither on the parent (`src/logging/mod.rs:287` and `:298` hold the only copies).
- **Files:** `src/scan.rs`, `src/logging/mod.rs`, `src/hook/keyboard_hook_callback.rs`, `src/system/system_function.rs`, `src/hook/watchdog/mod.rs`.
- **What:** D12 item 3. `tests_start` and `fn_lines` move into `src/scan.rs` as `pub(crate) fn tests_start(lines: &[&str]) -> usize` and `pub(crate) fn fn_lines(text: &str, signature: &str) -> RangeInclusive<usize>`; `logging`'s no-`log::` scan calls the shared pair; the three scans drop `non_test_lines`, `function_text` and their own `fn_lines` and read `code_lines` and `production_lines`. The watchdog's two scans are rewritten to range checks, and the shared helper keeps `logging`'s single panic message (K1-M8): `no_key_data_leaves_the_raw_input_read` replaces `allowed.contains(line)` (`src/hook/watchdog/mod.rs:2924`) with a range test over the numbers of `production_lines`, and `the_buffered_read_answers_through_the_method_that_clears_its_buffer` counts `.take(` and `count_raw_keys(` inside the range instead of filtering a `Vec<&str>`. A third watchdog test is migrated in the same commit, `the_watchdog_injects_no_input` (`src/hook/watchdog/mod.rs:2849-2904`): it keeps its five assembled tokens and its four whole files, reads `production_lines` for those four, takes the shared `fn_lines` range for its four signatures in `src/hook/keyboard_hook.rs` and `src/hook/main_thread.rs` and indexes `code_lines` with it, and stops collecting a `Vec<(String, Vec<String>)>` of lines (K2-M3).
- **Pins:** every assertion of the three scans and of the no-`log::` scan stays; the three watchdog scans keep their assertions and lose only their two local panic messages, which the shared one replaces; the new test pins the lexical behaviour the three scans now rely on. A renamed function still fails a scan loudly: the shared `fn_lines` panics with `no complete function `{signature}` before the tests module`.
- **Verification:** the three gates. The three scans keep their names and their assertions, so a green suite shows that reading code instead of lines changed no verdict on this tree.

### C3: `Input: the scan that pins one injection site (red)`

- **Red-first:** `the_input_module_is_the_only_injection_site`, in a new `src/platform/input.rs` that holds nothing but its tests module, with `pub mod input;` added to `src/platform/mod.rs`.
- **Predicted red on the parent**, the whole report the test prints:

```text
SendInput(: found [("src/core/windows_actions.rs", 1), ("src/data/sequence.rs", 3), ("src/hook/keyboard_hook_callback.rs", 1), ("src/system/system_function.rs", 1)], expected [("src/platform/input.rs", 1)]
KEYBDINPUT {: found [("src/core/windows_actions.rs", 2), ("src/data/sequence.rs", 2), ("src/hook/keyboard_hook_callback.rs", 1), ("src/system/system_function.rs", 2)], expected [("src/platform/input.rs", 1)]
injected_sentinel(): found [("src/core/constants.rs", 2), ("src/core/windows_actions.rs", 2), ("src/data/sequence.rs", 2), ("src/hook/keyboard_hook_callback.rs", 1), ("src/system/system_function.rs", 2)], expected [("src/core/constants.rs", 2), ("src/platform/input.rs", 1)]
MapVirtualKeyW(: found [], expected [("src/platform/input.rs", 1)]
force_real_send: found [], expected [("src/platform/input.rs", 1)]
```

  The counts are today's, read from the pin this test replaces (`src/data/sequence.rs:490-518`). `MapVirtualKeyW(` is empty because `src/bench.rs`, which C1 gave the R21v row, is skipped by the scan.
- **Files:** `src/platform/input.rs` (new, tests only), `src/platform/mod.rs`.
- **What:** the test of D12 item 1 with the new expected table, and the import-set assertion of D1, which passes vacuously while the module has no production line.
- **Gate:** `cargo test --locked` fails with exactly that report; `cargo fmt --check` and clippy are green. The module has no production item yet, so nothing else can break.

### C4: `Input: one module builds and sends every key record`

- **Red-first:** C3's scan. This commit makes it green; the scan's report is the red.
- **Files:** `src/platform/input.rs`, `src/platform/mod.rs`, `src/core/windows_actions.rs`, `src/system/system_function.rs`, `src/data/sequence.rs`, `src/data/paste.rs`, `src/core/executor/paste.rs`, `src/core/executor/testing.rs`, `src/hook/keyboard_hook_callback.rs`, `src/engine/modifiers.rs`, `src/logging/mod.rs`, `CHANGELOG.md`.
- **What:** D1 to D5, D9 and D14. `ScanTable` exists with `ZERO` and `lookup`, `table()` returns `&ZERO_TABLE`, and `input_of` reads the table, so every record still carries `wScan = 0` and no extended flag: byte for byte what the four builders write today. Both arms of `input_of` are in place, the Unicode one included (D3, K1-I1). `send_counted` fills its fixed 16-slot `MaybeUninit<INPUT>` buffer and hands the slice to `call_send_input`; `build_records` is the `#[cfg(test)]` wrapper the bench times (D3, D16). The mask and the key actions still go out in separate calls, through `send_mask` and `send_press` (D9, K2-M2). The `#[cfg(test)]` recorder sits before `mod tests`, and the seam reads its flag through `real_send_requested()` (D5, K1-M4). The two sequence tests, the two mask tests and the ignored manual test move here; the manual test builds its own mask batch, so `send_mask` has no second caller (D9).
- **Arrives green, and why:** the module's own unit tests and the engine-side modifier pin of D12 item 4. The pin cannot be red: it names `platform::input::is_modifier`, which does not exist before this commit. What it pins is the two-way agreement, so that a future change to either list fails.
- **Pins:** C3's scan; the record tests of D2, D3 and D5; the capacity test; the three moved tests; the pin that the three warning texts are unchanged (D14); the Unicode record test of K1-I1; the `size_of` pins of D3; `send_press_records_one_key_press`, the test caller that keeps `send_press` alive under `cfg(test)` (K1-M5); and `src/platform/input.rs` in the file list of `the_gesture_path_starts_no_thread` (K1-M3).
- **Showing that the Unicode pin bites (K1-I1):** with a temporary local edit that derives `KEYEVENTF_EXTENDEDKEY` from the high byte of `wScan` for a `Stroke::Unicode`, the test fails with `the U+E000 record carries KEYEVENTF_EXTENDEDKEY`. The edit is reverted and never committed; the test itself is green in the commit, and the failing output is recorded in `impl.md` so that the reviewer can see that the pin bites.
- **CHANGELOG:** **Changed** - one module builds and sends every key record, and `SendInput(` occurs on one line of `src` outside tests (roadmap item 3.1, KS-36).
- **Verification:** the three gates, the scan green, and the moved ignored test listed under Manual checks, never run.

### C5: `Input: the mask joins the first key batch of its decision`

- **Red-first:** `carry_out` of `Decision { mask: true, fire: [PressKey(VK_LEFT)], .. }` records exactly one `Batch` whose strokes are `[E8 down, E8 up, Left down, Left up]`.
- **Predicted red after C4:** `recorded: [Batch { len: 2, .. }, Batch { len: 2, .. }], expected one Batch with [E8 down, E8 up, Left down, Left up]` - two batches, because C4 still sends the mask and the key in separate calls.
- **Files:** `src/hook/keyboard_hook_callback.rs`, `src/platform/input.rs` (`send_mask` deleted, D9), `src/logging/counters.rs`, `CHANGELOG.md`.
- **What:** D10 and D11: the batch, the early return, the `NotInput` and `Queued` entries of the recorder, `send_counted` emptying the batch and clearing both kind flags after a send (K1-M1), and the two counters' doc comments.
- **Pins:** the order test of scope A6; the overflow test; the empty-batch test; the counter test of A7, including the two-batch case of D11 (K1-M1); the mask test that `mask: false` records nothing. The three existing `carry_out` tests stay green unchanged - `carry_out_queues_the_slow_actions_in_order_and_runs_none_here`, `carry_out_queues_a_text_and_types_nothing_on_the_firing_thread` and `carry_out_queues_a_paste_and_sends_nothing_on_the_firing_thread` (`src/hook/keyboard_hook_callback.rs:1145`, `:1182`, `:1210`).
- **CHANGELOG:** **Changed** - the menu mask key is sent in the same `SendInput` as the first key-injecting action of its decision (roadmap item 3.1, KS-12); `menu_mask_short` and `key_press_short` count a batch that was not inserted whole.
- **Verification:** the three gates; the bench row R22 on this commit is the developer's probe for the gate of D16, recorded in `bench-dev-probe.md`.

### C6: `Input: every key record carries its scan code and the extended flag`

- **Red-first:** a test in the tests module of `src/hook/main_thread.rs`: it calls `let _ = MainThread::new();` - the result does not matter, because `init_scan_table()` runs before the `installed` check (D6, K1-M11) - then reads three records through `input::input_of(stroke, input::table())`: `VK_LEFT` down and up and `VK_RCONTROL` down, and asserts `wScan == 0x4B` with `KEYEVENTF_EXTENDEDKEY` on the Left strokes, `wScan == 0x1D` with the flag on RCtrl, and `wScan == 0` with no flag for `MENU_MASK_VK`. A second test in the module's own tests calls `from_map_virtual_key()` and asserts the documented values of D7 (A3).
- **Predicted red after C5:** `the Left key-down's wScan is 0, expected 0x4B`. In C5 `table()` returns `&ZERO_TABLE` and `MainThread::new` fills nothing, so every record still carries `wScan = 0`. The test compiles after C5, because `table()` exists since C4: that is why this red is an assertion and not a compile error (K1-M11).
- **Files:** `src/platform/input.rs`, `src/hook/main_thread.rs`, `CHANGELOG.md`.
- **What:** D6 and D7's source: `ScanTable::from_map_virtual_key()` - the only `MapVirtualKeyW` call in the crate - the `OnceLock<ScanTable>`, `init_scan_table()`, `table()`'s new body, and the call in `MainThread::new` before the `installed` check (`src/hook/main_thread.rs:718-730`). The derivation of the flag in `input_of` is already there since C4; this commit only gives it a table.
- **Pins:** the read-only tests of D7 (A3), which call `from_map_virtual_key()` and assert the rule against what the table returned plus the documented values, the keys that never carry the flag, and Pause; the mask's `wScan == 0` (A4); the test that `table()` equals `from_map_virtual_key()` after `init_scan_table()`; the test that `lookup` returns 0 for a code above `0xFF`; C3's scan, whose `MapVirtualKeyW(` count of 1 is what pins that no second call site exists - `table()` uses `get()`, never `get_or_init`.
- **CHANGELOG:** **Changed** - every synthesized key press carries its scan code and the extended-key flag (roadmap item 3.1, KS-36, known issue 38).
- **Verification:** the three gates. No test may be left red at the end of this commit. If a documented value differs on the machine, the developer corrects that key's expected value to the measured one before committing, records the key, both values and the layout in `impl.md` as a declared cut deviation, and opens FU-I5 when the measured value changes what the lane sends (D7, K1-I4). The scan-code values are UNVERIFIED until these tests run: nothing in this cut was executed.

### C7: `Input: Text presses Enter and Tab`

- **Red-first:** a test that `type_text("a\nb")` records one batch of six strokes: `Unicode a` down and up, `Key VK_RETURN` down and up, `Unicode b` down and up.
- **Predicted red after C6:** `stroke 2 is Unicode { unit: 10 }, expected Key { vk: VK_RETURN, up: false }` - today the text goes out as U+000A, U+0009 and U+000D characters (`book/src/config/known-issues.md:78`).
- **Files:** `src/platform/input.rs` (`text_strokes`), `src/data/sequence.rs` (`type_text` calls it), `src/config/default_config.ron` (the two `Text` comments at `:109-111` and `:173-174`), `CHANGELOG.md`.
- **What:** D8.
- **Pins:** the table of D8 - `\n`, `\r`, `\r\n` as one Enter each, `\t` as Tab, a surrogate pair as two Unicode units; the one-call rule, checked on the recorder: one `Batch` entry for the whole text; an empty text records nothing; the three warning texts unchanged; `text_strokes("a\u{E000}b")` and the record of its U+E000 stroke, which carries no extended flag (K1-I1); and the long-text acceptance of `spec.md:75-76` (K1-I3): a text of 2,000 `a` characters records exactly one `Recorded::Batch` with `len == 4000`, `truncated == true`, `sent == 4000` and no dropped ring entry, once through `sequence::type_text` and once through `Win32Runner::action(&BindAction::Text(..))`.
- **Verification:** the three gates; manual check M3; and `git diff --numstat -- src/config/default_config.ron`, which must show equal insertions and deletions, because the two comment edits add no line and D15 relies on that for the file's permalinks.
- **CHANGELOG:** **Fixed** - `Text` presses Enter for `\n`, `\r` and `\r\n` and Tab for `\t` (roadmap item 3.1, known issue 34).

### C8: `Bench: row R21, the build of the masked batch`

- **Red-first:** none is available; the bench is ignored and counted apart (`CLAUDE.md:93`).
- **Files:** `src/bench.rs`, `CHANGELOG.md`.
- **What:** R21 as D16 defines it, through `input::build_records`, which fills through `input::fill_records`, `input::input_of` and `input::table()` (D3, D16); its setup calls `input::init_scan_table()` once before the samples, so the row reads the real table; its line in the row doc; a `CHANGELOG.md` **Added** entry.
- **Verification:** the three gates; the developer runs the bench on this commit and records R21, R21v and R22 in `bench-dev-probe.md`. The tester runs the official set: three runs on P = `master` + C1 and three on H = the lane HEAD, in its own worktrees.

### C9: `Docs: item 3.1 part 1 in the book, the README and the permalinks`

- **Red-first:** none; a docs commit has no test.
- **Files:** `book/src/config/actions.md`, `book/src/config/keys.md`, `book/src/config/known-issues.md`, `book/src/config/errors.md`, `book/src/glossary.md`, `book/src/architecture.md`, `book/src/build-and-run.md`, `book/src/gaps.md`, `book/src/audit.md` (the KS-36 status line only), `README.md`.
- **What:** D15's table, sentence by sentence, including `architecture.md:30`'s file list, `actions.md:441` and `keys.md:223`; the 165 permalinks of D15's per-file table re-pinned to the sha of C8, taken as `git rev-parse HEAD` at the start of this commit, each range re-derived from the new file; the facts lines of the eight pages; the two known-issue rows and KS-36's status line, with the branch name, which the merge step replaces with the merge commit.
- **Invariant:** this commit moves no source line, so every re-pinned range is also the merge commit's range. The developer records, per source file, how many links were re-pinned, counted as occurrences with `rg --count-matches -F "blob/f4c1fb6/<file>"` before the commit and again after it, and prints the lines of each re-pinned range once, in `impl.md`; the record must reconcile with D15's occurrence column, 165 links on the pages this commit edits. A range that did not move comes out identical and is recorded as such.
- **Verification:** `mdbook build book -d <orch>/p3-3.1-input-module/book` builds the book outside the repository; the validation harness of `book/src/methodology.md#validation-harness` runs over the published RON examples of the pages this commit edited, its output read with `2>&1`; `git diff` shows no removed `-### ` heading and no removed `-<a id=` anchor on any edited page; the three gates.

## 8. Acceptance mapping

| Line | Where it is written | Test or manual check |
|---|---|---|
| Roadmap 3.1: "`rg "SendInput(" src` finds one place" | `book/src/roadmap.md:717` | the scan of C3, green from C4 (D12 item 1) |
| Roadmap 3.1: "`(Left, [LAlt])` builds LAlt up, Left down (extended), Left up (extended), LAlt down, E8 down, E8 up" | `book/src/roadmap.md:717` | **not this lane.** The held set, the release and the restore belong to `p3-3.1-held-modifiers`; this lane delivers the other half, `[E8 down, E8 up, Left down, Left up]` in one batch (C5) |
| Roadmap 3.1: "`Alt+J -> PressKey("Left")` moves the cursor in Notepad" | `book/src/roadmap.md:717` | manual check M2 |
| Scope A1: one `SendInput(` line, `KEYBDINPUT {` only in the module, the sentinel only in `constants.rs` and the module | `phase-3/scope/3.1-input.md:470-471` | the scan of C3 (D12 item 1) |
| Scope A2: `PressKey(Left)` builds `[Left down, Left up]`, `wScan` 0x4B, the flag on both, `KEYEVENTF_KEYUP` on the second, `time` 0, the sentinel on both | `:472-473` | the record test of C6 and the mask test of C4 |
| Scope A3: the flag is set for the extended keys, never for the others, Pause has none, NumLock and the media keys pinned as measured | `:474-479` | the read-only tests of C6 (D7): the rule against whatever the table returned, plus the documented values under D7's correction rule (K1-I4) |
| Scope A4: the mask is 0xE8 down then up, scan 0, no flag, the sentinel | `:480-481` | the moved test of C4, and the mask record of C6's test |
| Scope A5: `Text("a\nb\tc\r\nd")` builds unicode `a`, Enter, unicode `b`, Tab, unicode `c`, Enter, unicode `d` | `:482-483` | the `text_strokes` test of C7 (D8) |
| Spec: a 2,000-character `Text`, through the action's entry and as the step, records one batch of 4,000 records and one `SendInput` through the recorder | `spec.md:75-76` | the long-text test of C7 (D8, K1-I3): one `Recorded::Batch` with `len == 4000`, `truncated == true`, `sent == 4000`, through `sequence::type_text` and through `Win32Runner::action` |
| K1-I1: a `Text` unit in `0xE000`-`0xE0FF` carries no extended flag | `critique.md` K1-I1 | the Unicode record test of C4 and the `text_strokes` test of C7 |
| Scope A6: `carry_out` of a masked decision with `PressKey(Left)`, `PostMessage(WM_NULL)`, `PressKey(Home)` records the mask and Left in one batch, then the post, then Home | `:484-486` | the order test of C5 (D10) |
| Scope A7: a short count bumps its counter once, through the seam | `:487` | the counter test of C5 (D11) |
| Scope A8: no heap allocation on the hook path | `:488-489` | the `size_of` test of D2, the construction of R22 (D16) and the review item "the batch is a fixed array" |
| Scope A9: R1-R18 keep their rules on parent and HEAD, three runs each; the new rows | `:490-495` | the tester's bench run (D16) |
| Scope A10: the owner checks - RDP and VM, AltGr, `Text("a\nb")`, the mask test by hand | `:496-501` | manual checks M1 to M4 |
| FU-S1: three scans off the line-based helper | `phase-3/follow-ups.md:9` | C2, with the test of `src/scan.rs` |
| FU-W1: `src/logging/writer.rs` still describes the old warning rule | `phase-3/follow-ups.md:8` | **not this lane**; the file stays untouched (section 6) |
| Owner decision: no key may ever stick | `CLAUDE.md` | the press is never split between two calls (D2, D10); a short hook-thread batch is counted, and the residual is FU-I1 |
| Owner decision: the lowest key-to-action latency | `CLAUDE.md` | section 5, R22's gate, and one syscall less for a masked decision |
| Owner decision: every synthesized event carries the sentinel | `CLAUDE.md` rule 3 | the one writer of D3, the scan of C3, and the record tests |

## 9. Manual checks (human only)

No agent runs any of these. They need a live daemon, injected input or the owner's machine; the ignored test is listed, never run.

| # | Check | How |
|---|---|---|
| M1 | The menu mask key still reaches the input stream after the move | the ignored test `the_menu_mask_key_is_inserted_into_the_input_stream` in `src/platform/input.rs`, run by hand with `--ignored` while Notepad has the focus: it must report 2 of 2 records, nothing is typed and no menu opens |
| M2 | The roadmap's own line | `Alt+J` bound to `PressKey("Left")`: the cursor moves in Notepad, and no menu bar appears when Alt goes up |
| M3 | The `Text` fix | `Text("a\nb")` gives two lines in Notepad; `Text("a\tb")` moves the focus in a form; a text with `\r\n` gives one line break and not two; a messenger now sends on `\n` |
| M4 | KS-36's app-level half, which no unit test can settle | `PressKey("Up")` in a Remote Desktop or Hyper-V window with NumLock on moves up; `PressKey("RAlt")` acts as AltGr on a `KLLF_ALTGR` layout |
| M5 | The two counters after a minute of ordinary use | read the next `[WARN] counters since the last report:` line in `daemon.log`: `menu_mask_short=0 key_press_short=0`, with the new meaning of D11 |
| M6 | The real hook's latency | hold `Alt+J` (bound to `PressKey("Left")`) for 2 s and read `longest_callback_us` of the next counters line, before and after the lane |
| M7 | The `0xE1` residual (FU-I3) | `PressKey("Pause")` into a program that shows scan codes, and report what it receives. The expected wrong answer is `wVk = VK_PAUSE` with `wScan = 0x45`, which is NumLock's scan code, and no extended flag; if the machine returns a different `raw` for `VK_PAUSE`, the developer records it in `impl.md` and the check compares against the low byte of that value (K1-M10) |
| M8 | The layout residual (FU-I2) | switch the keyboard layout while the daemon runs, then `PressKey` a letter into a program that shows scan codes, and report what it receives |

The latency bench is counted apart and never as a pass: the tester's three runs on P and on H, with the rules of D16.

## 10. Risks and edge cases

Each row is a way this lane can go wrong, what the cut does about it, and what pins it. Nothing in this cut was executed: no scan code, no latency figure and no injection is measured here.

| # | Risk | What the cut does | Pin or check |
|---|---|---|---|
| R-1 | a press is split between two `SendInput` calls when the batch overflows | `push_press` returns `false` and adds nothing, and `carry_out` sends the batch and pushes again, so a key-down and its key-up are always in the same call (D2, D10) | the overflow test of C5, which finds the press whole in the second batch |
| R-2 | a hook-thread batch cut short leaves a key-down inserted without its key-up, and batching adds the mask key to that exposure | counted, not repaired, as scope A7 asks (D11); the executor's combo path already repairs its own short batch (`src/data/sequence.rs:253-270`) and the hook path does not | the counter test of C5 through `force_sent(Some(1))`; M5; the residual is FU-I1 |
| R-3 | a lookup happens before `init_scan_table()` | `table()` uses `get()` and falls back to `ScanTable::ZERO`, so the stroke goes out with `wScan = 0` and no flag, which is today's behaviour, and no path can reach `MapVirtualKeyW` from the hook thread (D6) | the test that a batch built with `ScanTable::ZERO` has `wScan == 0`; the review item "no path reaches `MapVirtualKeyW` from the hook thread" |
| R-4 | a keyboard layout switched while the daemon runs leaves the table stale | declared residual, not repaired here; `MapVirtualKeyW` translates with the calling thread's layout (D6) | M8; FU-I2 |
| R-5 | `PressKey("Pause")` cannot be reproduced in one record | Microsoft's page gives Pause as `0xE11D45 0xE046 0x0045`, which one `KEYBDINPUT` cannot carry, so the low byte goes out with no flag (D7). The low byte is `0x45`, which is NumLock's scan code (Microsoft's `0x0045`), so a program that reads scan codes can take the press for NumLock; that is a declared residual (FU-I3) and a manual check, not a defect of the builder (K1-M10) | the read-only table test of C6 pins "Pause has no flag"; M7 compares against `0x45`, or against the low byte of whatever `raw` the machine returns for `VK_PAUSE`; FU-I3 |
| R-6 | the mask key 0xE8 has no translation, so `MapVirtualKeyW` returns 0 | `wScan = 0`, `time = 0` and no extended flag, which is what `menu_mask_inputs` writes today (`src/hook/keyboard_hook_callback.rs:360-374`) | the mask record test of C4 (D13) and the record test of C6 |
| R-7 | a virtual key above `0xFF` reaches `lookup` | decided here: `lookup` returns `0`, the entry of `ScanTable::ZERO`, because the table has 256 `u32` entries (D6); an out-of-range code degrades to today's `wScan = 0` instead of panicking on the hook path | a C6 test pins that a code above `0xFF` looks up as zero |
| R-8 | the recorder ring holds 8 entries and drops the rest | `recorded()` returns how many entries were dropped, and every order test drains and asserts zero drops (D5) | the order test of C5 |
| R-9 | `carry_out` no longer calls `FastAction::run` for the three key actions | their identity moves into their strokes; `FAST_ACTIONS_RUN` keeps the rest, and the two existing assertions on `fast_actions_run()` expect only `DoNothing` (`src/hook/keyboard_hook_callback.rs:1199-1203`, `:1229-1233`) | the all-variants test of D9; the bench drain at `src/bench.rs:896` still compiles |
| R-10 | a future `log::` line anywhere in `src/platform/input.rs` fails the gate | intended: the no-`log::` scan takes the module's whole non-test part with `None`, and the executor's three warnings stay in `src/data/sequence.rs` (D12 item 2, D14) | scan 2 of D12 |
| R-11 | the `Text` change is visible to users: a messenger now sends on `\n` instead of inserting U+000A | declared in `CHANGELOG.md` under **Fixed**, in `README.md` and in the `Text` comments of `src/config/default_config.ron` (D15) | the `text_strokes` test of C7; M3 |
| R-12 | the read-only table test is a normal test and its expected values are unverified | decided here: it stays in the suite, because `MapVirtualKeyW` is a read-only query of the calling thread's layout and injects nothing, which the safety rules of `CLAUDE.md` permit ("reads are fine"). It asserts two things per key: the rule of D7 against whatever the table returned, and the documented value. When a documented value differs, D7's correction rule applies: the expected value is corrected to the measured one before C6 is committed, the key, both values and the layout go into `impl.md` as a declared cut deviation, and a value that changes what the lane sends becomes FU-I5. Rejected: `#[ignore]` on the test, which would leave KS-36's builder half unverified by the pipeline; an assertion of the machine's own value, which pins nothing; and a red test at the end of C6, which the quality gate forbids (K1-I4) | the read-only tests of C6; M7 and M8 cover what no test can |
| R-13 | the saved syscall of a masked decision is unmeasured | stated as a saving with no number, because the bench injects nothing (`src/bench.rs:614-625`) | none; D16 says so in the row's text |
| R-14 | the record buffer's slice is the module's third `unsafe` block | decided in D3 and D4: `send_counted` writes only the records it sends into a `[MaybeUninit<INPUT>; BATCH_CAPACITY]` and builds the slice over that prefix. Rejected: a `Vec<INPUT>`, which allocates on the hook path, and a fully initialised `[INPUT; 16]`, which writes 640 bytes where a press needs 80 | the `size_of` pins of D3; the test that a two-stroke batch hands `call_send_input` exactly two records; R21 times the build |
| R-15 | a future test-only item placed before `mod tests` holds one of scan 1's five tokens | intended: `production_lines` counts it, so the scan's expected table fails and the developer must decide where the item belongs. That is why D5 puts the recorder before `mod tests` and reads the flag through `real_send_requested()` (K1-M4) | scan 1 of D12 |
| R-16 | 12 permalinks at `f4c1fb6` into files whose lines the lane moves sit on pages the lane does not edit | they are not touched by this lane; D15 hands them to the Phase 3 book sync with their per-file counts and their lines. Rejected: editing `overview.md`, `roadmap.md`, `config/README.md` and `triggers-conditions.md` here, which is the sync's scope | D15's hand-off; the sync's own check |
| R-17 | the two `Text` comment edits in `src/config/default_config.ron` cannot fit in the existing lines | then the file's line numbers would move and 7 permalinks on pages the lane does not edit would go stale. The developer stops and reports it in `impl.md` rather than shifting the file; the 7 links then join the sync's list | `git diff --numstat -- src/config/default_config.ron` shows equal insertions and deletions (C7) |

## 11. Follow-ups (out of scope, named)

| Id | What | Why it is not here | Owner |
|---|---|---|---|
| FU-I1 | repair a short hook-thread batch: after a count below the batch length, send the key-ups of the strokes that were not inserted, on the hook thread or through the executor | a second `SendInput` on the hook path needs its own latency statement and its own decision; scope A7 asks this lane to count, not to repair | `p3-3.1-held-modifiers` if it touches the hook path's input, otherwise the next lane that does |
| FU-I2 | a per-layout scan table through `MapVirtualKeyEx` plus a layout-change signal | it needs a new signal source and a place to rebuild the table, and the table is read-only after init in this lane (D6) | a later lane; the signal must be noted by a window procedure and handled in the drain, and no registration may bypass `hook::installer` |
| FU-I3 | `PressKey("Pause")`: one `KEYBDINPUT` cannot carry `0xE11D45 0xE046 0x0045`, so the press goes out as `wScan = 0x45` with no flag - and `0x45` is NumLock's scan code, so a program that reads scan codes can take it for NumLock (K1-M10) | it needs a multi-record stroke or a raw arm, which is feature 5's shape | the lane that adds the raw stroke (FU-I4), or the owner through M7 |
| FU-I4 | the raw stroke for new feature 5, the replay buffer's raw stroke | no production code would construct it in this lane (D2). The orchestrator confirms this as a declared deviation from `spec.md:11-12`: the roadmap acceptance A1-A10 does not require the raw stroke, and dead code under `-D warnings` is not accepted. The developer records the deviation in `impl.md` and in the lane's hand-off note | the feature 5 lane: one arm of `Stroke`, one arm of the exhaustive `input_of` match, one recorder entry |
| FU-I5 | a measured scan code that differs from Microsoft's table in a way that changes what the lane sends - a different scan code, or an extended flag the documentation does not give | it can only be known when C6's read-only test runs on a machine, and D7's correction rule keeps the gate green by correcting the expected value; the behaviour question is a separate decision | the lane that next touches the table, or the owner through M7 and M8 |
| FU-W1 | `src/logging/writer.rs:228-241` still describes the old warning rule | `phase-3/follow-ups.md:8` gives it to its own lane, and the file is in the "must not change" list of section 6 | unchanged |
| FU-B1 | the book pages this lane does not edit | `phase-3/follow-ups.md:13` | the Phase 3 book sync, which D15 hands the anchors |

Recommendation: the orchestrator adds FU-I1 to FU-I5 to `phase-3/follow-ups.md` with the owners above, so that the residuals of this lane are tracked where the other lanes' follow-ups are. FU-I4 is a declared deviation from `spec.md:11-12`, confirmed by the orchestrator, and must be recorded in `impl.md` and in the lane's hand-off note.

## 12. Questions for the orchestrator

None blocks the lane. Each has a recommendation, and the cut is written against the recommendation. The critic agrees with all seven (`critique.md`, "Position on the seven questions"), so the recommendations stand, with Q4 amended by K1-I5 and K1-M7.

| # | Question | Recommendation |
|---|---|---|
| Q1 | One docs commit (C9) instead of the prose inside the commits that change the meaning? | Yes, C9. Every facts line names the lane's sha, which exists only at the end of the lane, and a page edited in C4 would carry a sha that later commits move. This is a declared deviation from the checklist item "README, default config and CHANGELOG go in the commit that changes the meaning": no code commit changes a user-visible meaning without its docs commit landing in the same lane. |
| Q2 | The lane edits four pages that are not config reference pages: `book/src/architecture.md`, `book/src/glossary.md`, `book/src/build-and-run.md`, `book/src/gaps.md`. | Accept. The lane changes a sentence on each of them (D15), and the doc-writer owns the book, so the orchestrator may prefer to hand these four pages to the Phase 3 book sync; if it does, the lane writes the exact replacement sentences in `impl.md` and the sync applies them. |
| Q3 | The bench rows are named R21, R21v and R22, not the scope's R19, R19v, R20, R20m and R21. | Use the phase plan's names. R19 and R20 already exist (`src/bench.rs:876`, `:1979`), and the plan's central allocation supersedes the scope's list (`phase-3/plan_draft.md:170`, `:223-231`). |
| Q4 | The permalinks into the source files the lane edits are re-pinned in C9. | Yes, and the rule is now per file: 165 links at `f4c1fb6` on the pages the lane edits, counted as occurrences per source file in D15, plus the 12 on pages the lane does not edit whose lines move, which go to the book sync, and the 7 into `src/config/default_config.ron`, whose lines do not move. Without it the links into the files whose lines the lane moves point at moved lines, and lane 3's convention requires a page's facts line to name the lane's sha. The basis is stated - the permalinks at the sha the page's facts line names - which is why `audit.md`'s links at other shas are not touched (K1-I5, K1-M7). |
| Q5 | FU-S1 lands as C2, before the red scan of C3. | Yes. Then C3's red is the predicted five-line report and not a compile error, and C2's own red stays a compile error for the reason C2 states. |
| Q6 | The short-batch residual is declared as FU-I1 instead of being fixed here. | Declare it. Scope A7 (`phase-3/scope/3.1-input.md:487`) asks this lane to count a short batch, and a repair would put a second syscall on the hook path in the one case where the first already failed. |
| Q7 | The acceptance line's `(Left, [LAlt])` half (`book/src/roadmap.md:717`, `phase-3/scope/3.1-input.md:26-27`) belongs to `p3-3.1-held-modifiers` (`3.1-input.md:285`, `:582`). | Leave it to lane B, as section 8 marks it. An ACCEPT of this lane must not be read as closing roadmap item 3.1: the orchestrator records part 1 as done and part 2 as open. |

## 13. Cut readiness checklist

The 21 items of `.claude/agents/architect.md:162-191`, in the role file's order, re-run after revision 3. Items 2, 4, 13, 17 and 20 changed in revision 1, items 2 and 13 were touched again in revision 2, and item 17 in revision 3; the rest are as they were.

| # | Item | Verdict | Evidence |
|---|---|---|---|
| 1 | Every cited KS issue has been read in `audit.md`, and its scenario is reproduced as a test or a manual check | tick | The cut cites KS-12 three times and KS-36 ten times, and no other KS id. KS-12 was read at `book/src/audit.md:376-388` and KS-36 at `:677-683`. KS-12's mask scenario is the mask record test of C4, the order test of C5 and M1 and M2; KS-36's builder half is the read-only table test of C6 and the record tests, and its app-level half is M4. |
| 2 | Every book reference has been re-located to current `file:line`, or marked gone | tick | Section 1.2 re-locates the book references, section 1.3 lists what is gone or moot, section 1.4 lists the anchors the cut adds and section 1.5 the anchors revision 1 adds. |
| 3 | Goal, non-goals and later items that depend on this one are stated | tick | Section 2, including the four lanes and the book sync that depend on this one. |
| 4 | Every decision has a rationale and rejected alternatives | tick | Section 3 gives What, Why, Cost and Pins for D1 to D16; section 3.1 gives the rejected alternatives, including the rows revision 1 added for D3, D5, D6, D7 and D16. |
| 5 | Owner decisions are respected | tick | Exact modifiers and `allow_extra_modifiers` are untouched (section 2); the repeat defaults are untouched (`repeats_by_default`, `src/core/windows_actions.rs:281-285`); no config field changes, so RON and the loader are untouched (D15); logging stays `log` plus the in-house sink and `src/logging/writer.rs` is in the "must not change" list (FU-W1); the licence is untouched. |
| 6 | The thread is named for every new code path; nothing heavy runs in the LL callback | tick | Hook thread: `carry_out` builds a fixed batch and makes one `SendInput` (D10). Main thread: `init_scan_table()` in `MainThread::new` (`src/hook/main_thread.rs:706-752`), before `hook.install()` (`src/core/app.rs:287`). Executor thread: `Text`, the combos and the paste desk (D14). Section 4's table names the thread of each API. |
| 7 | Install, uninstall and timers happen on the main thread or are marshalled there | tick | The lane adds no hook, no raw-input registration and no timer; its only start-up work is `init_scan_table()` on main, and nothing is installed or removed. |
| 8 | Every new `SendInput` path carries the sentinel; repeats and key-ups are paired symmetrically | tick | D3: one record writer, the sentinel on every record, pinned by the scan of C3 and by record tests. D2 and D10: a press is never split between two calls. |
| 9 | Sided and unsided modifiers are handled consistently in combo, chord and sequence | tick | The lane changes no matching rule (section 2). `is_modifier` keeps its eleven codes (`src/data/sequence.rs:312-329`) and is pinned from both sides against `MODIFIERS` (`src/engine/modifiers.rs:16-28`, D12 item 4). The scan table is per virtual key, so LAlt and RAlt, LCtrl and RCtrl each keep their own entry (D6, D7). |
| 10 | Reload, `swch off`/`on`, foreground change and shutdown during a pending gesture are covered | tick | The lane adds no gesture state and no per-binding state. `carry_out` is called per decided event and from the drain (`src/hook/main_thread.rs:843-848`); a reload swaps the bindings on main and the module is unaffected; the table is process-wide and read-only after init; there is nothing to stop at shutdown. |
| 11 | Atomic orderings are stated for new shared state; no new `static mut` | tick | The only new shared state is `SCAN_TABLE: OnceLock<ScanTable>`: `get_or_init` on main inside `init_scan_table()`, `get()` on every read path (D6), so the standard library's release and acquire pairing orders it. The recorder ring is a `cfg(test)` thread-local (D5). No `static mut`, no `&'static mut`, no `RefCell` or `Mutex` for shared state. |
| 12 | No new module cycle; logic sits in `engine` and is reachable by scenario tests | tick for the cycle, N/A for the engine half | D1 pins the import set and C3 asserts it. The lane adds no matching, suppression or gesture logic, so no engine rule and no scenario test changes; the new pure functions (`text_strokes`, `combo_events`, `unreleased_keys`, `input_of`) are unit-tested in the module. |
| 13 | Each API has its `windows` path, a feature-flag check against `Cargo.toml`, threading constraints, error handling and a doc link | tick | Section 4's table, plus D6 for `MapVirtualKeyW` in `Win32_UI_Input_KeyboardAndMouse` (`Cargo.toml:41-47`) and D4 for the three `unsafe` blocks. The Unicode arm of D3 needs no new constant: `KEYEVENTF_UNICODE` and `KEYEVENTF_KEYUP` are already named at `src/data/sequence.rs:174` and `:153`. The item kinds of `KEYEVENTF_EXTENDEDKEY` and `MAPVK_VK_TO_VSC_EX` in `windows` 0.62 are marked `(unverified)`; the first compile is the proof, and `MAP_VIRTUAL_KEY_TYPE(4)` is the fallback. |
| 14 | Elevation, UIPI, pipe DACL and token inheritance are considered where relevant | N/A for the pipe DACL and token inheritance, tick for UIPI | The lane opens no pipe and creates no process. UIPI is unchanged: the daemon's `SendInput` reaches the foreground window exactly as today, known issue 103 keeps its UIPI half (D15), and the deployment decision (`uiAccess`) is not touched. |
| 15 | Red-first: each fix is preceded by a test with an exact predicted red | tick | Section 7: C2's red is a compile error, C3's red is the predicted five-line report, and C4 to C8 each name their red test and its predicted red. C1 and C9 have none and say so. |
| 16 | Tests run through `Engine::on_key`/`on_timer`, `Env` and a fake clock; nothing installs a hook or injects input | tick | The lane changes no engine rule, so no scenario test is added. The module's tests are unit tests on pure functions and on the `cfg(test)` ring, and the `carry_out` tests build a `Decision` directly, as the existing ones do (`src/hook/keyboard_hook_callback.rs:1118-1133`). Nothing installs a hook, and `force_real_send` exists only for the ignored manual test (D5, D13). |
| 17 | Every test that needs real Win32 is `#[ignore = "manual: ..."]` and listed under Manual checks | tick | The moved injection test stays ignored and is M1. The read-only table test stays in the suite, decided in R-12, because it only queries the layout and injects nothing, and D7's correction rule keeps it green at the end of C6; D7's second-machine paragraph states what happens when CI alone disagrees (K3-M2). M4, M7 and M8 are notes for the owner, not tests. |
| 18 | Every commit passes fmt, `clippy -D warnings` and `test --locked`, except the declared red commit | tick | Section 7 states the gates per commit, and C3 is the declared red commit. |
| 19 | Commit order lets the branch be bisected; README, default config and CHANGELOG go in the commit that changes the meaning | tick, with the deviation declared in Q1 | C1 to C9 each compile and pass the three gates except C3, so the branch can be bisected. The user-visible `Text` change, the scan codes and the counter meanings are documented in C9, and Q1 states why the docs commit is last. |
| 20 | Every acceptance line in the roadmap item maps to a test or a manual check | tick | Section 8 maps the three roadmap lines at `book/src/roadmap.md:717`, scope A1 to A10, the two follow-ups, the spec's 2,000-character `Text` line (`spec.md:75-76`) and K1-I1's Unicode line; the `(Left, [LAlt])` half is marked "not this lane" and Q7 records it. |
| 21 | Every question has a recommendation | tick | Section 12, seven questions, each with a recommendation; none blocks the lane. |

## Revision 4 (review round 1 of the implementation): D17 and the fix-round commits

Round 5. `review_r1.md` (611 lines, `CHANGES REQUESTED -- Critical 0 / Important 2 / Minor 4`) and the last section of
`rulings.md` were read in full, and so were `impl.md` (557 lines), the approved D6, D7 and D16, section 3.1, section 5 and
the commit plan of this cut. The repository was read at `d38260a` on `fix/input-module`, read-only: `src/platform/input.rs`,
`src/hook/main_thread.rs`, `src/hook/keyboard_hook_callback.rs`, `src/bench.rs`, `CHANGELOG.md` and the book pages named below.
Nothing in the repository was written: no commit, no branch, no build, no test, no hook, no injection, no registry write, no push.

**What was run, all read-only.** Three `MapVirtualKeyW` probes, through a temporary `Add-Type` P/Invoke in a PowerShell
process outside the repository: the lane's own `probe-scan.ps1` (39 keys, modes 0 and 4, and mode 4 through
`MapVirtualKeyExW` with the thread's layout), an inline reverse mapping of 41 scan codes in modes 0, 1 and 3, and an inline
sweep of all 256 virtual keys in mode 4. None of them wrote a file, and none of them installed anything.

**What the probes measured on this machine** (Windows 10.0.26300; the first probe ran on a thread whose layout was
`0x04090409`, the second and third on a thread whose layout was `0x04190419`):

| Fact | Measured |
|---|---|
| the ten navigation keys, mode 4 | `VK_INSERT 0x0052`, `VK_HOME 0x0047`, `VK_PRIOR 0x0049`, `VK_DELETE 0x0053`, `VK_END 0x004F`, `VK_NEXT 0x0051`, `VK_LEFT 0x004B`, `VK_UP 0x0048`, `VK_RIGHT 0x004D`, `VK_DOWN 0x0050` - no `0xE0` prefix, on both layouts |
| every virtual key that carries an `0xE0` prefix, mode 4 | 26 codes: `0x03 0xE046`, `0x5B 0xE05B`, `0x5C 0xE05C`, `0x5D 0xE05D`, `0x5F 0xE05F`, `0x6F 0xE035`, `0xA3 0xE01D`, `0xA5 0xE038`, `0xA6 0xE06A`, `0xA7 0xE069`, `0xA8 0xE067`, `0xA9 0xE068`, `0xAA 0xE065`, `0xAB 0xE066`, `0xAC 0xE032`, `0xAD 0xE020`, `0xAE 0xE02E`, `0xAF 0xE030`, `0xB0 0xE019`, `0xB1 0xE010`, `0xB2 0xE024`, `0xB3 0xE022`, `0xB4 0xE06C`, `0xB5 0xE06D`, `0xB6 0xE06B`, `0xB7 0xE021` |
| the only `0xE1` code | `VK_PAUSE 0x0000E11D` (mode 0 gives 0) |
| any other non-zero high byte | none, over all 256 codes |
| virtual keys with no translation | 103, `0xE8` among them (`MapVirtualKeyW(0xE8, 4) == 0` and mode 0 == 0) |
| reverse mapping, modes 1 and 3 | `0x004B` and `0xE04B` both `VK_LEFT`; `0x0054` and `0xE037` both `VK_SNAPSHOT`; **`0xE054` gives 0 in both modes**; `0x0045` gives `VK_NUMLOCK` and **`0xE045` gives 0**; `0xE046` gives `VK_CANCEL`; `0xE11D` gives `VK_PAUSE`; `0x001D` gives `VK_CONTROL` in mode 1 and `VK_LCONTROL` in mode 3, `0xE01D` gives `VK_CONTROL` and `VK_RCONTROL`; `0x001C` and `0xE01C` both give `VK_RETURN`; `0x0000` and `0xE000` give 0 |
| `VK_LEFT` and `VK_NUMPAD4` | both `0x004B` in modes 0 and 4 |

The reviewer's finding is therefore confirmed on this machine, first hand: the record form is right, and the high-byte rule
leaves the ten navigation keys without `KEYEVENTF_EXTENDEDKEY`. The cause is not the keyboard layout - two layouts agree -
so R1-M1's correction stands and FU-I2's premise is ruled out for these ten keys.

### D17: the extended flag follows Microsoft's documented key list, and `wScan` stays the low byte

**What, the rule.** For `Stroke::Key { vk, up }` with `raw = table.lookup(vk)`:

- `wScan = (raw & 0xFF) as u16` - the low byte of what `MapVirtualKeyW(vk, MAPVK_VK_TO_VSC_EX)` returned. Unchanged.
- `KEYEVENTF_EXTENDEDKEY` is set **if and only if** `wScan != 0` **and** (`((raw >> 8) & 0xFF) == 0xE0` **or** `vk` is in
  `EXTENDED_KEYS`).
- `wVk = vk`, never zeroed; `KEYEVENTF_SCANCODE` is never set; `time = 0`; the sentinel on every record. Unchanged.

| What `MapVirtualKeyW` gives | What the record carries |
|---|---|
| a code that already carries the `0xE0` prefix (`0xE01D` for RCtrl) | the flag, from the OS's own prefix; `EXTENDED_KEYS` is not consulted for the outcome, and on this build the two terms agree for every prefixed key (26 of 26 measured) |
| a code with no prefix, for a key of `EXTENDED_KEYS` (`0x004B` for Left) | the flag, from the documented list; `wScan` stays the low byte `0x4B`, so the record denotes `0xE04B` |
| no translation (`raw == 0`: the mask `0xE8`, and 103 codes on this build) | `wScan = 0`, no flag, and `EXTENDED_KEYS` is not consulted |
| a code with no prefix, for a key that is not in `EXTENDED_KEYS` (`0x001D` for LCtrl) | no flag; `wScan` is the low byte |

**The list and its source.** `EXTENDED_KEYS` is the set of virtual keys whose documented Scan 1 Make code carries the
`0xE0` prefix and which have a virtual key of their own. The key set is Microsoft Learn, "Keyboard Input Overview", the
section "Extended-Key Flag" (https://learn.microsoft.com/en-us/windows/win32/inputdev/about-keyboard-input#extended-key-flag);
the codes are the scan-code table of the same page
(https://learn.microsoft.com/en-us/windows/win32/inputdev/about-keyboard-input#scan-codes); the flag itself is
`KEYEVENTF_EXTENDEDKEY` of [KEYBDINPUT](https://learn.microsoft.com/en-us/windows/win32/api/winuser/ns-winuser-keybdinput).
Membership is taken from the **table**, not from the prose, because the two disagree for NumLock: the page as read on
2026-12-06 (`ms.date: 07/14/2025`) lists Num Lock among the extended keys, while its table gives NumLock `0x0045` with
`0xE045` only "as seen in legacy keyboard messages". The sentence D7 quoted ("is not considered an extended key despite
appearing in the extended key name table") is not on the page as read; whether an earlier revision carried it was not
checked (unverified).

> Revision 5 corrects the sentence about the NumLock prose above; see the end of this file.

The 36 entries, each with the documented code. Every constant exists in the enabled feature
`windows::Win32::UI::Input::KeyboardAndMouse` of `windows` 0.62.2 (`windows-0.62.2/src/Windows/Win32/UI/Input/KeyboardAndMouse/mod.rs:849-1231`,
read in the local registry copy), so no Cargo change and no new import beyond the module's existing glob.

| Virtual key | Documented | Virtual key | Documented |
|---|---|---|---|
| `VK_CANCEL` (Break) | `0xE046` | `VK_VOLUME_MUTE` | `0xE020` |
| `VK_LWIN` | `0xE05B` | `VK_VOLUME_DOWN` | `0xE02E` |
| `VK_RWIN` | `0xE05C` | `VK_VOLUME_UP` | `0xE030` |
| `VK_APPS` | `0xE05D` | `VK_MEDIA_NEXT_TRACK` | `0xE019` |
| `VK_SLEEP` | `0xE05F` | `VK_MEDIA_PREV_TRACK` | `0xE010` |
| `VK_DIVIDE` | `0xE035` | `VK_MEDIA_STOP` | `0xE024` |
| `VK_RCONTROL` | `0xE01D` | `VK_MEDIA_PLAY_PAUSE` | `0xE022` |
| `VK_RMENU` | `0xE038` | `VK_LAUNCH_MAIL` | `0xE06C` |
| `VK_BROWSER_BACK` | `0xE06A` | `VK_LAUNCH_MEDIA_SELECT` | `0xE06D` |
| `VK_BROWSER_FORWARD` | `0xE069` | `VK_LAUNCH_APP1` | `0xE06B` |
| `VK_BROWSER_REFRESH` | `0xE067` | `VK_LAUNCH_APP2` | `0xE021` |
| `VK_BROWSER_STOP` | `0xE068` | `VK_INSERT` | `0xE052` |
| `VK_BROWSER_SEARCH` | `0xE065` | `VK_HOME` | `0xE047` |
| `VK_BROWSER_FAVORITES` | `0xE066` | `VK_PRIOR` | `0xE049` |
| `VK_BROWSER_HOME` | `0xE032` | `VK_DELETE` | `0xE053` |
| `VK_END` | `0xE04F` | `VK_NEXT` | `0xE051` |
| `VK_LEFT` | `0xE04B` | `VK_UP` | `0xE048` |
| `VK_RIGHT` | `0xE04D` | `VK_DOWN` | `0xE050` |

**Why `wScan` stays the low byte, and what the ruling's phrase means.** R1-I1 asks for "the flag and the `0xE0` prefix in
`wScan`". D17 puts the prefix in the flag and keeps `wScan` a one-byte scan code, because that is the shape Windows
delivers: a keystroke message carries an 8-bit scan code plus the extended-key bit, and the page's own example rebuilds
`scanCode = MAKEWORD(scanCode, 0xE0)` from that bit rather than from a wider field
(https://learn.microsoft.com/en-us/windows/win32/inputdev/about-keyboard-input#keystroke-message-flags); `review_r1.md` 1.1
records the same for a shipped remapper's A/B trace (`wVk=VK_RIGHT, wScan=0x4D, KEYEVENTF_EXTENDEDKEY` arrives as
`scan=0x4d ext=1`). Writing `0xE0` into the high byte of `wScan` without `KEYEVENTF_SCANCODE` is **unverified** - no
injection is allowed to any agent - so it is not done; Q8 is the orchestrator's lever on it.

**Why the high byte alone is not enough.** The OS's own reverse mapping cannot tell the arrow from the numpad digit:
`VK_LEFT` and `VK_NUMPAD4` both give `0x004B` on this build, and `0x004B` and `0xE04B` both map back to `VK_LEFT` in
modes 1 and 3. Nothing in the table can decide which of the two keys a prefix-less code belongs to; only a documented
list can. That is why D7's "a list goes stale, the high byte cannot" is superseded for these keys, and why the list
carries membership only - no scan code, no flag - so it cannot go stale against the table the OS gives.

**The `0xE1` Pause case, and every other key where the prefix rule differs.**

| Key | Microsoft's table | This build | The record | Why |
|---|---|---|---|---|
| `VK_PAUSE` | `0xE11D45`, `0xE046` (Break, note 2), `0x0045` (legacy, note 3) | `0x0000E11D` | `wScan` = the low byte of `raw`, no flag | not in `EXTENDED_KEYS`: its documented code is an `0xE1` sequence, and the `0xE0` code `0xE046` belongs to Break, which Windows delivers as `VK_CANCEL`. Prefixing Pause's low byte would fabricate `0xE01D` (right Ctrl) or `0xE045` (NumLock's legacy form), and both are measured to map back to nothing or to the wrong key. FU-I3, re-scoped: on this build the low byte is `0x1D`, which is left Ctrl's code, and on a machine that returns the whole 24-bit value it is `0x45`, NumLock's |
| `VK_CANCEL` | `0xE046` (Break) | `0xE046` | `0x46` with the flag | in `EXTENDED_KEYS`; the OS already gives the prefix, so the list entry changes nothing today |
| `VK_SNAPSHOT` (Print Screen) | `0xE037` and `0x0054` (SysRq, note 1) | `0x0054` | `0x54`, no flag | **not** in `EXTENDED_KEYS`: prefixing the OS's `0x54` yields `0xE054`, which this build's own reverse mapping cannot map in modes 1 and 3 (both give 0), while `0xE037` maps back to `VK_SNAPSHOT`. Sending the documented `0x37` instead would replace the OS's scan code with a constant, which D6 rejects and which no agent can verify without injection. FU-I5, re-scoped; Q10 is the orchestrator's lever |
| `VK_NUMLOCK` | `0x0045`, `0xE045` "as seen in legacy keyboard messages" | `0x0045` | `0x45`, no flag | not in `EXTENDED_KEYS`: the table gives no `0xE0` Scan 1 Make code, and `0xE045` maps back to 0 on this build |
| `VK_RETURN` | `0x001C` (the keypad Enter is `0xE01C` and has no virtual key of its own) | `0x001C` | `0x1C`, no flag | not in `EXTENDED_KEYS`: `0x001C` and `0xE01C` both map back to `VK_RETURN`, so only the flag separates the main Enter from the keypad Enter, and `PressKey("Enter")` must never get it. Pinned |
| `VK_RSHIFT` | `0x0036` | `0x0036` | `0x36`, no flag | Microsoft's prose says the right-hand Shift "is not considered an extended-key, it has a separate scan code instead" |
| the 103 codes with no translation, `0xE8` among them | - | `0` | `wScan = 0`, no flag | `wScan != 0` is the first term of the rule, so the list is never consulted |
| a key the OS prefixes that `EXTENDED_KEYS` does not name | - | none on this build (26 of 26 prefixed keys are documented) | the flag, from the OS's prefix | the rule keeps what the OS says; a build that does this is FU-I7 |

**The mask `0xE8` stays sendable.** `wVk = VIRTUAL_KEY(0xE8)`, never zeroed; `wScan = 0`; no `KEYEVENTF_EXTENDEDKEY`; no
`KEYEVENTF_SCANCODE`; `time = 0`; the sentinel on both records. `0xE8` has no translation (`MapVirtualKeyW(0xE8, 4) == 0`,
`logs/c6-mask-probe.log`), so the rule stops at `wScan != 0`, and `EXTENDED[0xE8]` is `false`. Nothing in D17 zeroes
`wVk` or sets `KEYEVENTF_SCANCODE`, which is what would make the mask unsendable. The invariant that covers it:
**no record carries `KEYEVENTF_EXTENDEDKEY` with `wScan == 0`.**

**Unicode records are untouched.** `Stroke::Unicode { unit, up }` keeps `wVk = VIRTUAL_KEY(0)`, `wScan = unit`,
`KEYEVENTF_UNICODE` plus `KEYEVENTF_KEYUP` on the up stroke, `time = 0` and the sentinel; the arm reads neither the table
nor `EXTENDED_KEYS`, and D17's rule applies to `Stroke::Key` only. The K1-I1 pin - a unit in `0xE000`-`0xE0FF` carries no
extended flag (`src/platform/input.rs:1006`) - stays and now also pins that the list is not consulted; its bite is
re-proved against the new rule by a temporary edit that consults `EXTENDED` in the Unicode arm, which is reverted and
never committed, and the failing output goes into `impl.md` as C4 did.

**One representation, and when the table is built (K2-M4).**

- The scan table stays `ScanTable { raw: [u32; 256] }` with `lookup -> u32` (0 above `0xFF`), the raw value stored
  untruncated, and the derivation in `input_of` alone. It is built **per process**, once, on the main thread inside
  `MainThread::new` before the `installed` check (D6, K1-M11), from 256 `MapVirtualKeyW` calls for the daemon's keyboard
  layout at start-up; it is read-only afterwards, is never rebuilt and has no layout-change signal (FU-I2 unchanged).
- The documented list has one representation: `const EXTENDED_KEYS: [VIRTUAL_KEY; 36]`, membership only - no scan code,
  no flag, no `Option`, no second type. It is a compile-time constant: it is not built per process, per layout or at
  first use, it costs no start-up work and it cannot go stale inside a process.
- Its index: `const EXTENDED: [bool; 256]`, built at compile time from `EXTENDED_KEYS` by a `const fn`, so the two cannot
  disagree at run time. It is read with `EXTENDED.get(usize::from(vk.0)).copied().unwrap_or(false)`, the same
  out-of-range shape as `lookup`, so a virtual key above `0xFF` cannot panic on the hook path.
- `ScanEntry`, a `u16` table, a derived table entry and a second flag bit in the table stay rejected (section 3.1). The
  module's `unsafe` count stays three (D4); no new dependency, no new Cargo feature, no new hook or raw-input
  registration.

**What the read-only test asserts (R1-M4).** The test stays in the suite (R-12: it only queries the calling thread's
layout and injects nothing). Its table changes from `(VIRTUAL_KEY, u32, bool)` to
`(VIRTUAL_KEY, Option<u8>, bool)` - the key, the low byte Microsoft's scan table documents for it (or `None` where the
documentation gives the key two codes, or where the OS returns a value the table does not give), and whether that
documented code carries the `0xE0` prefix. Per key it asserts:

1. `ki.wVk == vk`;
2. `ki.wScan == ` the documented low byte when it is `Some`, and always the low byte of `raw`;
3. the record's flag equals the documented prefix (`expected_extended`);
4. the record's flag equals the rule applied to whatever the table returned: `os_prefix || expected_extended`;
5. `ki.time == 0` and the sentinel (the existing per-batch pin already covers the sentinel).

**Leaves the test:** every 32-bit raw value - `0x0052`, `0x0047`, `0x0049`, `0x0053`, `0x004F`, `0x0051`, `0x004B`,
`0x0048`, `0x004D`, `0x0050`, `0x0054`, `0xE11D` - and every high byte of what this build returns. **Stays:** the
documented low bytes, the flag per key, Pause's "no flag", Enter's "no flag", NumLock's `0x45` with no flag, the mask's
`wScan == 0` with no flag, and the new invariant that no record carries the flag with `wScan == 0`. `VK_SNAPSHOT` and
`VK_PAUSE` carry `None` for the low byte. The `Option<u8>` shape is test data; no documented scan code is written
anywhere in production code.

New tests in the same commit: `the_extended_key_index_agrees_with_the_documented_list` (for all 256 codes,
`EXTENDED[vk] == EXTENDED_KEYS.contains(&vk)`, and every key the table marks extended is in the list and every key it
marks plain is not) and `a_record_without_a_scan_code_never_carries_the_extended_flag` (the mask, a batch built with
`ScanTable::ZERO`, and `VIRTUAL_KEY(0xFFFF)`). Both arrive green, because they name symbols that do not exist before the
commit - the reason C4's modifier pin gave.

**R1-M4's CI scenario disappears.** A runner whose `MapVirtualKeyW(VK_LEFT, MAPVK_VK_TO_VSC_EX)` returns `0xE04B`
produces the same record as this build (`wScan 0x4B`, flag set), so the suite is green on both; the flag assertion no
longer depends on the OS build, and the only value that could still differ is a documented low byte, which is D7's
correction rule (K1-I4): corrected in the test before the commit, recorded in `impl.md` with the key, both values and the
layout, no test left red, no assertion weakened, FU-I5 opened when it changes what the lane sends.

> Revision 5 corrects the claim that the flag assertion does not depend on the OS build; see the end of this file.

**Cost on the hook path.** Per `Stroke::Key` record whose `wScan != 0` and whose code the OS did not prefix: one
bounds-checked read of a 256-byte `const` array in `.rodata` and one branch. Nothing else: no allocation, no lock, no
Win32 call, no `OnceLock`, no timer, no new `unsafe`, no `log::`. The mask record stops at `wScan != 0` and never reads
the list. A Unicode record is unchanged. Start-up is unchanged, because the list is a `const`. `carry_out`, `Batch`, the
early return of D10 and every other path are untouched. **Relative to `d38260a` the key-to-action path changes by at
most one load and one branch per key record, and by nothing at all for an ordinary key.**

> Revision 5 corrects the last clause of the paragraph above ("nothing at all for an ordinary key"); see the end of this file.

**R21 and R22 are measured again on the new HEAD.** R21 times `build_records` -> `fill_records` -> `input_of`
(`src/bench.rs:830-844`), and R22's timed region runs `carry_out` -> `send_counted` -> `fill_records`
(`src/hook/keyboard_hook_callback.rs:369`, `src/platform/input.rs:201`), so both include the new read. D16's rows, its
gate formula `H R22 p50 <= P R22 p50 + H R21 p50` and P = `master` + C1 are unchanged; the tester measures H = the new
HEAD, three runs, and applies the rules of D16 and of the earlier lanes as before. R21v, R1-R18, the R19 family, R27,
R27l and R28 are unaffected: none of them builds a key record.

### The fix-round commits

Three commits on `fix/input-module`, after `d38260a`. One coherent item each, the subject `<Area>: <what>`, every message
ending with a blank line and `Co-Authored-By: Claude <model> 5.5 <noreply@anthropic.com>` naming the model that writes
it. No amend, no force, no reset. The working copy is CRLF: restore CRLF before every commit and say so in `impl.md`. The
three gates are green at every commit; the red of each commit is demonstrated on its parent and kept under `logs/`.

#### C10: `Input: the extended flag follows Microsoft's documented key list`

- **Red-first:** the rewritten `the_table_holds_the_scan_codes_of_the_layout_independent_keys` in the module's tests, and
  the rewritten `every_key_record_carries_its_scan_code_and_the_extended_flag` in `src/hook/main_thread.rs`. Both compile
  at `d38260a`, because neither names a symbol the commit adds: the rule assertion is written as
  `extended == (os_prefix || expected_extended)`, in the test's own data.
- **Predicted red at `d38260a`,** the whole report the module's test prints, twenty lines - for each of the ten keys the
  documented-flag line and the rule line:

```text
VK_INSERT: the record's extended flag is false, expected true
VK_INSERT: the record's extended flag is false, the rule of D17 gives true
VK_HOME: the record's extended flag is false, expected true
VK_HOME: the record's extended flag is false, the rule of D17 gives true
VK_PRIOR: the record's extended flag is false, expected true
VK_PRIOR: the record's extended flag is false, the rule of D17 gives true
VK_DELETE: the record's extended flag is false, expected true
VK_DELETE: the record's extended flag is false, the rule of D17 gives true
VK_END: the record's extended flag is false, expected true
VK_END: the record's extended flag is false, the rule of D17 gives true
VK_NEXT: the record's extended flag is false, expected true
VK_NEXT: the record's extended flag is false, the rule of D17 gives true
VK_LEFT: the record's extended flag is false, expected true
VK_LEFT: the record's extended flag is false, the rule of D17 gives true
VK_UP: the record's extended flag is false, expected true
VK_UP: the record's extended flag is false, the rule of D17 gives true
VK_RIGHT: the record's extended flag is false, expected true
VK_RIGHT: the record's extended flag is false, the rule of D17 gives true
VK_DOWN: the record's extended flag is false, expected true
VK_DOWN: the record's extended flag is false, the rule of D17 gives true
```

  and, in `src/hook/main_thread.rs`, `assertion failed: the Left key-down carries no extended flag` at the line of that
  assertion. The low-byte assertions produce no line: the low bytes already match on this build.
- **Files:** `src/platform/input.rs`, `src/hook/main_thread.rs`, `CHANGELOG.md`.
- **What:** D17's rule in `input_of`; `EXTENDED_KEYS` and the `const fn` that derives `EXTENDED` from it; the module's
  table test in its new shape; the two new tests; the `src/hook/main_thread.rs` record test, which stops deriving
  `left_extended` from the table and asserts the flag on the Left strokes outright, keeps `wScan == 0x4B`, RCtrl's
  `wScan == 0x1D` with the flag, and the mask's `wScan == 0` with no flag; and the two comments that name the cause
  (the module test's doc comment at `src/platform/input.rs:687-696` and the record test's at
  `src/hook/main_thread.rs:1035-1041`), which now say "the Windows build this was measured on" and record the two
  layouts and that both agree (R1-M1).
- **CHANGELOG:** the entry at `CHANGELOG.md:375-379` is rewritten in place, because it is still under `[Unreleased]` and
  its last clause would otherwise stay false:

```text
- Every synthesized key press carries the scan code the OS gives the key and
  `KEYEVENTF_EXTENDEDKEY` for every key on Microsoft's extended-key list,
  whether or not the OS gives that key's code the `0xE0` prefix (roadmap item
  3.1, KS-36, known issue 38). The scan code comes from `MapVirtualKeyW` on the
  daemon's keyboard layout at start-up; the flag follows Microsoft's documented
  list, because the OS omits the prefix for the arrows, Home/End, Insert/Delete
  and PageUp/PageDown on the Windows build this was measured on. Print Screen,
  Pause and NumLock get no flag.
```

  No second entry is added: the item is unreleased, and two entries describing the same behaviour would contradict each
  other.
- **Verification:** the three gates; the K1-I1 Unicode bite re-proved against the new rule and recorded in `impl.md`;
  `impl.md` section 6 and its deviations 4 and 5 corrected in the same round (they are a report, not a repository file,
  so they are in no commit's Files).

#### C11: `Input: push_mask refuses a batch that has no room for the mask`

- **Red-first:** `a_full_batch_takes_no_mask` in the module's tests: eight `push_press` calls fill the batch, then the
  mask is pushed.
- **Predicted red at C10:** the red is taken in the statement form `batch.push_mask();`, which compiles at C10 and
  panics - `thread 'platform::input::tests::a_full_batch_takes_no_mask' panicked at src\platform\input.rs:NNN: index out
  of bounds: the len is 16 but the index is 16`. The committed test uses the final form
  `assert!(!batch.push_mask(), "a full batch takes the mask")` and `assert_eq!(batch.strokes().len(), BATCH_CAPACITY)`;
  that form does not compile before this commit, which is why the red is demonstrated in the statement form and the
  failing output is kept under `logs/`.
- **Files:** `src/platform/input.rs`, `src/hook/keyboard_hook_callback.rs`.
- **What:** R1-M2. `pub(crate) fn push_mask(&mut self) -> bool` gets the guard `push_press` already has
  (`if self.len + 2 > BATCH_CAPACITY { return false; }`) and its doc comment stops claiming an invariant nothing
  enforced. `carry_out` mirrors `push_press`'s overflow loop: `while !batch.push_mask() { input::send_counted(&mut batch); }`,
  so a future caller that pushes the mask into a full batch sends what is there and retries instead of panicking - no
  `assert!` on the hook path, where a panic leaves a phantom-blocked keyboard (CLAUDE.md rule 1, KS-08), and no silently
  dropped mask. On the production path the batch is empty, so the first call always succeeds.
- **No CHANGELOG entry:** the guard is unreachable today (every caller pushes the mask on an empty batch), and it
  changes no record, no counter, no log line and no user-visible behaviour.
- **Verification:** the three gates; the existing `a_full_batch_takes_no_press`, the mask record test and the four
  `carry_out` tests stay green unchanged.

#### C12: `Docs: the extended flag in the book, the known issues and the permalinks`

- **Red-first:** none; a docs commit has no test.
- **Files:** `book/src/audit.md`, `book/src/config/known-issues.md`, `book/src/config/actions.md`, `book/src/config/keys.md`,
  `book/src/glossary.md`, `book/src/architecture.md`, `book/src/gaps.md`, `book/src/config/errors.md`,
  `book/src/build-and-run.md`. `README.md` carries no `blob/8178926/` link (measured) and no rule sentence, so it is not
  in this commit.
- **What, line by line.** Every sentence below is the decided text; nothing is left to the developer's judgement.

| Line | What it says after this commit |
|---|---|
| `book/src/audit.md:680` | the status line only: after "not independently verified." the sentence "**Partly fixed** (roadmap item 3.1): every synthesized key press carries the scan code the OS gives the key, and `KEYEVENTF_EXTENDEDKEY` for every key on Microsoft's extended-key list, whether or not the OS gives that key's code the `0xE0` prefix; Print Screen, Pause and NumLock get no flag, and the app-level half - RDP, VM, games, AltGr - is not verified." The finding text is not touched (CLAUDE.md) |
| `book/src/config/known-issues.md:82` (row 38) | Status: the same sentence as `audit.md:680`, word for word (K1-M12); Problem: "Not verified: programs that read scan codes may take a synthesized Print Screen for SysRq and a synthesized Pause for left Ctrl; the arrows, Ins/Del/Home/End/PgUp/PgDn, right Ctrl/Alt, Win, Apps and the keypad Divide carry the extended-key flag"; Where and Audit unchanged |
| `book/src/config/known-issues.md:171` (row 103) | the first clause comes back, in the lane's new facts: "The paste keystroke goes out by virtual-key code with its scan code and, for the keys of Microsoft's extended-key list, the extended-key flag (KS-36): whether `Shift+Insert` pastes in every terminal is not verified (manual check MC6)." The UIPI clause follows, unchanged; Status becomes **Open** (not "Open until roadmap item 3.1", which belongs to the held-modifier half); Audit keeps KS-36 |
| `book/src/config/actions.md:358` | the parenthetical stops promising a scan code: "the scan code of the keystroke" becomes "whether `Shift+Insert` pastes in every terminal" |
| `book/src/config/keys.md:219` | the rule sentence: "with `KEYEVENTF_EXTENDEDKEY` for every key on Microsoft's extended-key list, whether or not the OS gives that key's code the `0xE0` prefix (Print Screen, Pause and NumLock get no flag)"; its permalink into `input_of` is re-derived |
| `book/src/config/keys.md:226` | the warning: the flag follows Microsoft's list, not the OS's prefix; on the Windows build this page was measured on (10.0.26300) the OS gives the arrows, Home/End, Insert/Delete and PageUp/PageDown no `0xE0` prefix and the module sets the flag for them anyway; the keys that still go out without it are Print Screen (the OS gives the SysRq code `0x0054`), Pause (the OS gives `0xE11D`, whose low byte is left Ctrl's `0x1D`) and NumLock (`0x0045`, which Microsoft's table does not prefix); two keyboard layouts (`0x04090409` and `0x04190419`) gave the same values; the app-level half is not tested. **Never** "on the layout" (R1-M1) |
| `book/src/glossary.md:203` and `:453` | both entries state the D17 rule instead of "when that code carries the `0xE0` prefix"; their KS-36 links and their "partly fixed" clause stay |
| `book/src/architecture.md:523` | the same replacement in the input-module paragraph |
| `book/src/gaps.md`, `book/src/config/errors.md`, `book/src/build-and-run.md` | no prose change; re-pin only |
| `book/src/config/known-issues.md:6`, `:8`, `:10` and the facts lines of the other edited pages | name the sha of C11 instead of `8178926` |

- **The re-pin, and its size.** C10 and C11 move lines in `src/platform/input.rs`, `src/hook/main_thread.rs` and
  `src/hook/keyboard_hook_callback.rs`, so every permalink into them must move. Measured at `d38260a`:
  **148 occurrences of `blob/8178926/` in eight files** (`architecture.md` 69, `known-issues.md` 22, `glossary.md` 21,
  `actions.md` 19, `build-and-run.md` 8, `keys.md` 7, `gaps.md` 1, `errors.md` 1), of which **82 point into the three
  changed files** (`src/hook/keyboard_hook_callback.rs` 41, `src/hook/main_thread.rs` 35, `src/platform/input.rs` 6) and
  need their ranges re-derived; the other 66 must come out identical. The sha is taken as `git rev-parse HEAD` at the
  start of the commit, as C9 did, and the same scripts measure it: `count-permalinks.ps1` before and after,
  `reconcile-final2.ps1`, `ranges-compare.ps1`, `verify-repin.ps1`, `label-check.ps1`, `norm-diff2.ps1` and
  `plain-paths.ps1`. The record goes into `impl.md` section 8, in C9's shape.
- **Not in this commit:** row 34's Fixed link (`book/src/config/known-issues.md:78`), which names the branch
  `fix/input-module`. R1-M3 assigns it to the orchestrator's merge step, which replaces it with the merge commit's sha.
- **Verification:** `mdbook build book -d <orch>/p3-3.1-input-module/book` outside the repository; the validation harness
  of `book/src/methodology.md#validation-harness` over the published RON examples of the edited pages, read with `2>&1`;
  `git diff` shows no removed `-### ` heading and no removed `-<a id=` anchor; the three gates.

### What changes in the acceptance mapping, the manual checks and the follow-ups

- **Scope A3** (`phase-3/scope/3.1-input.md:474-479`): the read-only tests of C10 replace those of C6. One clause of A3
  is **not** met as written: A3 asks for the flag on PrintScreen, and D17 excludes it. The roadmap's own list
  (`book/src/roadmap.md:711`: "the arrows, Ins, Del, Home, End, PgUp, PgDn, RCtrl, RAlt, Win and Apps") has no Print
  Screen, so the roadmap criterion is met in full; the scope's extra name is Q10.
- **Scope A2** (`:472-473`) and the roadmap's "Left down (extended)" (`book/src/roadmap.md:717`) are met by C10's record
  test; the `(Left, [LAlt])` half still belongs to `p3-3.1-held-modifiers`, and Q7 of section 12 stands.
- **Scope A4** (`:480-481`): unchanged, plus the new invariant that no record carries the flag with `wScan == 0`.
- **Manual checks:** M4 (the app-level half: `PressKey("Up")` in an RDP or Hyper-V window with NumLock on, `PressKey("RAlt")`
  as AltGr) is unchanged and is now expected to be testable on its first half, because the record carries the flag;
  M7 compares Pause against the low byte of whatever the table returns, which is `0x1D` on this build and `0x45` on a
  machine that returns the whole 24-bit value; M8 (a layout switched while the daemon runs) is unchanged.
- **FU-I2** (a per-layout table through `MapVirtualKeyEx`): its premise is ruled out for the ten navigation keys - two
  layouts give the same prefix-less codes - and it stays only for character keys after a layout switch.
- **FU-I3** (Pause): re-scoped as D17's table says; the `0x45`-is-NumLock wording of K1-M10 stays for a machine that
  returns the whole 24-bit value.
- **FU-I5**: re-scoped to Print Screen (`0x0054` against `0xE037`) and Pause (`0xE11D` against `0xE11D45`); the ten
  navigation keys leave it.
- **FU-I7** (new): a build that gives a virtual key an `0xE0` prefix that Microsoft's list does not name. The rule keeps
  the OS's prefix, so nothing breaks, and the list would need the key. Owner: the lane that next touches the table.
- **FU-I1, FU-I4, FU-W1, FU-B1** are unchanged.

### Questions added by this revision

None blocks the fix round; each has a recommendation, and D17 is written against it.

| # | Question | Recommendation |
|---|---|---|
| Q8 | R1-I1 names "the `0xE0` prefix in `wScan`". Should the prefix go into `wScan`'s high byte as well as into the flag? | **No.** `wScan` stays the low byte and the flag carries the prefix: that is the shape Windows delivers (the page's own `MAKEWORD(scanCode, 0xE0)` example and `review_r1.md` 1.1's A/B trace), and a prefixed `wScan` without `KEYEVENTF_SCANCODE` is unverified, because no agent may inject. If the orchestrator wants it anyway, it becomes an owner manual check first, not a code change |
| Q9 | Should the flag follow the documented list alone, or the OS's prefix **or** the list? | **OS prefix or list** (D17 as written). On this build the two agree for all 26 prefixed keys, so nothing is lost either way, and keeping the OS's prefix means no key loses a flag the OS gives on some future build. The cost is that "this key never carries the flag" stays a per-build fact for keys outside the list; the test therefore asserts the rule for those keys, not the outcome |
| Q10 | Scope A3 asks for the flag on PrintScreen; D17 excludes it. | **Accept the deviation.** Prefixing the OS's `0x0054` yields `0xE054`, which this build's own reverse mapping cannot map in modes 1 and 3 (measured), and sending the documented `0x37` instead would replace the OS's scan code with a constant - a second source of truth that D6 rejects and that no agent can verify. The residual is FU-I5, and the roadmap's own list does not name Print Screen |

### Cut readiness checklist after revision 4

The 21 items of `.claude/agents/architect.md`, re-run after this revision. Items 2, 4, 13, 17 and 20 changed; the rest are
as section 13 has them.

| # | Item | Verdict | Evidence |
|---|---|---|---|
| 1 | Every cited KS issue has been read in `audit.md`, and its scenario is reproduced as a test or a manual check | tick | KS-12 and KS-36 only, as section 13 says. KS-36's builder half is now C10's read-only tests plus the record test, and its app-level half is M4 |
| 2 | Every book reference has been re-located to current `file:line`, or marked gone | tick | `audit.md:680`, `known-issues.md:78`, `:82`, `:171`, `:6`, `:8`, `:10`, `actions.md:358`, `keys.md:219`, `:226`, `glossary.md:203`, `:453` and `architecture.md:523` were read at `d38260a`; the brief's `book/src/known-issues.md` does not exist - the page is `book/src/config/known-issues.md`, and 34 and 38 are row numbers, at `:78` and `:82` |
| 3 | Goal, non-goals and later items that depend on this one are stated | tick | Section 2, with the Revision 4 pointer on the flag sentence |
| 4 | Every decision has a rationale and rejected alternatives | tick | D1-D16 as before, plus D17 with its own rejected shapes in its representation paragraph, and the Revision 4 pointer under section 3.1's table |
| 5 | Owner decisions are respected | tick | Unchanged: no matching rule, no repeat default, no config field, no logging change |
| 6 | The thread is named for every new code path; nothing heavy runs in the LL callback | tick | D17 adds a `const` array and one bounds-checked read in `input_of`, which runs where `input_of` already ran; no new thread, no new call, no new Win32 call |
| 7 | Install, uninstall and timers happen on the main thread or are marshalled there | tick | No hook, no raw input, no timer; `EXTENDED_KEYS` is a compile-time constant |
| 8 | Every new `SendInput` path carries the sentinel; repeats and key-ups are paired symmetrically | tick | Unchanged: one record writer, the sentinel on every record, a press never split |
| 9 | Sided and unsided modifiers are handled consistently | tick | Unchanged; the list names `VK_RCONTROL` and `VK_RMENU`, never the generic codes |
| 10 | Reload, `swch off`/`on`, foreground change and shutdown during a pending gesture are covered | tick | Unchanged: no gesture state, no per-binding state, a process-wide read-only table and a `const` list |
| 11 | Atomic orderings are stated for new shared state; no new `static mut` | tick | No new shared state: `EXTENDED` is a `const`, and `SCAN_TABLE` stays the only `OnceLock` |
| 12 | No new module cycle; logic sits in `engine` and is reachable by scenario tests | tick for the cycle, N/A for the engine half | Unchanged: the flag rule is a pure function of the table and the list, unit-tested in the module |
| 13 | Each API has its `windows` path, a feature-flag check, threading constraints, error handling and a doc link | tick | D17's list uses only `VIRTUAL_KEY` constants of the module's existing glob import, all present in `windows` 0.62.2 (`windows-0.62.2/src/Windows/Win32/UI/Input/KeyboardAndMouse/mod.rs:849-1231`, read locally); the two documentation URLs are in D17; no API is added |
| 14 | Elevation, UIPI, pipe DACL and token inheritance are considered where relevant | N/A for the pipe and the token, tick for UIPI | Unchanged; row 103 keeps its UIPI half and gains its keystroke clause back |
| 15 | Red-first: each fix is preceded by a test with an exact predicted red | tick | C10's twenty-line report and its one assertion, C11's index-out-of-bounds panic in its statement form, C12 none and it says so |
| 16 | Tests run through `Engine::on_key`/`on_timer`, `Env` and a fake clock; nothing installs a hook or injects input | tick | The read-only table test only queries the calling thread's layout (R-12); nothing installs a hook and `force_real_send` stays with the ignored manual test |
| 17 | Every test that needs real Win32 is `#[ignore = "manual: ..."]` and listed under Manual checks | tick | Unchanged: the moved injection test is M1; the read-only tests stay in the suite because they inject nothing, and D17 makes their flag assertion independent of the OS build, which closes R1-M4's CI worry |
| 18 | Every commit passes fmt, `clippy -D warnings` and `test --locked` | tick | C10, C11 and C12 each state the three gates; none is a red commit, and each red is demonstrated on its parent |
| 19 | Commit order lets the branch be bisected; README, default config and CHANGELOG go in the commit that changes the meaning | tick, with the deviation declared in Q1 | C10 rewrites the unreleased CHANGELOG entry in the commit that changes the behaviour; the book pages are C12, last, because their facts lines name the sha of C11 |
| 20 | Every acceptance line in the roadmap item maps to a test or a manual check | tick, with one declared deviation | The roadmap's three lines at `book/src/roadmap.md:717` are mapped as before, and "Left down (extended)" is now met by C10; scope A3's PrintScreen clause is not met and is Q10 |
| 21 | Every question has a recommendation | tick | Section 12's seven, plus Q8, Q9 and Q10; none blocks the fix round |

**Not verified, and marked where used.** What Windows delivers when `wScan` carries the `0xE0` prefix in its high byte
without `KEYEVENTF_SCANCODE` (no injection is allowed); whether a target application resolves `(wScan 0x4B, extended)` as
Left in every scan-code consumer (M4, unchanged); whether the missing prefix is a property of the OS build or of something
else - two layouts agree, and no second machine was available; what another build's `MapVirtualKeyW` returns for the ten
keys (D17 makes the record identical either way); whether an earlier revision of Microsoft's page carried D7's NumLock
sentence; and the exact behaviour of `PressKey("Pause")` and `PressKey("PrintScreen")` in a scan-code consumer (FU-I3,
FU-I5).

CUT READY (revision 4)

CUT READY

## Revision 5 (review round 2 and test round 2): three corrections of D17, and the fix round 2

Written by the orchestrator after `review_r2.md` (`APPROVED -- Critical 0 / Important 0 / Minor 4`) and `test_r2.md` (`RED`:
M9 and M11 uncaught, M12b bypasses the pin of C12). The rulings are in `rulings.md`, last section. No decision D1-D17 changes;
three statements of D17 are corrected here, and the approved text carries a pointer at each.

1. **Cost on the hook path.** "by nothing at all for an ordinary key" is false. `src/platform/input.rs:246-251` short-circuits only
   on `wScan != 0`, so an ordinary translated key without an OS prefix pays the bounds-checked read of the 256-byte `const`
   array and the branch like every other record; only the 103 untranslated codes, the mask among them, and Unicode records pay
   nothing. The narrower sentence of the same section, the code comment and the commit message of C10 are true. Measured on
   `dfaf7b5` (`test_r2.md` 4.1): `H R22 p50 0.000 us <= P R22 p50 0.100 us + H R21 p50 0.000 us`.
2. **The NumLock sentence.** The page fetched on 2026-12-06 carries the sentence D7 quoted, followed by the right-Shift
   sentence. The exclusions are unchanged (NumLock and right Shift stay off the list), and they now rest on the page as it reads
   today rather than on an unverified claim about an earlier revision.
3. **Build independence.** "the flag assertion no longer depends on the OS build" was false for Print Screen, Pause, NumLock and
   Enter, whose outcome line contradicted the OS-prefix term of the rule. C14 asserts the rule line only for a key whose
   documented flag is `false`; the claim is true after C14.

### The fix round 2

| Commit | Subject | Files |
|---|---|---|
| C14 | `Input: the table test pins the OS prefix and the rule, not the outcome` | `src/platform/input.rs`: the synthetic-table test that pins the OS-prefix disjunct (R2-F1), the outcome line dropped for keys whose documented flag is `false` (R2-M1), the Power clause of the comment of `EXTENDED_KEYS` (R2-M2) |
| C15 | `Scan: the watchdog pin counts every range it takes from the code reader` | `src/hook/watchdog/mod.rs`, tests only: the count of `fn_lines(&text,` calls per body (3, 1, 1) and the ban on `position(` with `trim()` in the body (R2-F2, R2-M3) |

Neither commit changes a production line, so the bench of test round 2 stands for the new HEAD. The mask-retry loop of
`carry_out` stays unpinned by ruling (an equivalent mutation on the current call graph). The assertion message of the RCtrl and
Left records stays as it is (withdrawn twice). `impl.md` section 6 is corrected by the developer (R2-M4).

CUT READY (revision 5)

CUT READY