ACCEPT - the lane delivers the builder half of roadmap item 3.1 with an automated test behind every acceptance line it owns, the gate is green on HEAD `5c67875`, the last review and test rounds are clean, and the only open items are the merge-step edits of the orchestrator and the owner's manual checks.

# Results analysis: lane p3-3.1-input-module (roadmap item 3.1, "Single input module")

## VERDICT: ACCEPT

The lane delivers the builder half of roadmap item 3.1 with an automated test behind every acceptance
line it owns, the gate is green on HEAD `5c67875`, the last review and test rounds are clean, and the
only open items are the merge-step edits of the orchestrator and the owner's manual checks.

- **Repository:** `C:\projects\switch-rs`, branch `fix/input-module`, HEAD `5c678757a257d0984843c6b2328b3c6cfb4353b8`
  (15 commits C1-C15 over `master` `fc97949`), working tree clean, `master` and `origin/master` untouched.
- **Diff:** 28 files, +2575/-794 (`git diff --stat master...HEAD`).
- **Scope:** the builder half of item 3.1 (one injection module, scan codes, the extended flag, `Text`
  newlines, the mask in one call). The held-modifier half, the `(Left, [LAlt])` line of the roadmap's
  Acceptance, belongs to lane 5 `p3-3.1-held-modifiers` (ruling Q7 of `rulings.md`).
- **Verdict basis:** the tester's round-3 gate on exactly `5c67875` (test_r3.md §1), the D16 bench bound
  met in both rounds, the last reviewer verdict `APPROVED (0/0/4)`, the last tester verdict `GREEN`,
  and the tree read by me. The analyst did **not** re-run the gate: the brief forbids building and
  testing (see "What nobody verified").

## 1. Acceptance

### 1.1 The roadmap item's Acceptance list (`book/src/roadmap.md:711`)

| # | Criterion | Evidence | Status |
|---|---|---|---|
| 1 | `rg "SendInput(" src` finds one place | `platform::input::tests::the_input_module_is_the_only_injection_site` (src/platform/input.rs:641-700): scans every file of `src` and expects exactly one `SendInput(`, one `KEYBDINPUT {`, one `MapVirtualKeyW(`, one `force_real_send`, and the sentinel only in `src/core/constants.rs` and `src/platform/input.rs`. Red at C3 with the five expected lines (`impl.md` §3, `logs/c3-red.log`), green from C4 | **met** |
| 2 | `(Left, [LAlt])` builds LAlt up, Left down (extended), Left up (extended), LAlt down, E8 down, E8 up | The LAlt half is lane 5 (ruling Q7). This lane delivers the other half - one batch `[E8 down, E8 up, Left down, Left up]` - pinned by `hook::keyboard_hook_callback::tests::carry_out_sends_the_mask_and_the_first_key_in_one_batch`, and "Left down (extended)" by `hook::main_thread::tests::every_key_record_carries_its_scan_code_and_the_extended_flag` (red at C6: "the Left key-down's wScan is 0, expected 0x4B", `logs/c6-red.log`) | **part 1 met, part 2 out of scope** (lane 5) |
| 3 | `Alt+J -> PressKey("Left")` moves the cursor in Notepad | Manual check M2 of `impl.md` §10 and MC6 (known-issues row 103). No agent ran it; the ignored test `the_menu_mask_key_is_inserted_into_the_input_stream` is the owner's | **manual, not verified** |

### 1.2 The scope file's A1-A10 (`phase-3/scope/3.1-input.md:470-490`)

