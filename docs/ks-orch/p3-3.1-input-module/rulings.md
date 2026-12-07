# Rulings of the orchestrator: critique round 1 of p3-3.1-input-module

Critique: `critique.md` (649 lines), `Critical 0 / Important 6 / Minor 12`, examined at `fc97949`. Every finding is accepted as a
requirement. The architect patches `cut.md` in place and adds a `## Revision 1` section listing what changed.

## Important

| ID | Ruling |
|---|---|
| K1-I1 | Specify the Unicode record in full: `wVk` 0, `wScan` = the UTF-16 unit, `KEYEVENTF_UNICODE`, no extended flag, the sentinel. D7's high-byte rule must not apply to a `Stroke::Unicode`. Add a pin: a `Text` containing a unit in `0xE000`-`0xE0FF` whose record must carry no extended flag; red under a temporary edit that derives the flag from the high byte, never committed. |
| K1-I2 | State the exact type `send_counted` fills and where it lives. A `Vec<INPUT>` on the hook path is rejected: the hook path allocates nothing. A fixed array is accepted, and its initialisation cost must appear in the latency table for every event class that pays it, not as "about 3 ns". The executor's `Text` may use a heap buffer, as the spec allows. |
| K1-I3 | Add the spec's acceptance to section 8: a 2,000-character `Text`, through the action's entry and as the step, records one batch of 4,000 records and one `SendInput`. Define the recorder's semantics for a batch longer than one ring entry (`len`, `truncated`, `sent`) and pin the one-call rule for long text on both paths. |
| K1-I4 | Resolve the contradiction between D7 ("pinned as measured") and R-12 ("states Microsoft's value, must not be weakened"). The rule under test is the flag derived from the high byte of whatever the table returns; the documented scan codes are asserted as the expected values. State what happens when the machine reports a different value: no test may be left red at the end of C6, the difference is recorded in `impl.md` with the layout named, and anything that changes behaviour becomes a follow-up. |
| K1-I5 | The re-pin rule must cover every file whose lines the lane moves, with measured permalink counts per file, or the commits must be shaped so that a file's line numbers do not move. `src/hook/main_thread.rs`, `src/logging/counters.rs`, `src/bench.rs` and `src/platform/mod.rs` are named by the critic. `book/src/architecture.md:30`'s prose list of the `platform` modules becomes false and is edited in this lane, as Q2 already rules for the non-config pages. |
| K1-I6 | Add the two missing rows to D15: `book/src/config/actions.md:441` (a CRLF line break "is two characters", now one Enter) and `book/src/config/keys.md:222` (cites `is_modifier`, which the lane deletes, and `press_combo`'s old range); the citation is re-pointed to where the code is after the move. |

## Minor

| ID | Ruling |
|---|---|
| K1-M1 | D10 states that a send empties the batch and clears the `mask` and `keys` flags, so a second batch in one decision cannot bump `menu_mask_short` without a mask. |
| K1-M2 | Correct D16: R12 is the unbound row that D10's early return exempts, so it does not pay the array initialisation; R28 has a bound in `src/bench.rs:126-128` and is classified accordingly. |
| K1-M3 | `src/platform/input.rs` is a hook-path module and joins the file list of `the_gesture_path_starts_no_thread`. |
| K1-M4 | State where the `#[cfg(test)]` recorder sits relative to `mod tests`, so that scan 1's expected count of `force_real_send` (1) holds. |
| K1-M5 | `send_press` needs a test caller (preferred) rather than `#[cfg_attr(test, allow(dead_code))]`; an allowance is accepted only if a test caller is impossible, and then it is declared in the cut with the reason. |
| K1-M6 | Fix D1's list: `src/core/executor/paste.rs:166` and `:170` call wrappers that D14 keeps in `src/data/sequence`. |
| K1-M7 | D15's rule text must match its own counting basis (`f4c1fb6`), so that read literally it does not require re-pinning `audit.md`'s 98 links. |
| K1-M8 | State the design for the shared `fn_lines`: which panic message each of the three scans keeps, and that the watchdog's `allowed.contains(line)` becomes a range check. |
| K1-M9 | `book/src/roadmap.md:1002` (the follow-up "no test pins that the mask is sent before the actions") is closed by this lane and joins the closure list. |
| K1-M10 | FU-I3 names the wrong output: Pause's low byte `0x45` is NumLock's scan code. |
| K1-M11 | State `init_scan_table()`'s position relative to `MainThread::new`'s `installed` check; it decides whether C6's own red exists. |
| K1-M12 | `book/src/audit.md:680` and `book/src/config/known-issues.md` row 38 must carry the same status wording after this lane. Only the status line of the audit entry changes; the finding text is never edited. |

## The seven questions of the cut (section 12)

The critic agrees with the architect on all seven; the recommendations stand as written: Q1 one documentation commit last, Q2 the four non-config pages
are edited in this lane, Q3 the rows are R21, R21v and R22, Q4 re-pinning with the corrections of K1-I5 and K1-M7, Q5 C2 before C3, Q6 count a short
batch and do not repair it, Q7 the `(Left, [LAlt])` half is `p3-3.1-held-modifiers` and the lane's verdict records part 1 done, part 2 open.

## The four follow-ups

FU-I1, FU-I2 and FU-I3 stay out of scope, with FU-I3's text corrected by K1-M10. FU-I4 (no `Stroke::Raw` in this lane) is confirmed by the
orchestrator as a declared deviation from `spec.md` item 1: the roadmap acceptance A1-A10 does not require the raw stroke, dead code under
`-D warnings` is not accepted, and the lane that implements new feature 5 adds the arm. Record it in `impl.md` and in the hand-off list.

# Rulings of the orchestrator: critique round 2

Critique: `critique_r2.md` (292 lines), `Critical 0 / Important 2 / Minor 4` as its first line states; the report lists five `K2-M` findings, and all five are ruled here. Seventeen of the
round-1 findings are closed; K1-I5 stays open. K1-I6 is closed on `book/src/config/keys.md:223`: the `:222` in the round-1 finding and in my ruling above was a slip, the true line is 223.

| ID | Ruling |
|---|---|
| K1-I5 (still open) | Recompute the per-file numbers as permalink counts, not line counts: `rg --count-matches`, and say on which basis. The sentence that every occurrence sits on its own line is false for five files (for example `src/core/windows_actions.rs`, 31 links on 27 lines). The total is 184 links, not 164, and the hand-off list to the book sync names 11 links where 12 exist (`book/src/overview.md` carries two links into `windows_actions.rs`, at `:21`). |
| K2-I1 | R22 is a direct `carry_out` call, but `carry_out` is `pub(super)` (`src/hook/keyboard_hook_callback.rs:312`) while the bench is `crate::bench`, so C1 cannot compile under its own invariant "no product code changes", P does not exist and the lane's only action-path gate cannot be computed. State the mechanism: make `carry_out` `pub(crate)` in C1 as a visibility-only change, say in C1's invariant that the parent tree differs from P only in bench code and in that visibility, and keep R22's P measured on the parent with that change in place. An equivalent mechanism is acceptable if the cut shows that P exists and R22's P can be measured on the parent. |
| K2-M1 | Section 4's count of the module's `unsafe` blocks is three, as Revision 1, D4 and checklist item 13 say. |
| K2-M2 | A decision defines `send_mask`, and section 6's inventory lists it. The `CHANGELOG.md` row of section 6 names C8 as well, which writes a CHANGELOG entry. |
| K2-M3 | D12 item 3 and C2 name all three watchdog scans: the third is `the_watchdog_injects_no_input` (`src/hook/watchdog/mod.rs:2849`), which uses both helpers C2 deletes, so C2 compiles in that file. |
| K2-M4 | One representation for the scan table, stated once: the value type, how an `0xE1` code is stored, and how the extended flag is derived. `ScanEntry::ZERO`, `[u16; 256]`, `-> u16` and the 24-bit `0xE11D45` must not all stand. C6's documented-value assertion for Pause must be writable, and a truncation must not be absorbed as a machine disagreement. |
| K2-M5 | `book/src/architecture.md:30`'s permalink `#L1-L15` covers only the module doc; the declarations are at `src/platform/mod.rs:16-22` (`:17-23` after the lane). The row is re-pinned to the range that covers the declarations after the lane, and since the lane edits that line, the prose list gains `message_loop.rs`, which it already omits. |

# Rulings of the orchestrator: critique round 3

Critique: `critique_r3.md` (185 lines), `Critical 0 / Important 1 / Minor 2`. Six of the seven round-2 items are closed (K1-I5, K2-M1 to K2-M5); the architect's `#L17-L24` is right and
my ruling's `:17-23` was off by one. The three remaining items are single sentences. The architect patches them, the orchestrator verifies the three places itself, and no fourth
critique round is run. All three are accepted as requirements.

| ID | Ruling |
|---|---|
| K2-I1 (still open) | C1's own Files (`cut.md:716`), What and Invariant (`:718`) still say "bench only / no product code changes" while D16 and section 6 state the `pub(crate)` widening of `carry_out` and P = `master` + C1. C1's Files, What and Invariant are corrected to name the one-word visibility change, so that C1 as written compiles for R22. |
| K3-M1 | D15's hand-off summary (`cut.md:553`) says "the 11 permalinks"; the enumeration, R-16 and Q4 say 12. One number changes. |
| K3-M2 | D7's second-machine rule (`cut.md:342`) reconciles the developer's and the tester's machines and names CI, but leaves a CI-only disagreement with no stated path while an ignored test, a weakened assertion and a red test at C6 are all forbidden. State the path: one CI run of the new test on the branch after C6, or a statement in the cut that the asserted values do not depend on the OS build or the keyboard layout by documentation rather than by measurement. |

# Rulings of the orchestrator: review round 1 of the implementation

Review: `review_r1.md` (611 lines), `CHANGES REQUESTED -- Critical 0 / Important 2 / Minor 4`. The record form is right: `wVk` plus `wScan` without `KEYEVENTF_SCANCODE` is what the PowerToys documentation describes, and `wVk = 0` is not required and would make the mask `0xE8` unsendable. The scout claim of an inverted message in `src/hook/main_thread.rs:1094-1097` is refuted by the reviewer. One finding changes the design and goes back to the architect.

| ID | Ruling |
|---|---|
| R1-I1 (Important, C6/C9) | The rule "flag from the high byte" is not enough on this OS build: `MapVirtualKeyW(VK_LEFT/INSERT/HOME/DELETE, MAPVK_VK_TO_VSC_EX)` returns `0x004B/0x0052/0x0047/0x0053` without the `0xE0` prefix, for `0x4090409` and for the Russian layout through `MapVirtualKeyExW`, so ten navigation keys never get `KEYEVENTF_EXTENDEDKEY` and the roadmap criterion "Left down (extended)" is not met (`src/platform/input.rs:168-177`). Design change: the architect revises D6/D7 with a new decision D17 that states (1) the exact rule -- the flag and the `0xE0` prefix in `wScan` for the keys on the documented Microsoft list whenever `MapVirtualKeyW` gives no prefix, (2) the `0xE1` Pause case, (3) the mask `0xE8`, (4) Unicode records, (5) the table representation, (6) what the read-only test asserts, (7) the cost on the hook path. The developer implements it as a follow-up commit. `book/src/audit.md:680`, line 38 of `known-issues.md` and `CHANGELOG.md` say exactly what the code does. |
| R1-I2 (Important, C9) | Restore the caveat of line 103 about the scan code of the Insert key and `Shift+Insert` (MC6), and correct `book/src/config/actions.md:358`, which promises a scan code. |
| R1-M1 | The attribution to the keyboard layout is wrong; the cause is the OS build. Correct the test comment, `book/src/config/keys.md:226` and `impl.md:144`/`:177`. This removes the premise of FU-I2 for these ten keys. |
| R1-M2 | `push_mask` gets a capacity check (`src/platform/input.rs:74-85`). |
| R1-M3 | Merge step of the orchestrator: line 34 of `known-issues.md` names the branch `fix/input-module`; it names the merge commit. |
| R1-M4 | With D17 the flag assertion no longer depends on the OS build; raw values stay only where the rule guarantees them. |

Process: the architect writes D17 into the cut as a revision section (no change to the repository tree), the developer lands the follow-up commits, then reviewer round 2, tester round 2 and the analyst verdict run against the new HEAD. The tester verdict on the current HEAD is kept as evidence; if D17 adds work on the hook path, R21 and R22 are measured again on the new HEAD.

# Rulings of the orchestrator: questions of Revision 4 (D17)

The architect revised the cut to 1333 lines (`cut.md:948-1332`, Revision 4). The orchestrator checked the two anchors that decide Q10: `book/src/roadmap.md:711` names "the arrows, Ins, Del, Home, End, PgUp, PgDn, RCtrl, RAlt, Win and Apps" and has no Print Screen, while `phase-3/scope/3.1-input.md:474-479` (A3) names PrintScreen. The repository tree is untouched (`fix/input-module` at `d38260a`, clean). All three questions are technical forks inside the approved scope, so the orchestrator decides them; none reopens an owner decision.

| ID | Ruling |
|---|---|
| Q8 | Ruled as recommended: `wScan` stays the low byte and `KEYEVENTF_EXTENDEDKEY` carries the prefix. Writing `0xE0` into the high byte of `wScan` without `KEYEVENTF_SCANCODE` is unverified, because no agent may inject input; it becomes an owner manual check only if the owner ever asks for it, never a code change made on a guess. |
| Q9 | Ruled as recommended: the flag follows the OS prefix **or** the documented list (D17 as written). On this build the two agree for all 26 prefixed keys, and keeping the OS prefix means no key loses a flag the OS gives on another build. |
| Q10 | Ruled as recommended: the deviation from scope A3 is accepted. Print Screen is not in `EXTENDED_KEYS`, because prefixing the OS's `0x0054` yields `0xE054`, which this build's reverse mapping cannot map in modes 1 and 3, and replacing the OS scan code with the documented `0x37` would add a second source of truth that D6 rejects. The roadmap's own criterion is met in full; the residual is FU-I5, and the scope file A3 is corrected on the next sync of the phase-3 scope documents, not silently. |

Rulings on the fix round: C10, C11 and C12 as planned in Revision 4, one coherent item each, red-first, no amend. R1-M3 stays with the merge step. The bench rows R21 and R22 are measured again on the new HEAD, with the gate `H R22 p50 <= P R22 p50 + H R21 p50` and P = `master` + C1 unchanged. The tester verdict on `d38260a` stays as evidence of the round-1 implementation.

# Rulings of the orchestrator: test round 1

Test: `test_r1.md` (483 lines), verdict `RED`. The gate is green on `d38260a` (fmt 0, check 0, clippy 0, lib 1097 passed / 0 failed / 12 ignored, ipc 7), 5 of 5 red-firsts replay red on their parents and green on HEAD, the D16 bound is met (H R22 p50 0.000 us <= P R22 p50 0.050 us + H R21 p50 0.000 us) and the book builds. Fourteen of the fifteen named mutations are caught; M10 is not. The orchestrator read the two sites the findings name (`src/hook/main_thread.rs:1050-1096` and the three `fn_lines` call sites of `src/hook/watchdog/mod.rs:2855-2931`) and confirms F1 and F2 as stated.

| ID | Ruling |
|---|---|
| F1 (RED) | The three watchdog scans (`no_key_data_leaves_the_raw_input_read`, `the_watchdog_injects_no_input`, `the_buffered_read_answers_through_the_method_that_clears_its_buffer`) can be reverted to the pre-C2 raw-line form with the whole suite green. This is fixed in the lane, not accepted: a new commit C12 `Scan: the watchdog's three scans are pinned to the code reader` adds the pin. Acceptance is behavioural: with each of the tester's three mutations M10, M10a and M10b applied in turn, the new test fails with a message that names the site; with the sites as they are, it passes. The red evidence of all three goes under `logs/`, the mutations are reverted and never committed. The pin must not weaken, replace or bypass the three scans, must not add a dependency, and must not touch the hook path. The developer chooses the mechanism; if no mechanism can make all three mutations fail, he stops and reports it instead of landing a weaker test. |
| F2 (Minor) | **Withdrawn: the finding is refuted.** `assert!(cond, msg)` prints `msg` when `cond` is false, so "the RCtrl key-down carries no extended flag" at `src/hook/main_thread.rs:1093-1096` is the correct failure text for an assertion that checks the flag is set, exactly as the reviewer wrote (`review_r1.md:577-580`). The tester read the message as a statement of what the record carries. No change is made, in C10 or anywhere else; the developer was steered before he could act on it. |
| F3 (Minor) | Same defect as R1-M2, already in the fix round as C11. |
| F4 (Minor) | Same defect as R1-M4; D17 removes the dependency on the OS build, as ruled above. The cut's K3-M2 path (one CI run after C6) is no longer needed for the flag assertion. |
| F5 (Observation) | `carry_out`'s overflow loop terminates only because `send_counted` empties the batch. C11, which touches `carry_out`, adds the comment that names that dependency. Comment only, no behaviour change, no new assertion on the hook path. |
| F6 (Observation) | The R9 clause of 2.3 D14 and the provisional R16 clause of 2.5 D13 name control trees that do not exist for this lane. Reported as evidence, not as breaches; the standing gates (R9 against R12 + 2 us, R16 against R12 + 20 us) are met with a wide margin. Recorded as FU-I8 for the lane that next times R9. |

The fix round becomes four commits, in this order:

| Commit | Subject | Files |
|---|---|---|
| C10 | `Input: the extended flag follows Microsoft's documented key list` | `src/platform/input.rs`, `src/hook/main_thread.rs`, `CHANGELOG.md` (as Revision 4 says; F2 is withdrawn, so no message change) |
| C11 | `Input: push_mask refuses a batch that has no room for the mask` | `src/platform/input.rs`, `src/hook/keyboard_hook_callback.rs` (as Revision 4 says, plus F5's comment) |
| C12 | `Scan: the watchdog's three scans are pinned to the code reader` | `src/hook/watchdog/mod.rs`, and `src/scan.rs` if the pin lives there (F1) |
| C13 | `Docs: the extended flag in the book, the known issues and the permalinks` | the book pages of Revision 4's C12; its subject and content are unchanged, but it is now the fourth commit and it re-pins the permalinks to the sha of C12, the last code commit, not to C11 |

Because C12 changes files after C11, the permalink job of C13 is recomputed against the final tree: the count of occurrences (`rg --count-matches -F`), the ranges of every file C12 touches, and the statement that no link points outside the range it names. R1-M3 stays with the merge step.

# Rulings of the orchestrator: review round 2 and test round 2

Review: `review_r2.md` (264 lines), `APPROVED -- Critical 0 / Important 0 / Minor 4`. Test: `test_r2.md` (685 lines), `RED`. The gate is green on `dfaf7b5` (lib 1101 passed / 0 failed / 12 ignored, ipc 7), 3 of 3 red-firsts replay red then green, the D16 bound is met (`H R22 p50 0.000 us <= P R22 p50 0.100 us + H R21 p50 0.000 us`), the book builds and the RON harness loads all 15 blocks, but 2 of 20 mutations are uncaught. The orchestrator read `src/hook/main_thread.rs:1089-1094` again and confirms the reading of the assertion message below.

| ID | Ruling |
|---|---|
| R2-F1 (RED, test round 2) | The OS-prefix disjunct of D17 is not pinned: removing it leaves the suite green, because on this build every prefixed key is also on the list, so the two terms cannot be told apart by any real key. Fixed in the lane: C14 adds the test that pins it -- a synthetic `ScanTable` whose `raw[VK_A]` is `0xE01E`, asserting that the OS prefix alone gives the flag to a key off the list. The tester wrote and ran that test in a scratch worktree (it fails under the mutation and passes on HEAD) but could not commit it; its scripts are `<lane>/tools/r2_m9proof.ps1` and `r2_closing_on_head.ps1`. |
| R2-F2 / R2-M3 (Minor, C12) | The pin checks a token, not a use: the decoy M12b (the same ranges plus a dummy `fn_lines(` call) leaves the pin and the whole suite green, and one of the three ranges of the first scan can be reverted alone. Strengthened in C15 as the reviewer proposed: count the `fn_lines(&text,` calls per body (3, 1, 1) and assert that no line of the body pairs `position(` with `trim()`. No production line changes. The limit that a range computed in a helper outside the body is not caught goes into the comment, not into an assertion. |
| R2-F3 (Minor, known) | The mask-retry loop of `carry_out` is unpinned, and it stays so: the loop is unreachable on the current call graph, because `carry_out` creates the batch and pushes the mask first and every other caller pushes into a fresh batch, so replacing the loop with a single call is an equivalent mutation. The guard it protects is pinned by `a_full_batch_takes_no_mask`, and the reviewer read every caller. No test seam is added to the hook path to pin defensive code that no caller can reach. |
| R2-F5 / round-1 F2 | Withdrawn a second time, and this is final: `assert!(cond, msg)` prints `msg` when `cond` is false, so "the RCtrl key-down carries no extended flag" is the correct failure text of an assertion that checks the flag is set. The round-2 reviewer read the same lines and reached the same conclusion. The message is not touched, in this round or later. |
| R2-M1 (Minor, C10) | Fixed in C14: for a key whose documented flag is `false` the module test asserts the rule line only. The rule line still pins "no flag" for those keys on this build, so nothing is weakened, and the claim that the flag assertion does not depend on the OS build becomes true for Print Screen, Pause, NumLock and Enter as well. |
| R2-M2 (Minor, C10) | Fixed in C14: one clause in the comment of `EXTENDED_KEYS` says that the Microsoft table carries a Power row (`0xE05E`) that the list does not hold, that the prose list on the same page does not name Power either, and that the key is unreachable today (no `VK_POWER` in `windows` 0.62.2, no config name, no translation on the measured build). No code change: the raw literal `VIRTUAL_KEY(0x5E)` is not added. |
| R2-M4 (Minor, record) | The two lines of `impl.md` section 6 that D17 made false are corrected in the fix round, and section 6 points at 14.5. |
| R2-F4 / round-1 F6 | Observation, unchanged: the R9 and R16 clauses name control trees of other lanes. Recorded as FU-I8. |

The cut: three statements of D17 are corrected in `cut.md` Revision 5, which the orchestrator appended; the approved text of D1-D17 is not rewritten, and each corrected sentence carries a pointer.

The fix round 2 is two commits, both test-only plus one comment clause:

| Commit | Subject | Files | Red, demonstrated on the parent |
|---|---|---|---|
| C14 | `Input: the table test pins the OS prefix and the rule, not the outcome` | `src/platform/input.rs` (tests and one comment clause) | (1) the OS-prefix disjunct removed at C13: the new test fails with "the OS prefix gives the flag even for a key off the list"; (2) the module test pointed at a synthetic table that prefixes one of the four off-list keys: at C13 the outcome line fails "the record's extended flag is true, expected false", at C14 it passes |
| C15 | `Scan: the watchdog pin counts every range it takes from the code reader` | `src/hook/watchdog/mod.rs` (tests only) | at C14 the decoy M12b and the revert of one range of `no_key_data_leaves_the_raw_input_read` both leave the suite green; at C15 both fail with the site named |

No production line changes in C14 or C15, so the bench of test round 2 on `dfaf7b5` stands for the new HEAD. Test round 3 verifies that with `git diff dfaf7b5..HEAD`, re-runs the gate and the mutations M9, M12b, the per-range revert and the two raw-line sites, and checks the new comment clause. No CHANGELOG entry: neither commit changes behaviour. R1-M3 stays with the merge step.