| # | Criterion | Evidence | Status |
|---|---|---|---|
| A1 | one injection site, `KEYBDINPUT {` only in the module, the sentinel only in `constants.rs` and the module | the scan test of row 1 above (five tokens, one expected site each) | **met** |
| A2 | `PressKey(Left)` builds `[Left down, Left up]`, `wScan` 0x4B, extended flag on both, `KEYEVENTF_KEYUP` on the second, `time` 0, sentinel on both | `every_key_record_carries_its_scan_code_and_the_extended_flag` (src/hook/main_thread.rs): `wScan` 0x4B, the flag, `KEYUP`, and the sentinel and `time` in the table test `the_table_holds_the_scan_codes_of_the_layout_independent_keys` (src/platform/input.rs:869-940) | **met** |
| A3 | the extended flag for the named keys, never for the others, Pause without a flag, NumLock and the media keys pinned as measured | The read-only table test (39 keys) pins Microsoft's documented low byte and the flag per key; the rule of D17 (the OS `0xE0` prefix **or** Microsoft's list) makes the flag assertion build-independent; C14 added `the_os_prefix_sets_the_flag_for_a_key_that_is_not_on_the_list` | **met, with one ruled deviation**: Print Screen is not on the list (ruling Q10). Scope A3 names PrintScreen, the roadmap's own list (roadmap.md:711) does not; the code keeps the OS's `0x0054` and gives no flag. The scope file's A3 must be corrected at the next sync of the phase-3 scope documents, not silently (ruling Q10) |
| A4 | the mask is 0xE8 down then up, the table's scan code (expected 0), no flag, the sentinel | `a_record_without_a_scan_code_never_carries_the_extended_flag` (src/platform/input.rs:977-1010): the mask's `wScan` is 0, no flag, sentinel on every record | **met** |
| A5 | `Text("a\nb\tc\r\nd")` builds unicode a, Enter, unicode b, Tab, unicode c, Enter, unicode d | `text_strokes_presses_enter_and_tab_and_keeps_the_order_of_the_text` (src/platform/input.rs:1051) - the exact string, plus a lone `\r`, a trailing `\r\n`, a surrogate pair, an empty text; and `data::sequence::tests::type_text_presses_enter_for_a_newline` (red at C7) | **met** |
| A6 | `carry_out` of a masked decision records `[E8 down, E8 up, Left down, Left up]`, then the PostMessage, then `[Home down, Home up]` | `carry_out_sends_the_mask_and_the_first_key_in_one_batch` plus the posted-message order test (impl.md §4.4) | **met** |
| A7 | a short count bumps its counter once, through the seam | `a_short_batch_bumps_the_counter_of_each_kind_it_carried` | **met** (counted, not repaired: FU-I1) |
| A8 | no heap allocation on the hook path | `Batch` is `[Stroke; 16]` on the frame, `send_counted` fills `[MaybeUninit<INPUT>; 16]` on the frame (src/platform/input.rs:47-120, :337-365); the heap vectors are on the action executor (`text_strokes`, `combo_events`, `unreleased_keys`); bench row R21: mean 0.026 us, p50 0.000 us | **met** |
| A9 | the bench rows R19, R19v, R20 and the new R21, R21v, R22 | R21v and R22 added in C1, R21 in C8; D16 met in both rounds (section 3); the standing rules of the other lanes' cuts are met row by row (test_r2.md §4.2) | **met** |
| A10 | the manual checks: `PressKey("Up")` in RDP/Hyper-V, `PressKey("RAlt")` as AltGr, `Text("a\nb")` in Notepad, the mask test | M4, M2/MC6, M3 and the ignored test M1 - all the owner's, none run by an agent | **manual, not verified** |

### 1.3 What the lane delivers and what it does not

- **Delivers:** one module (`src/platform/input.rs`) that is the only writer of a `KEYBDINPUT` and the only
  caller of `SendInput`; the scan code of every synthesized key; the extended flag by D17's rule; the
  mask key in the same `SendInput` as the first key press of its decision; `\n`/\r`/\r\n` as Enter and
  `\t` as Tab; the one counter per kind of short batch; the sentinel on every record.
- **Does not deliver (and says so):** the release of the physically held modifiers around the output
  (the `(Left, [LAlt])` line, known issue 30/35/68/75, lane 5); the app-level half of KS-36 (RDP, VM,
  games, AltGr - the owner's M4); the repair of a short batch (FU-I1); the raw stroke (FU-I4); the
  per-layout table (FU-I2); the `VK_POWER` key (unreachable, R2-M2); Print Screen's extended flag (Q10).

## 2. Closure of every finding of every round

| ID | Severity | Round | Status | Evidence that closes it |
|---|---|---|---|---|
| R1-I1 | Important | review 1 | **closed** | D17 (cut Revision 4) and C10 `52ba547`: the list `EXTENDED_KEYS` (src/platform/input.rs:172-211) and the rule in `input_of` (:246-256) give the ten navigation keys the flag where the OS gives no prefix; `the_table_holds_the_scan_codes_of_the_layout_independent_keys` and `the_extended_key_index_agrees_with_the_documented_list` pin it; the two status lines (book/src/audit.md:680, book/src/config/known-issues.md:82) carry the same wording (ruling K1-M12). C10's red: `logs/c10-red.log`; the tester's re-proof on HEAD: test_r3.md §4 |
| R1-I2 | Important | review 1 | **closed** | The caveat of known-issues row 103 is back ("whether `Shift+Insert` pastes in every terminal is not verified (manual check MC6)", book/src/config/known-issues.md:171) and book/src/config/actions.md:358 no longer promises a scan code - it now lists the limits of rows 93 to 106 |
| R1-M1 | Minor | review 1 | **closed** | The cause is the Windows build, not the layout: book/src/config/keys.md:226 ("on the Windows build this page was measured on (10.0.26300)"), the test's doc comment, and impl.md:179. The layout is not switched to find out more |
| R1-M2 | Minor | review 1 | **closed** | C11 `3edcd0f`: `push_mask` refuses a batch with no room (src/platform/input.rs:74-85, `if self.len + 2 > BATCH_CAPACITY { return false; }`). Red: "index out of bounds: the len is 16 but the index is 16" (`logs/c11-red.log`); the guard is pinned by `a_full_batch_takes_no_mask` |
| R1-M3 | Minor | review 1 | **open - the merge step, the orchestrator** | book/src/config/known-issues.md:78 row 34 still links the branch: `[`fix/input-module`](https://github.com/bluesteelll/key-switch-rs/commit/fix/input-module)`. The legend of that page (:11) promises the merge commit. Exact edit in section 8.1 |
| R1-M4 | Minor | review 1 | **closed** | With D17 the flag no longer depends on the OS build; the raw values stay only where the rule guarantees them. The residual (the documented low byte of the machine's `MapVirtualKeyW`) is reported by the test's own message, "wScan is ..., Microsoft's table gives ..." |
| F1 | RED | test 1 | **closed** | C12 `6381f59` (the pin) and C15 `5c67875` (the pin strengthened): the three watchdog scans must take every range from `scan::fn_lines` (counts 3, 1, 1) and may not compute a range on raw lines. Reds: M10, M10a, M10b (`logs/c12-m10*.log`); the tester's round-3 mutations R3-M5, R3-M6, R3-M7, R3-M8, R3-M10 all fail with the site named (test_r3.md §3) |
| F2 | Minor | test 1 | **withdrawn, final** | Refuted by the orchestrator twice (ruling F2 and R2-F5/F2): `assert!(cond, msg)` prints `msg` when `cond` is false, so "the Left key-down carries no extended flag" is the correct failure text of an assertion that checks the flag is set. Not raised here |
| F3 | Minor | test 1 | **closed** | The same defect as R1-M2, closed by C11 |
| F4 | Minor | test 1 | **closed** | The same defect as R1-M4; D17 removes the dependency on the OS build for the flag (ruling F4) |
| F5 | Observation | test 1 | **closed by documentation** | The comment at src/hook/keyboard_hook_callback.rs:345-346 names the dependency of the overflow loop on `send_counted` emptying the batch. Comment only |
| F6 | Observation | test 1 | **open as FU-I8** | The R9 and R16 clauses name control trees of other lanes; the standing bounds are met with a wide margin (R9 0.150 us against 2.100 us, R16 1.450 us against 20.100 us) |
| R2-M1 | Minor | review 2 | **closed** | C14 `0a2819a`: the outcome line is asserted only for the keys of Microsoft's list; for a key whose documented flag is `false` the rule line is the assertion (src/platform/input.rs:898-910). The tester substituted a synthetic prefixed table for all four keys: HEAD passes, the parent `dfaf7b5` fails (test_r3.md §4) |
| R2-M2 | Minor | review 2 | **closed** | One clause in the doc comment of `EXTENDED_KEYS` (src/platform/input.rs:163-173): Microsoft's table carries a Power row (`0xE05E`) the list does not hold, the prose list does not name Power either, and the key is unreachable today. The tester checked all three claims (test_r3.md §5). The raw literal `VIRTUAL_KEY(0x5E)` is not added |
| R2-M3 | Minor | review 2 | **closed** | C15: the pin counts the `fn_lines(&text,` calls per body (3, 1, 1) and forbids the raw-line idiom in the same body (src/hook/watchdog/mod.rs:2874-2887). The decoy M12b and a per-range revert both fail (R3-M5, R3-M6) |
| R2-M4 | Minor | review 2 | **closed in substance** | impl.md:144 points at 14.5, which names what D17 supersedes; the "Flag the lane sends" column and the cause sentence are corrected (impl.md:150-179). The one bullet that still describes the C6 state (impl.md:175, `PressKey("Left")` without the flag) is named by the header at impl.md:144 as "the state at C6" |
| R2-F1 | RED | test 2 | **closed** | C14's new test `the_os_prefix_sets_the_flag_for_a_key_that_is_not_on_the_list` (src/platform/input.rs:924-944) with a synthetic table `raw[VK_A] = 0xE01E`; mutation R3-M1 fails it with "the OS prefix gives the flag even for a key off the list" (test_r3.md §3) |
| R2-F2 | Minor | test 2 | **closed** | With R2-M3 by C15; the tester's own decoy R3-M10 (three dummy calls, raw ranges) is caught by the second rule |
| R2-F3 | Minor | test 2 | **accepted by ruling** | The mask-retry loop of `carry_out` is unreachable on the current call graph, so replacing it with one call is an equivalent mutation; the guard it protects is pinned by `a_full_batch_takes_no_mask`. The mutation R3-M9 stays green on purpose (test_r3.md §3) |
| R2-F4 | Observation | test 2 | **open as FU-I8** | Unchanged from F6 |
| R2-F5 | Minor | test 2 | **withdrawn, final** | The same as F2 |

Nothing of round 1 or round 2 is open on the tree except R1-M3, which is the merge step by ruling.

## 3. The bench (counted apart, never a pass)

The D16 gate is `H R22 p50 <= P R22 p50 + H R21 p50`, the median of the runs' p50s on each tree
(`cut.md` D16). P is `1130882` (`master` + C1) in both rounds; it never changes.

### 3.1 Round 1, on `d38260a`, six runs per tree

| Quantity | Median of six | The six p50s | Source |
|---|---|---|---|
| P R22 p50 | 0.050 us | 0.100, 0.000, 0.000, 0.000, 0.100, 0.100 | bench/P-run1..6.md |
| H R22 p50 | 0.000 us | 0.000, 0.000, 0.000, 0.100, 0.000, 0.100 | bench/H-run1..6.md |
| H R21 p50 (evidence) | 0.000 us | 0.000 in every run | bench/H-run1..6.md |

0.000 <= 0.050 + 0.000 = 0.050 - **MET**. I recomputed the medians from the raw run files; they are the
tester's numbers (test_r1.md §4.1).

### 3.2 Round 2, on `dfaf7b5`, four runs per tree

| Quantity | Median of four | The four p50s | Source |
|---|---|---|---|
| P R22 p50 | 0.100 us | 0.100, 0.100, 0.100, 0.100 | bench/r2-P-run1..4.md |
| H R22 p50 | 0.000 us | 0.000, 0.000, 0.000, 0.000 | bench/r2-H-run1..4.md |
| H R21 p50 (evidence) | 0.000 us | 0.000 in every run | bench/r2-H-run1..4.md |

0.000 <= 0.100 + 0.000 = 0.100 - **MET**. The caveat the tester states plainly holds: the gated row's
p50 is quantised at 0.1 us, so the bound is met by a whole quantum (test_r2.md §4.1).

### 3.3 What moved, and what cannot be evaluated

- **Moved:** R21v, the probe row, p50 0.280 -> 0.279 (no gate). R22's P median 0.050 -> 0.100, one
  quantum up, on the control tree, which is the same commit in both rounds - measurement noise.
  R27 2.250 -> 2.800 and R27l 2.550 -> 2.850 (H), R28 2.350 -> 2.150, R16 1.400 -> 1.450, and the
  R6/* lateness rows, whose round-1 numbers were taken while the machine was busy. No row breaches its
  rule (test_r2.md §4.2-4.3).
- **Cannot be evaluated:** R9 (2.3 D14 names that lane's own control tree C11; with P substituted the
  clause reads 0.150 <= 0.050, which no measurement satisfies at the 0.1 us quantum) and the
  provisional first clause of R16 (2.5 D13 needs an N tree). The standing bounds are met with a wide
  margin: R9 0.150 <= R12 + 2 us = 2.100, R16 1.450 <= R12 + 20 us = 20.100. Recorded as FU-I8.
- **Why the round-2 measurement stands for `5c67875`:** the tester classified all twelve hunks of
  `git diff dfaf7b5..5c67875` (test_r3.md §2): nine inside a `#[cfg(test)] mod tests`, three comment
  hunks, **no production statement**, no book file, no `CHANGELOG.md`, no `src/bench.rs`. The
  developer's own scope check agrees: 0 added lines outside the tests modules that are not comments
  (impl.md §15.1). A bench row that times the record build cannot change.

## 4. The gate

### 4.1 The developer's numbers, per commit (impl.md §2, §14, §15)

| Commit | sha | fmt | clippy | test (lib passed / failed / ignored) |
|---|---|---|---|---|
| C1 | `1130882` | 0 | 0 | 1069 / 0 / 12 |
| C2 | `eae9dff` | 0 | 0 | 1070 / 0 / 12 |
| C3 | `6e61758` | 0 | 0 | declared red: 1071 / **1** / 12 |
| C4 | `35b0920` | 0 | 0 | 1081 / 0 / 12 |
| C5 | `b76df14` | 0 | 0 | 1088 / 0 / 12 |
| C6 | `cf749c9` | 0 | 0 | 1092 / 0 / 12 |
| C7 | `d3925bc` | 0 | 0 | 1097 / 0 / 12 |
| C8 | `8178926` | 0 | 0 | 1097 / 0 / 12 |
| C9 | `d38260a` | 0 | 0 | 1097 / 0 / 12 (+ mdbook 0) |
| C10 | `52ba547` | 0 | 0 | 1099 / 0 / 12 |
| C11 | `3edcd0f` | 0 | 0 | 1100 / 0 / 12 |
| C12 | `6381f59` | 0 | 0 | 1101 / 0 / 12 |
| C13 | `dfaf7b5` | 0 | 0 | 1101 / 0 / 12 (+ mdbook 0) |
| C14 | `0a2819a` | 0 | 0 | 1102 / 0 / 12 |
| C15 | `5c67875` | 0 | 0 | 1102 / 0 / 12 |

### 4.2 The three test rounds

| Round | Tree | Verdict | Gate |
|---|---|---|---|
| 1 | `d38260a` | RED (M10 uncaught) | fmt 0, check 0, clippy 0, lib 1097 / 0 / 12, ipc 7; the book builds; 5 of 5 red-firsts replay red then green |
| 2 | `dfaf7b5` | RED (M9, M11 uncaught, M12b bypass) | fmt 0, check 0, clippy 0, lib 1101 / 0 / 12, ipc 7; the book builds; 3 of 3 red-firsts replay red then green |
| 3 | `5c67875` | **GREEN, no findings** | fmt 0, check 0, clippy 0, lib 1102 / 0 / 12, ipc 7 / 0 / 0, release build 0; the book builds (test_r3.md §1, §6) |

### 4.3 The count against master

`master` `fc97949` (lane 3's merge commit): lib 1069 / 0 / 12, ipc 7
(`p3-3.2-seq-chord-matching/merge.md`). HEAD is 1102, so +33. The diff adds 37 `#[test]`
attributes and removes 4: three tests moved to `src/platform/input.rs` (`is_modifier_classifies_correctly`,
`the_key_ups_left_after_a_cut_short_combo`, the manual mask test) and one (`the_paste_adds_no_injection_site`)
is subsumed by the lane-wide injection scan, which covers `src/core/executor/paste.rs` and
`src/data/paste.rs` as well. The number of ignored tests is 12 at master and 12 at HEAD, and the one
moved ignore keeps a `manual:` reason. **No test was weakened, deleted or newly ignored.**

### 4.4 What the evidence does not cover

The analyst's own run: `cargo fmt --check` at `5c67875` - exit 0. The brief forbids building and
testing for the analyst, so clippy and `cargo test` are the tester's measurements (test_r3.md §1),
not mine. Everything else in section 9.

## 5. Deviations and their standing

| Deviation | Where | Standing |
|---|---|---|
| Print Screen gets no extended flag, although scope A3 asks for it | ruling Q10; src/platform/input.rs (the list holds 36 keys, Print Screen is not one of them) | **Accepted by ruling.** The roadmap's own list (roadmap.md:711) does not name Print Screen, so the roadmap criterion is met in full; the scope file's A3 is to be corrected at the next sync of the phase-3 scope documents, not silently. Residual: FU-I5. The reason is technical: prefixing the OS's `0x0054` gives `0xE054`, which this build's reverse mapping cannot map in modes 1 and 3, and replacing the OS value with the documented `0x37` would be a second source of truth that D6 rejects |
| `VK_POWER` is not in the list | the doc comment at src/platform/input.rs:163-173 | **Documented and verified** by the tester (test_r3.md §5): no `VK_POWER` in windows 0.62.2, no config name, and `MapVirtualKeyW(0x5E)` gives no scan code on the measured build. No code change, no raw literal |
| The lane's own record corrections (impl.md §7 items 1-14, §14.4 items 1-8, §15.3 items 1-5) | impl.md | All recorded by the developer; none of them changes the tree. The one that still reads oddly is impl.md:175 (the C6 state of `PressKey("Left")`), which the header at impl.md:144 points at 14.5 |
| The commit trailer names `MiniMax-M4 5.5` | every commit | The lane's own model, as CLAUDE.md asks. All 15 commits carry one `Co-Authored-By: Claude MiniMax-M4 5.5 <noreply@anthropic.com>` trailer |
| C5's red differed from the predicted one; C4 moved work C6 was to do; C5 deleted `dispatch`; C6 corrected the expected scan codes; C9 re-pinned five default-config ranges; C13 re-derived 94 ranges instead of 93 | impl.md §7, §14.4 | Declared, each with its reason. None is a defect in the tree |
| A book sentence is one-directional where the code is a disjunction | book/src/config/keys.md:226: "The extended-key flag follows Microsoft's documented list, **not** the OS's prefix" | **Minor, for the book sync.** The rule is the OS prefix **or** Microsoft's list (src/platform/input.rs:246-256, and the doc comment of the same function at :226-233 of the permalinked file), and C14's new test pins the OS-prefix term. On the measured build the two agree for all 26 prefixed keys, so no reader sees a difference. The page qualifies the sentence with "on the Windows build this page was measured on" |

## 6. Follow-ups (`phase-3/follow-ups.md`, which I do not edit)

The file already carries FU-I1 to FU-I5, FU-I7 and FU-I8 with the lane-4 wording; FU-S1 names lane 4 as
its owner. Only FU-S1 changes.

| ID | What the orchestrator should write | Owner |
|---|---|---|
| FU-S1 | **CLOSED** in lane 4 by C2 `eae9dff`: the three line-based scans read code, not lines - the shared helpers are in `src/scan.rs`, and the hook callback's two scans use `code_lines` + `production_lines` (src/hook/keyboard_hook_callback.rs:1944, :1985), `src/system/system_function.rs:360` and `src/hook/watchdog/mod.rs:2963-2995` use `scan::fn_lines`. The watchdog's three scans are pinned to the code reader by C12 `6381f59` and C15 `5c67875` (the call count 3, 1, 1 and the ban on the raw-line idiom) | closed |
| FU-I1 | **stays open, unchanged.** The lane counts a short batch once and does not repair it (scope A7) | `p3-3.1-held-modifiers` if it touches the hook path's input, otherwise the next lane that does |
| FU-I2 | **stays open, re-scoped as the file already says**: the premise is ruled out for the ten navigation keys (D17); it stays for character keys after a layout switch while the daemon runs | a later lane; an owner decision on whether it is wanted |
| FU-I3 | **stays open, unchanged** (the file's text is already the corrected one: `wScan` `0x1D`, not NumLock's `0x45`) | the lane that adds the raw stroke (FU-I4), or the owner through M7 |
| FU-I4 | **stays open, unchanged**: the raw stroke for new feature 5 | the feature 5 lane |
| FU-I5 | **stays open, re-scoped as the file already says**: Print Screen (`0x0054` against the documented `0xE037`) and Pause (`0xE11D` against `0xE11D45`) | the lane that next touches the table, or the owner through M4, M7 and M8 |
| FU-I7 | **stays open, unchanged**: a build that prefixes a key Microsoft's list does not name | the lane that next touches the table |
| FU-I8 | **stays open, unchanged**: the R9 and R16 clauses name control trees of other lanes | the lane that next times R9, with the results-analyst |

The file's FU-I5 and FU-I7 rows are already the re-scoped ones; nothing else in the file names lane 4.

## 7. Manual checks for the owner

No agent ran any of these; none counts as a pass. The lane's own list is impl.md §10 (M1-M8); MC6 is
known-issues row 103.

| # | Check | How | Why it matters here |
|---|---|---|---|
| M1 | the menu mask key still reaches the input stream | the ignored test `platform::input::tests::the_menu_mask_key_is_inserted_into_the_input_stream`, run by hand with `--ignored` while Notepad has the focus: 2 of 2 records, nothing typed, no menu opens | **yes** - the test moved into the new module and the mask now shares one `SendInput` with the first key press |
| M2 | the roadmap's own line: `Alt+J` bound to `PressKey("Left")` | in Notepad the cursor moves and no menu bar opens when Alt goes up | **yes** - the roadmap's third Acceptance line |
| M3 | the `Text` fix | `Text("a\nb")` gives two lines in Notepad; `Text("a\tb")` moves the focus in a form; `\r\n` gives one line break, not two | **yes** - known issue 34, the `Text` half of the lane |
| M4 | KS-36's app-level half | `PressKey("Up")` in an RDP or Hyper-V window with NumLock on moves up; `PressKey("RAlt")` acts as AltGr on a `KLLF_ALTGR` layout | **yes, the one that matters most** - no unit test can see what a consumer does with the scan code |
| M5 | the two counters after a minute of ordinary use | the next `[WARN] counters since the last report:` line reads `menu_mask_short=0 key_press_short=0` | **yes** - the two counters changed their meaning (a batch, not a key) |
| M6 | the real hook's latency | hold `Alt+J` bound to `PressKey("Left")` for 2 s and read `longest_callback_us` before and after the lane | **yes** - the module is on the hook path; the bench measures the build, not the callback |
| M7 | the Pause residual (FU-I3) | `PressKey("Pause")` into a program that shows scan codes | **yes** - on this machine the expected value is `wScan = 0x1D`, no flag |
| M8 | the layout residual (FU-I2) | switch the keyboard layout while the daemon runs, then `PressKey` a letter into a program that shows scan codes | **yes** - the table is read once at start-up |
| MC6 | `Shift+Insert` pastes in every terminal | known-issues row 103 | **yes** - the paste keystroke's scan code and flag are new |

The other eleven ignored tests are the bench (counted apart) and ten pre-existing manual checks of other
lanes: `core::executor::tests::the_win32_runner_opens_a_url`, `core::executor::tests::the_win32_runner_types_a_text`,
`engine::scenarios::manual_checks::m1_scrolllock_then_ctrl_s_switches_the_layout`,
`engine::scenarios::manual_checks::m2_holding_scrolllock_and_typing_x_types_x`,
`engine::scenarios::manual_checks::m3_scrolllock_then_ctrl_shift_s_opens_save_as`,
`hook::ipc_server::tests::hold_the_daemon_pipe_name_for_a_manual_start`,
`platform::desktop::tests::input_is_on_this_desktop_while_a_human_uses_it`,
`platform::focus::tests::a_save_as_dialog_reads_as_a_dialog_with_a_focused_control`,
`platform::foreground::tests::the_foreground_cache_names_the_focused_notepad`,
`system::registry::tests::live_registry_with_the_language_hotkey_not_assigned_has_no_combination`.
Only the first of these eleven - the menu mask test - belongs to this lane's code; the other ten predate it
and are the owner's from earlier lanes. Total: 12 ignored, 11 of them manual, none run.

## 8. The merge-step checklist

The precedent is lane 3 (`p3-3.2-seq-chord-matching/merge.md`): the merge is `git merge --no-ff`, then a
second, documentation-only commit on `master` that fixes the links the branch cannot fix itself, then the
gate on the merge commit and on the final tree, then the push.

### 8.1 The merge itself

1. On `master` `fc97949`: `git merge --no-ff fix/input-module` - expected 28 files, +2575/-794.
2. No amend, no force, no rebase, no tag, no release, no GitHub setting, no branch deletion before the
   phase is done.

### 8.2 The documentation commit on `master`, with the merge commit's sha

| # | Exact location | What it must say after the merge |
|---|---|---|
| 1 | **book/src/config/known-issues.md:78**, row 34's **Fixed** link (R1-M3) | today: `[`fix/input-module`](https://github.com/bluesteelll/key-switch-rs/commit/fix/input-module)` - a dead link, because no commit has that name. It must become `[`<merge sha>`](https://github.com/bluesteelll/key-switch-rs/commit/<merge sha>)`, as the legend of the page promises at :11 ("**Fixed**: the problem is gone; **Where** links the merge commit that fixed it") |
| 2 | **book/src/architecture.md:6** | "Facts describe commit `6381f59`, the input module of roadmap item 3.1 (branch `fix/input-module`) and the last change of the program's behaviour on `master`. Every code reference is a permalink: the ones into the files this lane changed point at that commit, the others at `f4c1fb6` ..." -> must name the merge commit, drop the branch, and say that the code permalinks into the files this lane changed point at `6381f59`, where the production code is byte-identical to the merge |
| 3 | **book/src/build-and-run.md:6** | same substitution; keep this line's own URL form (`/commit/<sha>`) and its clause "code links into the files this lane did not change stay at `f4c1fb6`" |
| 4 | **book/src/config/actions.md:3** | "Facts describe commit `6381f59`, the input module of roadmap item 3.1 (branch `fix/input-module`), except where ..." -> the merge commit and the merge of roadmap item 3.1; the exceptions (the language request, the `Text` action, the `Paste` action) stay as they are |
| 5 | **book/src/config/errors.md:3** | "Facts describe commit `6381f59`, the input module of roadmap item 3.1 (branch `fix/input-module`) and the last change of the program's behaviour on `master` after the merge of roadmap item 3.2 ..." -> the merge commit; the clause "after the merge of roadmap item 3.2" stays true |
| 6 | **book/src/config/keys.md:8** | "Facts describe commit `6381f59`, the input module of roadmap item 3.1 (branch `fix/input-module`) and the last change of the program's behaviour on `master`." -> the merge commit |
| 7 | **book/src/glossary.md:6** | "Facts describe commit [`6381f59`](.../tree/6381f59), the input module of roadmap item 3.1 (branch `fix/input-module`), and code links into the files that lane changed are permalinks to it; the others stay at `f4c1fb6` ..." -> the merge commit, and "are permalinks to it" must now mean `6381f59`, where the production code is byte-identical to the merge |

**The count is six, and all six exist.** `git grep -n 'Facts describe commit'` finds fourteen such lines;
six of them name `6381f59` and the branch (the six above), and the other eight name other commits on
pages this lane did not edit (`config/example.md:6`, `config/kinds.md:3`, `config/matching.md:3`,
`config/ron-syntax.md:6`, `config/structure.md:8`, `config/triggers-conditions.md:3`, `gaps.md:6`).

### 8.3 What must **not** be changed

- **The 148 code permalinks at `blob/6381f59/` stay at `6381f59`.** A permalink is immutable and is
  read at the sha it names. The production code of every file they point at is byte-identical between
  `6381f59` and `5c67875`: C14 and C15 changed only test code and comments (the tester's hunk
  classification, test_r3.md §2). The only production-file change after `6381f59` is the doc comment of
  `EXTENDED_KEYS` (src/platform/input.rs:163-173), and no permalink covers that range - the six
  `src/platform/input.rs` permalinks cover `#L226-L277` (`input_of`, which holds the rule and the
  sentinel), `#L379-L412` (`text_strokes`), `#L430-L447` and `#L449-L467` (`combo_events` and
  `unreleased_keys`). Re-pinning them to the merge commit would be a mistake, exactly as lane 3 left
  its permalinks at `00b68d9`.
- **The header of known-issues.md stays as it is** (`## 19. Known issues (as of \`6381f59\`)` at :6, the
  legend at :8-:11): the Open rows' Where links point at `blob/6381f59/`, which is still true, and the
  legend's promise is met by the row-34 edit alone. The same reasoning as lane 3, which left that header
  alone.
- **book/src/audit.md:680** - the KS-36 status line - is not to be re-worded: its wording is identical to
  known-issues row 38 (ruling K1-M12), and the finding text below it is never edited. *Optional, for the
  orchestrator's judgement:* the line names no commit, while every other "Fixed in" entry of the audit
  names one; adding the merge commit there would fit the page's convention.

### 8.4 The `CHANGELOG.md` `[Unreleased]` section

Checked, line by line, against the diff: it describes exactly what the lane changed and nothing that is
false.
- **Added:** three bench-row bullets (R21v and R22 in C1, R21 in C8) - the same style as the earlier
  lanes' bench rows (CHANGELOG.md:256-285).
- **Changed:** the mask joins the first key batch and the two counters' new meaning (C5, C11); one module
  builds and sends every key record, `SendInput(` on one line of `src` outside tests (C4); every
  synthesized key press carries the scan code and the extended flag (C6, rewritten by C10). The entry's
  last sentence, "Print Screen, Pause and NumLock get no flag", is true on the measured build; the rule
  would give the flag to them on a build that prefixes them (the same nuance as keys.md:226, section 5).
- **Fixed:** `Text` presses Enter for `\n`, `\r` and `\r\n` and Tab for `\t` (C7, known issue 34).
Nothing to correct; no entry mentions a branch, a commit or a behaviour the tree does not have.

### 8.5 The rest of the merge step

- Re-run the gate on the merge commit and on the final tree, as lane 3 did: `cargo fmt --check`,
  `cargo clippy --all-targets --locked -- -D warnings`, `cargo test --locked` (expect lib 1102 / 0 /
  12, ipc 7), `mdbook build book -d <outside the repo>`, and `cargo build --release --locked`.
- Push `master` only. No tag, no release (`v0.3.0` comes after Checkpoint 3, by the owner's decision of
  2026-10-25).
- Two rows of the book are closed by this lane and are still open in the tree; the lane handed them to the
  Phase 3 book sync (impl.md §9.1, ruling K1-M9): **book/src/roadmap.md:1002** ("No test pins that the
  mask is sent before the actions of the same decision" - closed by
  `carry_out_sends_the_mask_and_the_first_key_in_one_batch`) and **book/src/roadmap.md:1003** ("The menu
  mask key is sent with scan code 0 and no extended flag" - closed as by design). The roadmap's item 3.1
  paragraph "There are three copies of the `INPUT` builder, with five `SendInput` calls in three files"
  is now the plan of a partly finished item and is closed when lane 5 finishes it.
- The scope file `phase-3/scope/3.1-input.md` A3 still names Print Screen; the next sync of the
  phase-3 scope documents must correct it (ruling Q10). It is not a book file and must not be changed at
  the merge step.

## 9. What nobody verified

1. **The analyst did not run the gate.** The brief forbids building and testing for this role, so only
   `cargo fmt --check` (exit 0) is mine. Clippy, `cargo test` and the release build are the tester's
   measurements on exactly `5c67875` (test_r3.md §1). No agent has run the gate on the merge commit.
2. **The bench was not run on `5c67875` itself.** The round-2 numbers on `dfaf7b5` stand by the
   tester's hunk classification, not by a measurement of the final tree.
3. **No agent ran the daemon, `swch`, a hook or raw-input installation, `SendInput` or any input
   injection, or a registry write.** No ignored test was run, by any agent, in any round of this lane
   (impl.md §12, test_r3.md §9). Every manual check of section 7 is unrun.
4. **KS-36's app-level half is unverified:** what an RDP client, a VM client, a raw-input game or an
   AltGr layout does with the new records. Only M4 can settle it, and the owner has to run it.
5. **`MapVirtualKeyW` was measured on one Windows build only** (10.0.26300) and two layouts
   (`0x04090409`, `0x04190419`). No CI run and no second machine ever saw the read-only table test.
   The lane's analysis says the flag assertion is build-independent (D17) and the low-byte assertion is
   build-independent as long as the prefix is `0xE0` or absent; the reviewer's R2-M1 named the one shape
   that would break it (a build that prefixes Print Screen, Pause, NumLock or the keypad Enter), and C14
   removed that dependency. A CI run of the branch after the merge would still be the honest check.
6. **The 148 re-pinned ranges were not re-read one by one against the sentences that cite them.** The
   developer says so himself (impl.md §8.4): the verification script proves that every range exists and
   names its first and last line, and the ranges whose shape changed were read; the rest come from the
   plan's similarity mapping. The reviewer checked 10 of 148 (review_r2.md §9.6).
7. **The mask-retry loop of `carry_out` is unpinned** (ruling R2-F3, an accepted equivalence). If a
   future caller pushes into a full batch, the loop is the only thing that keeps the mask out of a
   truncated batch, and nothing would fail.
8. **The watchdog's pin is a source-shape pin.** It counts the calls and forbids the raw-line idiom in
   the same body; a range computed in a helper outside the body would not be caught. The limit is written
   into the test's own comment (src/hook/watchdog/mod.rs:2847-2848).
9. **Print Screen goes out without the extended flag** and Pause goes out as `0x1D`; the residual is
   FU-I5 and the owner's M7, not a test.
10. **Nothing of the lane was run against a second Windows build**, and no input was injected anywhere, so
    every statement about what Windows does with a record is a statement about the code and about
    Microsoft's documentation.
