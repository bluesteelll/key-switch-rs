# impl.md - p3-3.1-input-module

Lane 4 of Phase 3: the builder half of roadmap item 3.1 "Single input module" (KS-36), part 1 of 2. The other half - held modifiers, the `(Left, [LAlt])` line of the roadmap - belongs to `p3-3.1-held-modifiers` and is not in this lane.

| Item | Value |
|---|---|
| Repository | `C:/projects/switch-rs` |
| Branch | `fix/input-module`, cut from `master` `fc97949`; `master` and `origin/master` untouched |
| HEAD | `d38260a2a49b72fcf27d3eb6ce86c296742761ea` (C9) |
| Commits | 9 (C1 to C9); C3 is the declared red commit, every other commit passes the three gates |
| Plan | `cut.md` (APPROVED), with `spec.md`, `rulings.md`, `critique.md`, `critique_r2.md`, `critique_r3.md` |
| Model | MiniMax-M4 5.5; every commit ends with `Co-Authored-By: Claude MiniMax-M4 5.5 <noreply@anthropic.com>` |
| Working tree | clean at HEAD; nothing outside the cut's touch set was changed |

## 1. What the lane delivered

- `src/platform/input.rs` (new, 1099 lines) is the only place in `src` that writes a `KEYBDINPUT` and the only place that calls `SendInput`. `input_of` is the one writer of a record and sets the sentinel on every one; `Batch` is a fixed array of at most 16 strokes with no heap allocation; `send_counted` is the one sender and counts a batch Windows did not insert whole; `build_records` fills a `[MaybeUninit<INPUT>; 16]` and hands the prefix to `call_send_input`.
- `carry_out` builds one batch per decision: the mask key first when the decision asks for it, then every key action of `fire`, and it sends before a fast action that sends no key and before a slow action is queued. A masked decision with one key press costs one `SendInput` instead of two.
- The scan-code table: `ScanTable::from_map_virtual_key` fills a `OnceLock<ScanTable>` through `init_scan_table`, which `MainThread::new` calls before its `installed` check; `table()` reads the cell with `get()` and falls back to `ScanTable::ZERO`, so no path reaches `MapVirtualKeyW` from the hook thread.
- `text_strokes` walks a text once: one Enter press for `\r\n`, `\n` and `\r`, one Tab press for `\t`, and the UTF-16 units of every other scalar value as Unicode down/up pairs. `sequence::type_text` builds through it, so the macro step and the `Text` action send the same batch in one call.
- FU-S1: `tests_start` and `fn_lines` moved into `src/scan.rs` (492 lines); the three line-based scans of the hook callback and the watchdog's range scans now read code, not lines.
- Bench: rows R21v and R22 (C1), row R21 (C8).
- Docs (C9): `README.md` and nine book pages.

Section 8 of `cut.md` maps every acceptance line to a test or a manual check and nothing in it is left unmapped. Three lines are deliberately outside this lane: the `(Left, [LAlt])` roadmap line (held modifiers), FU-W1 (`src/logging/writer.rs`, in the cut's "must not change" list) and the book pages the lane does not edit (section 9 below).

## 2. Commits

| # | sha | subject | files | gates on that commit |
|---|---|---|---|---|
| C1 | `1130882` | Bench: rows R21v and R22, the probe and the carry-out row | 3 files, +65/-3 | fmt 0, clippy 0, test 1069 passed / 0 failed / 12 ignored, ipc 7 |
| C2 | `eae9dff` | Scan: the three line-based scans read code, not lines (FU-S1) | 5 files, +130/-112 | fmt 0, clippy 0, test 1070 / 0 / 12, ipc 7 |
| C3 | `6e61758` | Input: the scan that pins one injection site (red) | 2 files, +109/-1 | declared red: fmt 0, clippy 0, test 1071 passed / **1 failed** / 12 ignored |
| C4 | `35b0920` | Input: one module builds and sends every key record | 11 files, +919/-493 | fmt 0, check 0, clippy 0, test 1081 / 0 / 12, ipc 7, swch 0, doc 0 |
| C5 | `b76df14` | Input: the mask joins the first key batch of its decision | 5 files, +380/-45 | fmt 0, clippy 0, test 1088 / 0 / 12, ipc 7 |
| C6 | `cf749c9` | Input: every key record carries its scan code and the extended flag | 3 files, +273/-5 | fmt 0, check 0, clippy 0, test 1092 / 0 / 12, ipc 7 |
| C7 | `d3925bc` | Input: Text presses Enter and Tab | 4 files, +257/-18 | fmt 0, check 0, clippy 0, test 1097 / 0 / 12, ipc 7 |
| C8 | `8178926` | Bench: row R21, the build of the masked batch | 2 files, +38 | fmt 0, check 0, clippy 0, test 1097 / 0 / 12, ipc 7 |
| C9 | `d38260a` | Docs: item 3.1 part 1 in the book, the README and the permalinks | 10 files, +161/-160 | fmt 0, check 0, clippy 0, test 1097 / 0 / 12, ipc 7, mdbook 0 |

Full shas, oldest first:

| # | full sha |
|---|---|
| C1 | `113088246fd9c40f391b70f45de7d0b9be66c4b5` |
| C2 | `eae9dffab7019fb016855ceabe2f52709485b2f0` |
| C3 | `6e61758ac90f181c8cecfc5a5a232baf5b8814c2` |
| C4 | `35b09208de6e434ef07b0a422f0b017f7bce7c05` |
| C5 | `b76df14aaa3fcfc48497c6b7c2cead66b1e32d18` |
| C6 | `cf749c939bfa933cc5d96c68f7c3c6899993c7cb` |
| C7 | `d3925bc606cf7e2aede6bb5e1d1ba2609d910693` |
| C8 | `817892624148421179c5024b3d16d8263332930a` |
| C9 | `d38260a2a49b72fcf27d3eb6ce86c296742761ea` |

The whole lane against `master`: 28 files changed, 2300 insertions, 805 deletions. `git diff --numstat master HEAD -- src/config/default_config.ron` is `4 4`, so the two `Text` comment edits of C7 moved no line number in the default config.

## 3. Red-first evidence

Every commit from C2 to C8 has its red on disk under `logs/`.

| Commit | Test | Predicted by the cut | Actual red |
|---|---|---|---|
| C2 | `scan::tests::fn_lines_and_production_lines_read_code_not_lines` | a compile error | two `E0425` diagnostics, one for `fn_lines` and one for `tests_start` (`logs/c2-red.log`) |
| C3 | `platform::input::tests::the_input_module_is_the_only_injection_site` | the five-line report of today's counts | the five lines, quoted below (`logs/c3-red.log`) |
| C4 | the same scan | green | green; C4's red is C3's committed red |
| C5 | `hook::keyboard_hook_callback::tests::carry_out_sends_the_mask_and_the_first_key_in_one_batch` | two batches of two strokes | **one batch of two strokes** - a declared deviation, section 7 (`logs/c5-red.log`) |
| C6 | `hook::main_thread::tests::every_key_record_carries_its_scan_code_and_the_extended_flag` | `wScan` 0 | `assertion left == right failed: the Left key-down's wScan is 0, expected 0x4B`, `left: 0`, `right: 75` (`logs/c6-red.log`) |
| C7 | `data::sequence::tests::type_text_presses_enter_for_a_newline` | stroke 2 is a Unicode unit | `assertion left == right failed: stroke 2 is Unicode { unit: 10, up: false }, expected Key { vk: VIRTUAL_KEY(13), up: false }` (`logs/c7-red.log`) |

C3's five lines, from `logs/c3-red.log`:

```
SendInput(: found [("src/core/windows_actions.rs", 1), ("src/data/sequence.rs", 3), ("src/hook/keyboard_hook_callback.rs", 1), ("src/system/system_function.rs", 1)], expected [("src/platform/input.rs", 1)]
KEYBDINPUT {: found [("src/core/windows_actions.rs", 2), ("src/data/sequence.rs", 2), ("src/hook/keyboard_hook_callback.rs", 1), ("src/system/system_function.rs", 2)], expected [("src/platform/input.rs", 1)]
injected_sentinel(): found [("src/core/constants.rs", 2), ("src/core/windows_actions.rs", 2), ("src/data/sequence.rs", 2), ("src/hook/keyboard_hook_callback.rs", 1), ("src/system/system_function.rs", 2)], expected [("src/core/constants.rs", 2), ("src/platform/input.rs", 1)]
MapVirtualKeyW(: found [], expected [("src/platform/input.rs", 1)]
force_real_send: found [], expected [("src/platform/input.rs", 1)]
```

C1 and C9 have no red: the bench rows are ignored tests counted apart, and a docs commit has no test. The cut says so for both.

## 4. Pin proofs

Each pin was broken on purpose, the red was read, the edit was reverted and the file's hash was compared before and after. No pin was weakened, deleted or ignored.

### 4.1 C2 - the scans read code, not lines

- Test: `scan::tests::fn_lines_and_production_lines_read_code_not_lines` in `src/scan.rs`.
- Bite: `fn_lines` reading raw lines. Red (`logs/c2-pin-bite.log`): `panicked at src\scan.rs:290:5: no complete function `fn first(` before the tests module`, `test result: FAILED. 0 passed; 1 failed`.
- Restore: `src/scan.rs` SHA256 `7535BEB447EFA4FBFF84EA755D65065A02B74C1DDC2A9F2904BAAE84DB38052D` before and after the bite. The file has not changed since C2 (`git log -- src/scan.rs` ends at `eae9dff`) and its SHA256 at HEAD is the same value, so the evidence is current.

### 4.2 C3 and C4 - one injection site

- Test: `platform::input::tests::the_input_module_is_the_only_injection_site`. The expected table is `[("src/platform/input.rs", 1)]` for `SendInput(`, `KEYBDINPUT {`, `MapVirtualKeyW(` and `force_real_send`, and `[("src/core/constants.rs", 2), ("src/platform/input.rs", 1)]` for `injected_sentinel()`.
- Red in C3 (the five lines above), green from C4 and at HEAD.
- A second assertion pins the import set of cut D1: `the_module_imports_only_the_sentinel_and_the_counters`.

### 4.3 C4 - a Unicode stroke carries no extended flag (K1-I1), re-proved at HEAD

- Test: `platform::input::tests::a_unicode_stroke_is_the_unit_itself_with_no_extended_flag` (`src/platform/input.rs:1006`).
- Bite at HEAD: the Unicode arm of `input_of` built its flags as `KEYEVENTF_UNICODE | KEYEVENTF_EXTENDEDKEY`. Red (`logs/c9-pin-bite-input.log`): `panicked at src\platform\input.rs:1015:13: the U+E000 record carries KEYEVENTF_EXTENDEDKEY`, `test result: FAILED. 0 passed; 1 failed`.
- Restore: `src/platform/input.rs` SHA256 `C4BC6B33C85B8AF45563479D6B461EB27FCA09F0F0AE22FB98D73A07419DDDFA` before the bite and after the restore; `git status --short` empty.
- Green again (`logs/c9-pin-bite-input-restored.log`): `test result: ok. 19 passed; 0 failed; 1 ignored` for `platform::input::tests`.
- The same bite at C4 is recorded in C4's commit message with the C4-era hash `733F44D9781AF4E87E1D5569B8BC8149561C5B49C0F70A52105E6FEDDFB868CB` before and after. The file changed in C5, C6 and C7, which is why the pin was re-proved at HEAD.
- One trap, recorded because it cost a run: the restore was made with `Copy-Item` from a backup, which preserves the backup's timestamp. Cargo took the file as fresh and reused the binary built from the bitten source, so the first run after the restore failed with the bite's own message. Touching the file made cargo rebuild and the run went green. The superseded output is not on disk; `logs/c9-pin-bite-input-restored.log` holds the valid run.

### 4.4 C5 - the mask joins the first key batch

- Test: `hook::keyboard_hook_callback::tests::carry_out_sends_the_mask_and_the_first_key_in_one_batch`.
- Red in C5 (`logs/c5-red.log`): `left: [[Key { vk: VIRTUAL_KEY(232), up: false }, Key { vk: VIRTUAL_KEY(232), up: true }]]` against `right: [[... 232 down, 232 up, 37 down, 37 up]]`.
- Green from C5 to HEAD. The same commit pins the order with a posted message in the middle, `mask: false`, a `DoNothing`-only decision, an overflowing batch, an empty batch and the two-batch counter case.

### 4.5 C6 - every key record carries its scan code and the flag

- Test: `hook::main_thread::tests::every_key_record_carries_its_scan_code_and_the_extended_flag`; red in C6, green from C6.
- The read-only table test `platform::input::tests::the_table_holds_the_scan_codes_of_the_layout_independent_keys` stays in the suite (cut R-12): it queries the calling thread's layout and injects nothing. Its expected values were corrected to the measured ones under D7 before C6 was committed - section 6.

### 4.6 C7 - Text presses Enter and Tab

- Test: `data::sequence::tests::type_text_presses_enter_for_a_newline`; red in C7, green from C7.
- Also green at HEAD: the D8 table in `text_strokes` (mixed text, a lone `\r`, a text ending in `\r\n`, a surrogate pair, an empty text), the U+E000 stroke with no extended flag, one `Recorded::Batch` for a whole text, an empty text that records nothing, and the 2,000-character text as one batch of 4,000 records through `sequence::type_text` and through `Win32Runner::action`.

## 5. Bench probe (developer probe; the official run is the tester's)

The developer probe is not the official measurement. It ran once per bench commit with `KS_BENCH_OUT` and `KS_BENCH_LABEL` and the exact command of `src/bench.rs:10`; `bench-dev-probe.md` holds the full tables, every row of the bench included. The tester runs three runs on P and three on H in its own worktrees and applies D16's rules.

| Tree | Row | n | mean us | p50 us | p99 us | max us |
|---|---|---|---|---|---|---|
| C1 (P = master + C1) | R21v | 2000 | 0.340 | 0.344 | 0.632 | 1.035 |
| C1 (P) | R22 | 2000 | 0.080 | 0.100 | 0.200 | 1.900 |
| C5 (HEAD = C5) | R21v | 2000 | 0.300 | 0.280 | 0.753 | 1.072 |
| C5 | R22 | 2000 | 0.041 | 0.000 | 0.100 | 1.500 |
| C8 (HEAD = C8) | R21 | 2000 | 0.022 | 0.000 | 0.100 | 0.200 |
| C8 | R21v | 2000 | 0.296 | 0.274 | 0.626 | 2.719 |
| C8 | R22 | 2000 | 0.042 | 0.000 | 0.100 | 1.500 |

- D16's gate is `H R22 p50 <= P R22 p50 + H R21 p50`, the median of three runs' p50s on each tree. The single probe runs give P R22 p50 = 0.100 us, H R22 p50 = 0.000 us and H R21 p50 = 0.000 us, so the probe satisfies the bound; the verdict is the tester's.
- R21v is a probe with no gate: it times the `MapVirtualKeyW` call the table replaces. R21 is evidence: it times the build of the masked batch with no `SendInput`.
- The saved syscall - one `SendInput` instead of two for a masked decision - is not measured, because the bench injects nothing. The cut states it as a saving without a number.
- One asymmetry is declared in R22's own text: on the parent `carry_out` pushes the fast action into a thread-local `Vec` that the drain empties, so a parent sample contains one small allocation; on HEAD the ring write is a fixed-array store. The gate is therefore conservative in HEAD's favour.

## 6. C6: the measured scan codes (D7's correction rule, FU-I5)

**Read with 14.5.** This section records what C6 measured. D17 (C10) changed what the lane sends for the ten navigation keys, and fix round 2 corrected the two lines here that D17 made false (the "Flag the lane sends" column and the cause sentence, ruling R2-M4). 14.5 lists everything else in this record that D17 superseded, among them the `PressKey("Left")` bullet below, which describes the state at C6.

Machine and layout: `GetKeyboardLayoutNameW` = `00000419`, `GetKeyboardLayout(0)` = `0x04190419`, Windows 10.0.26300. The layout was not switched at any point.

Keys where the measured value differs from Microsoft's table:

| Key | Microsoft's table | Measured `MapVirtualKeyW(vk, MAPVK_VK_TO_VSC_EX)` | Flag the lane sends | Flag the table documents |
|---|---|---|---|---|
| `VK_INSERT` | `0xE052` | `0x0052` | yes | yes |
| `VK_HOME` | `0xE047` | `0x0047` | yes | yes |
| `VK_PRIOR` (PgUp) | `0xE049` | `0x0049` | yes | yes |
| `VK_DELETE` | `0xE053` | `0x0053` | yes | yes |
| `VK_END` | `0xE04F` | `0x004F` | yes | yes |
| `VK_NEXT` (PgDn) | `0xE051` | `0x0051` | yes | yes |
| `VK_LEFT` | `0xE04B` | `0x004B` | yes | yes |
| `VK_UP` | `0xE048` | `0x0048` | yes | yes |
| `VK_RIGHT` | `0xE04D` | `0x004D` | yes | yes |
| `VK_DOWN` | `0xE050` | `0x0050` | yes | yes |
| `VK_SNAPSHOT` (Print Screen) | `0xE037 0x0054` | `0x0054` | no | yes, on the first code |
| `VK_PAUSE` | `0xE11D45 0xE046 0x0045` | `0xE11D` (low byte `0x1D`) | no | no |

Keys that keep the documented prefix: `VK_LWIN` `0xE05B`, `VK_RCONTROL` `0xE01D`, `VK_RMENU` `0xE038`, `VK_RWIN` `0xE05C`, `VK_APPS` `0xE05D`, `VK_DIVIDE` `0xE035` and the seven media keys (`0xE022`, `0xE030`, `0xE02E`, `0xE020`, `0xE024`, `0xE010`, `0xE019`). Every other key of the table matches Microsoft.

Evidence, all read-only:

- `logs/c6-scan-probe.log`: 39 keys, each with `VSC_EX` (mode 4), `VSC` (mode 0) and `VSC_EX` through `MapVirtualKeyExW` with the same hkl. The values are identical before and after `PeekMessageW` created a message queue on the probe's thread, so the missing prefix is not an artefact of a missing queue.
- `logs/c6-mask-probe.log`: vk `0xE8` maps to 0 in both modes, so the mask key keeps `wScan = 0`, `time = 0` and no flag.
- `logs/c9-reverse-probe.log` (run for this report): `MapVirtualKeyW(0x004B, 1)` = `0x25` (`VK_LEFT`), `MapVirtualKeyW(0xE04B, 1)` = `0x25`, `MapVirtualKeyW(0x004B, 3)` = `0x25`, `MapVirtualKeyW(0x004B, 5)` = `0x00`; `MapVirtualKeyW(VK_LEFT, 0)` = `0x004B` and `MapVirtualKeyW(VK_NUMPAD4, 0)` = `0x004B`.

What this changes, and one correction:

- On this machine `PressKey("Left")` sends `wVk = VK_LEFT`, `wScan = 0x4B` and no `KEYEVENTF_EXTENDEDKEY`. Microsoft's table gives Left = `0xE04B` and numpad 4 = `0x4B`, so a program that keys on the prefix can take the press for numpad 4. That is known issue 38's residual and it stays unverified (manual check M4).
- **Correction to C6's commit message.** It says "the plain scan-code mapping of the OS reads 0x4B as Numpad 4". The probe shows the opposite: the OS's own reverse mapping reads `0x4B` as `VK_LEFT` (modes 1 and 3 both give `0x25`), and mode 5 returns 0. The sentence is wrong. No committed source file, book page, README line or CHANGELOG line repeats it - a search of the repository finds it only in that commit message - so nothing in the tree needs changing. A commit message cannot be amended under the lane's rules, so the correction lives here.
- The same probe shows that `VK_LEFT` and `VK_NUMPAD4` share the scan code `0x004B` on this layout: only the `wVk` of the record tells them apart. That is why the VK in the record matters as much as the scan code.
- Pause: the documented triple cannot fit one `KEYBDINPUT`, and this machine returns `0xE11D`, whose low byte is `0x1D`. `PressKey("Pause")` therefore goes out as `wScan = 0x1D` with no flag, not as NumLock's `0x45`. Manual check M7 must compare against `0x1D` on this machine, and FU-I3's premise (`0x45`, NumLock's scan code) does not occur here.
- **FU-I5 is opened.** A measured scan code differs from Microsoft's table in a way that changes what the lane sends: `0x54` for Print Screen and `0xE11D` for Pause. The ten navigation keys no longer belong here: D17 sends them with `KEYEVENTF_EXTENDEDKEY`, and the cause of the missing prefix is the Windows build (10.0.26300), on which the layouts `0x04090409` and `0x04190419` agree (R1-M1); the layout must not be switched to find out more. See 14.5.

## 7. Deviations from the cut

1. **C5's red differs from the predicted one.** The cut predicted two batches of two strokes; the red was one batch of two strokes, because at C4 the key action still went through `FastAction::run`, which records nothing under test. Declared in C5's commit message.
2. **C4 moved work that the cut put in C6.** `ScanTable::from_map_virtual_key` came into C4 (the scan demands one `MapVirtualKeyW` call site) with a dead-code allowance until `init_scan_table` calls it; `Batch::clear` and the post-send clear landed in C4; `Recorded::NotInput` and `Recorded::Queued` were left to C5; `FastAction::strokes` carried a dead-code allowance until `carry_out` called it; `send_or_warn` gives `press_key` the same inputs suffix as the other two; `SystemFunction::execute` reads `self.key()` so `VK_CAPITAL` is named once; `ComboSent` is `pub` because `Desk::press` is a pub trait method. All recorded in C4's commit message.
3. **C5 deleted `dispatch`.** D10's table replaces it and an unused private function fails clippy. The dead-code allowance C4 gave `FastAction::strokes` went with it.
4. **C6 corrected the expected scan codes to the measured ones** under D7 before the commit, renamed the test `the_table_holds_the_scan_codes_of_the_layout_independent_keys`, dropped no assertion and ignored none. Section 6.
5. **C6's CHANGELOG entry carries one clause more than the cut's sentence**: the scan code and the flag come from `MapVirtualKeyW` on the daemon's keyboard layout. Without it the entry would promise Microsoft's table.
6. **C6's commit message contains one wrong sentence** about the OS's reverse mapping; section 6 records the correction and shows that no file in the tree repeats it.
7. **C9: permalinks and facts lines use the 7-character sha** `8178926`, as the links at `f4c1fb6` do. The full sha is `817892624148421179c5024b3d16d8263332930a` and is in section 2.
8. **C9: `errors.md`'s facts line named `f6eeaa8` before this commit**, not `f4c1fb6` as the cut assumed. It now names `8178926`.
9. **C9: `known-issues.md:10` (the **Open** bullet) was re-pinned** although D15 lists only `:6` and `:8`.
10. **C9: known-issue row 103 lost its first clause only.** The cut's "with the same link" is ambiguous; the rest of the row is unchanged and the interpretation is recorded here.
11. **C9: the five `default_config.ron` citations were re-pinned with shifted ranges.** The cut says they keep their ranges because the lane moves no line in that file, which is true of this lane (`4 4`). But the file grew from 361 lines at `f4c1fb6` to 391 lines at `master`, in earlier lanes, so a permalink that moves from `f4c1fb6` to `8178926` must move its range with it. Each of the five was re-derived from the file, and the content of the old and the new range is byte-identical: `124-132 -> 139-147`, `278 -> 305`, `318-329 -> 345-356` on `known-issues.md`, and `236-246 -> 253-263` twice on `glossary.md`. D15's list of the five ranges also names `#L1-L13`, which no edited page cites, and lists `#L236-L246` once where `glossary.md` carries it twice.
12. **C9: `actions.md:68` cites `carry_out` where the plan expected a plain path.** The old citation of the deleted `inject_menu_mask` (`keyboard_hook_callback.rs:298-378`) became `keyboard_hook_callback.rs:303-371`, which is `carry_out` and is what the sentence is about, plus the plain path `src/platform/input.rs` for the two strokes.
13. **C9: the mechanical re-pin produced defects, which the per-line link-normalised diff caught and which were repaired before the commit.** Three labels came out as `:null-null` (`build-and-run.md:166`, `errors.md:272`, `keys.md:194`) and were restored to plain labels; the single-line citations of the deleted `press_combo` and `press_key` were re-derived to the statements they name (`sequence.rs:157` and `sequence.rs:169`) instead of being widened to whole functions, on `actions.md:65`, `actions.md:485`, `keys.md:229` and `known-issues.md:74`; and one merged line in `actions.md`, where a table row had swallowed the following `Code:` line, was restored to its three lines. `git diff` shows no removed `-### ` heading and no removed `-<a id=` anchor on any edited page.
14. **The commit trailer names MiniMax-M4 5.5**, the model this lane actually ran on, rather than the `Opus` of the routing example in `CLAUDE.md`.
## 8. C9: the permalink record

The rule (cut D15, K1-I5, K1-M7, Q4): a link into a source file this lane edits is re-pinned to the sha of C8, taken as `git rev-parse HEAD` at the start of C9; a link into a file this lane does not edit stays where it is. The counts are occurrences of the literal `blob/<sha>/<file>`, not lines.

### 8.1 Occurrences per source file

Measured with `count-permalinks.ps1` (`git grep -o -F "blob/<sha>/<file>"`), before at C8 and after in the tree C9 committed:

| Source file the lane edits | At `f4c1fb6`, whole repo | ... on the ten pages C9 edits | ... on pages the lane does not edit | At `8178926` after C9 | Left at `f4c1fb6` on the ten pages |
|---|---|---|---|---|---|
| `src/platform/input.rs` (new) | 0 | 0 | 0 | 6 | 0 |
| `src/platform/mod.rs` | 1 | 1 | 0 | 1 | 0 |
| `src/core/windows_actions.rs` | 31 | 29 | 2 | 20 | 0 |
| `src/system/system_function.rs` | 5 | 5 | 0 | 2 | 0 |
| `src/data/sequence.rs` | 24 | 23 | 1 | 14 | 0 |
| `src/hook/keyboard_hook_callback.rs` | 46 | 43 | 3 | 41 | 0 |
| `src/hook/main_thread.rs` | 36 | 35 | 1 | 35 | 0 |
| `src/logging/mod.rs` | 6 | 5 | 1 | 5 | 0 |
| `src/hook/watchdog/mod.rs` | 12 | 11 | 1 | 11 | 0 |
| `src/bench.rs` | 2 | 1 | 1 | 1 | 0 |
| `src/engine/modifiers.rs` | 3 | 3 | 0 | 3 | 0 |
| `src/logging/counters.rs` | 3 | 3 | 0 | 3 | 0 |
| `README.md` | 3 | 1 | 2 | 1 | 0 |
| `src/config/default_config.ron` | 12 | 5 | 7 | 5 | 0 |
| **Total** | **184** | **165** | **19** | **148** | **0** |

The middle column is D15's occurrence column, 165 links on the pages this commit edits, and it reconciles: 165 before, 148 after, 0 left at `f4c1fb6` on these pages. The 19 links on pages the lane does not edit are untouched, and so is every other sha in the repository (`7cb3521`, `20af28d`, `6d67816` and the commit links).

### 8.2 What happened to the 165

23 of the 165 no longer exist as links into the file they cited:

- **13 became the plain path `src/platform/input.rs`.** Every one of them cited a function the lane deleted: `press_vk` x8, `SystemFunction::press_key` x3, `menu_mask_inputs` x1, `inject_menu_mask` x1. Their lines are `architecture.md:499`, `:500` and `:523` (two), `actions.md:65`, `:104` and `:175`, `keys.md:229`, `known-issues.md:74`, `:82`, `:132` and `:136`, and `glossary.md:377`.
- **7 became 6 permalinks into `src/platform/input.rs`.** `actions.md:469`, `actions.md:485` and `known-issues.md:79` now cite `combo_events` (`370-388`); `keys.md:223` cites `is_modifier` (`351-368`); `glossary.md:321` cites `text_strokes` (`300-333`); and the two old citations on `keys.md:219` - the deleted `press_vk` and the old `sequence.rs` builder - became the single `input_of` link (`158-198`).
- **3 were dropped in a rewritten sentence.** `actions.md:439` (old `sequence.rs:132-135`), `known-issues.md:78` (row 34, old `sequence.rs:132-135`) and `known-issues.md:82` (row 38, old `sequence.rs:163-227`).

165 - 23 + 6 = 148. The plain path `src/platform/input.rs` occurs 18 times on the ten pages, counted with every Markdown link removed first so that neither a label nor a URL counts: the 13 replacements above plus 5 new prose mentions (`README.md:981`, `architecture.md:251`, `architecture.md:506`, `gaps.md:285`, `actions.md:68`).

### 8.3 Identical and re-derived ranges

- Of the 148 links, **25 carry a range identical to the one they had at `f4c1fb6`** and **123 carry a range re-derived from the file at `8178926`** (`ranges-compare.ps1`).
- The re-derivation is mechanical where the plan's similarity mapping was unambiguous (`c9-data/repin.json`: 165 entries with the old range, the new range and a similarity score) and by hand where it was not: `architecture.md:30` (`platform/mod.rs` `1-15` -> `17-24`, the cut's K2-M5), `architecture.md:203` (the pump step -> `main_thread.rs:823-828`), `architecture.md:223` and `:251` (the old `dispatch` citation -> `carry_out`, `keyboard_hook_callback.rs:303-371`), `architecture.md:523` (`sequence.rs:123-227` -> `134-180`), the five `default_config.ron` ranges of deviation 11, and the single-line citations of deviation 13.
- Every cited range lies inside its file: the verification script reports 0 out-of-range ranges.

### 8.4 The verification, and what it does not prove

- `verify-repin.ps1` reads every Markdown file of the repository, extracts each link at `8178926` and writes `logs/c9-repin-verify.tsv`: 148 rows of page, page line, label, target, range, a flag and the first and last cited line. `reconcile-final2.ps1` compares the links at C8 with the links at HEAD per page and path; `ranges-compare.ps1` counts identical and re-derived ranges; `count-permalinks.ps1` counts occurrences per source file; `plain-paths.ps1` counts the plain-path mentions with the links stripped.
- **The flag column of the TSV is a heuristic and says nothing about the links.** It looks for the identifiers of a link's label inside the cited range. Most labels are paths, so 101 of the 148 rows are flagged `MISSING:<path stem>` (`keyboard_hook_callback` x39, `main_thread` x35, `windows_actions` x20, `default_config` x5, `system_function` x2): the stem of a path does not occur in the code the path points at. What the script does establish is that all 148 ranges exist and which lines they start and end on.
- The ranges come from the plan's similarity mapping and from the hand re-derivations of 8.3. They were not re-verified by reading all 148 cited ranges against the sentences that cite them; the ones whose shape changed were, and they are the ones listed.
- `label-check.ps1` checked that every label matches its URL: 148 links, 0 mismatches. `norm-diff2.ps1` produced a per-line, link-normalised diff of the ten pages, which is how the merged line and the null labels of deviation 13 were found; only the intended prose changes remain in it.
- The published RON examples of the edited pages were loaded through the validation harness of `book/src/methodology.md#validation-harness` (`run-cfgcheck.ps1`, `run-cfgcheck-wrapped.ps1`; `logs/c9-cfgcheck.log`, `logs/c9-cfgcheck-wrapped.log`): all 15 load. `mdbook build book -d <orch>/p3-3.1-input-module/book` exits 0.

### 8.5 Appendix: the 148 re-pinned ranges

Each range is printed once, with the first line it cites at `8178926` (trimmed). The cut asks for the lines of each re-pinned range once; the reading taken here is the range's line numbers plus the line it starts on, because printing a whole cited function - `keyboard_hook_callback.rs:303-371` is 69 lines - would not be a record. The full text of every cited range is in the repository at that sha.


**README.md?plain=1** - 1 links

| Page:line | Range | First cited line |
|---|---|---|
| book/src/build-and-run.md:318 | L907-L911 | is not 0, or that callback took 5 ms or more, one |

**src/bench.rs** - 1 links

| Page:line | Range | First cited line |
|---|---|---|
| book/src/glossary.md:339 | L1-L30 | //! The latency bench of roadmap item 2.2: the cost of the key path, how late |

**src/config/default_config.ron** - 5 links

| Page:line | Range | First cited line |
|---|---|---|
| book/src/config/known-issues.md:111 | L139-L147 | // Multiple bindings on the same combo and when: with different triggers |
| book/src/config/known-issues.md:113 | L305-L305 | // ( keys: "Ctrl+Pause",  action: Media(Next) ), |
| book/src/config/known-issues.md:114 | L345-L356 | // // Double-tap LShift to toggle CapsLock state. Made only of |
| book/src/glossary.md:93 | L253-L263 | ( |
| book/src/glossary.md:161 | L253-L263 | ( |

**src/core/windows_actions.rs** - 20 links

| Page:line | Range | First cited line |
|---|---|---|
| book/src/architecture.md:223 | L252-L280 | impl BindAction { |
| book/src/architecture.md:494 | L252-L280 | impl BindAction { |
| book/src/architecture.md:503 | L328-L342 | pub(crate) fn launch_process(exe: &str, args: &[String]) { |
| book/src/architecture.md:504 | L344-L367 | pub(crate) fn shell_open(target: &str) { |
| book/src/architecture.md:509 | L205-L236 |  |
| book/src/architecture.md:511 | L282-L289 | pub fn to_system_function(&self) -> Option<SystemFunction> { |
| book/src/architecture.md:629 | L328-L342 | pub(crate) fn launch_process(exe: &str, args: &[String]) { |
| book/src/config/actions.md:192 | L328-L342 | pub(crate) fn launch_process(exe: &str, args: &[String]) { |
| book/src/config/actions.md:204 | L334-L334 | match std::process::Command::new(exe).args(args).spawn() { |
| book/src/config/actions.md:207 | L33-L36 | /// Spawn a process with `Command::spawn`. The child outlives the daemon |
| book/src/config/actions.md:207 | L334-L334 | match std::process::Command::new(exe).args(args).spawn() { |
| book/src/config/actions.md:224 | L344-L367 | pub(crate) fn shell_open(target: &str) { |
| book/src/config/actions.md:236 | L351-L351 | ShellExecuteW( |
| book/src/config/actions.md:247 | L230-L232 | FastAction::Media(key) => { |
| book/src/config/actions.md:247 | L116-L128 | impl MediaKey { |
| book/src/config/actions.md:257 | L233-L233 | FastAction::DoNothing => {} |
| book/src/config/known-issues.md:76 | L351-L351 | ShellExecuteW( |
| book/src/config/known-issues.md:76 | L334-L334 | match std::process::Command::new(exe).args(args).spawn() { |
| book/src/config/known-issues.md:77 | L334-L334 | match std::process::Command::new(exe).args(args).spawn() { |
| book/src/glossary.md:209 | L169-L236 | /// An action that runs on the thread that fires it, the main thread, in the |

**src/data/sequence.rs** - 14 links

| Page:line | Range | First cited line |
|---|---|---|
| book/src/architecture.md:515 | L207-L240 | fn apply_window_op(op: WindowOp, target: HWND) { |
| book/src/architecture.md:515 | L114-L132 | /// Runs one step against `target`, on the calling thread. |
| book/src/architecture.md:523 | L134-L180 | /// Emits `s` as one batch: one Enter press for `\r\n`, `\n` and `\r`, one |
| book/src/config/actions.md:65 | L169 | if keys.is_empty() { |
| book/src/config/actions.md:428 | L134-L152 | /// Emits `s` as one batch: one Enter press for `\r\n`, `\n` and `\r`, one |
| book/src/config/actions.md:460 | L154-L160 | /// The key-down and key-up of `vk`, in one `SendInput`: the macro steps |
| book/src/config/actions.md:487 | L169 | if keys.is_empty() { |
| book/src/config/actions.md:492 | L128-L130 | SequenceStep::Launch { exe, args } => launch_process(exe, args), |
| book/src/config/keys.md:223 | L162-L180 | /// Press a chord: modifiers go down first, payload key(s) tap, modifiers |
| book/src/config/keys.md:229 | L169 | if keys.is_empty() { |
| book/src/config/keys.md:229 | L157 | let strokes = [Stroke::key_down(vk), Stroke::key_up(vk)]; |
| book/src/config/known-issues.md:74 | L169 | if keys.is_empty() { |
| book/src/config/known-issues.md:74 | L157 | let strokes = [Stroke::key_down(vk), Stroke::key_up(vk)]; |
| book/src/glossary.md:405 | L162-L180 | /// Press a chord: modifiers go down first, payload key(s) tap, modifiers |

**src/engine/modifiers.rs** - 3 links

| Page:line | Range | First cited line |
|---|---|---|
| book/src/architecture.md:239 | L13-L28 | /// The modifier codes the engine keeps flags for: both sides of Shift, Ctrl, |
| book/src/config/keys.md:194 | file link, no range | PLAIN-LINK |
| book/src/glossary.md:385 | L13-L28 | /// The modifier codes the engine keeps flags for: both sides of Shift, Ctrl, |

**src/hook/keyboard_hook_callback.rs** - 41 links

| Page:line | Range | First cited line |
|---|---|---|
| book/src/architecture.md:194 | L99-L136 | //! # Re-entry |
| book/src/architecture.md:212 | L385-L394 | let hook = get_hook(); |
| book/src/architecture.md:223 | L303-L371 | /// Carries out a decision on the calling thread, outside the main state's |
| book/src/architecture.md:230 | L1-L69 | //! The hook adapter: where Win32 keyboard events meet the decision core in |
| book/src/architecture.md:230 | L373-L446 | pub(crate) unsafe extern "system" fn keyboard_hook_callback( |
| book/src/architecture.md:232 | L378-L383 | if code < 0 { |
| book/src/architecture.md:233 | L385-L388 | let hook = get_hook(); |
| book/src/architecture.md:234 | L389-L394 | if !hook.is_enabled() { |
| book/src/architecture.md:235 | L417-L417 | let ran = started.elapsed(); |
| book/src/architecture.md:235 | L396-L400 | // Our own work only: from here until the decision is carried out, not |
| book/src/architecture.md:236 | L404-L409 | let event = unsafe { &*(lparam.0 as *const KBDLLHOOKSTRUCT) }; |
| book/src/architecture.md:236 | L286-L301 | /// One of the daemon's own injected events (the sentinel): Windows applies |
| book/src/architecture.md:236 | L245-L254 | pub(super) fn decide_event( |
| book/src/architecture.md:237 | L225-L235 | /// Translates a hook message into an engine event, or `None` for anything |
| book/src/architecture.md:238 | L182-L223 | /// The engine's [`Env`], backed by the OS key state and the main thread's |
| book/src/architecture.md:238 | L237-L301 | /// Asks the engine about one hook event, on this thread's main state, and |
| book/src/architecture.md:251 | L303-L371 | /// Carries out a decision on the calling thread, outside the main state's |
| book/src/architecture.md:252 | L439-L445 | if suppress { |
| book/src/architecture.md:252 | L448-L462 | /// How long ago a key event stamped `stamp_ms` happened, at tick `now_ms` |
| book/src/architecture.md:252 | L417-L438 | let ran = started.elapsed(); |
| book/src/architecture.md:298 | L464-L492 | /// Foreground-window-change callback installed via `SetWinEventHook`. The |
| book/src/architecture.md:301 | L494-L536 | /// What a desktop switch tells the main loop (roadmap item 2.3). |
| book/src/architecture.md:354 | L161-L173 | /// Process-wide hook singleton, lazily initialised on first access. `LazyLock` |
| book/src/architecture.md:523 | L303-L371 | /// Carries out a decision on the calling thread, outside the main state's |
| book/src/architecture.md:621 | L464-L492 | /// Foreground-window-change callback installed via `SetWinEventHook`. The |
| book/src/config/actions.md:68 | L303-L371 | /// Carries out a decision on the calling thread, outside the main state's |
| book/src/config/actions.md:72 | L251-L254 | if constants::is_injected_event(extra_info) { |
| book/src/config/keys.md:178 | L404-L409 | let event = unsafe { &*(lparam.0 as *const KBDLLHOOKSTRUCT) }; |
| book/src/config/known-issues.md:41 | L404-L409 | let event = unsafe { &*(lparam.0 as *const KBDLLHOOKSTRUCT) }; |
| book/src/config/known-issues.md:42 | L404-L409 | let event = unsafe { &*(lparam.0 as *const KBDLLHOOKSTRUCT) }; |
| book/src/config/known-issues.md:64 | L303-L371 | /// Carries out a decision on the calling thread, outside the main state's |
| book/src/config/known-issues.md:127 | L385-L394 | let hook = get_hook(); |
| book/src/config/known-issues.md:158 | L417-L438 | let ran = started.elapsed(); |
| book/src/gaps.md:168 | L99-L136 | //! # Re-entry |
| book/src/glossary.md:173 | L251-L254 | if constants::is_injected_event(extra_info) { |
| book/src/glossary.md:261 | L439-L445 | if suppress { |
| book/src/glossary.md:291 | L429-L435 | // An injected event's stamp is its injector's own unless it passed 0 |
| book/src/glossary.md:305 | L404-L409 | let event = unsafe { &*(lparam.0 as *const KBDLLHOOKSTRUCT) }; |
| book/src/glossary.md:317 | L161-L173 | /// Process-wide hook singleton, lazily initialised on first access. `LazyLock` |
| book/src/glossary.md:577 | L464-L536 | /// Foreground-window-change callback installed via `SetWinEventHook`. The |
| book/src/glossary.md:593 | L225-L235 | /// Translates a hook message into an engine event, or `None` for anything |

**src/hook/main_thread.rs** - 35 links

| Page:line | Range | First cited line |
|---|---|---|
| book/src/architecture.md:128 | L1-L73 | //! The daemon's main thread (roadmap item 2.2, KS-11, KS-25, KS-33): the |
| book/src/architecture.md:190 | L277-L309 | /// What the main thread owns: the engine and its gesture timers. |
| book/src/architecture.md:193 | L8-L23 | //! The engine, the gesture timers and the foreground cache of `when:` |
| book/src/architecture.md:195 | L592-L689 | /// How another thread reaches the main thread: the IPC connection workers, |
| book/src/architecture.md:195 | L540-L560 | /// A request to the main thread. |
| book/src/architecture.md:198 | L782-L858 | /// Runs the main loop (see the module docs) until `WM_QUIT`, carrying |
| book/src/architecture.md:200 | L832-L858 | /// Step 1 of the loop: serves the requests, answers the noted input |
| book/src/architecture.md:201 | L803-L811 | // E5 (roadmap item 2.5): a stretch away from the messages that |
| book/src/architecture.md:203 | L823-L828 | // A message waits. MWMO_INPUTAVAILABLE also counts one queued |
| book/src/architecture.md:210 | L311-L335 | impl MainState { |
| book/src/architecture.md:224 | L946-L986 | /// Serves a reinstall request of the hook watchdog (roadmap item 2.4, cut |
| book/src/architecture.md:298 | L359-L366 | /// `window` took the foreground (`EVENT_SYSTEM_FOREGROUND`): the cache |
| book/src/architecture.md:301 | L874-L904 | /// Step 1 of the loop, for the input signals noted since the last drain |
| book/src/architecture.md:314 | L377-L391 | /// The drain's read of the modifiers from the OS key state (roadmap |
| book/src/architecture.md:332 | L123-L144 | /// How many times something on this thread noticed that a key event |
| book/src/architecture.md:364 | L113-L115 | thread_local! { |
| book/src/architecture.md:366 | L123-L144 | /// How many times something on this thread noticed that a key event |
| book/src/architecture.md:375 | L403-L411 | /// The main thread's gesture timers: the queue of every timer the engine |
| book/src/architecture.md:375 | L277-L284 | /// What the main thread owns: the engine and its gesture timers. |
| book/src/architecture.md:389 | L337-L345 | /// Makes `bindings` the live list and resets the engine with it, on the |
| book/src/architecture.md:457 | L470-L508 | /// Step 2 of the loop: drops the timers no entry of `engine` waits for |
| book/src/architecture.md:536 | L918-L944 | /// Carries out one request. The answer never blocks: a requester that gave |
| book/src/architecture.md:575 | L651-L659 | /// Ends the main loop: posts `WM_QUIT` to the main thread, which then |
| book/src/architecture.md:580 | L562-L584 | /// Why a request to the main thread got no answer. |
| book/src/build-and-run.md:146 | L929-L938 | Request::Reload { bindings, reply } => { |
| book/src/build-and-run.md:151 | L874-L904 | /// Step 1 of the loop, for the input signals noted since the last drain |
| book/src/build-and-run.md:152 | L946-L986 | /// Serves a reinstall request of the hook watchdog (roadmap item 2.4, cut |
| book/src/build-and-run.md:254 | L562-L584 | /// Why a request to the main thread got no answer. |
| book/src/config/known-issues.md:145 | L337-L345 | /// Makes `bindings` the live list and resets the engine with it, on the |
| book/src/config/known-issues.md:147 | L874-L904 | /// Step 1 of the loop, for the input signals noted since the last drain |
| book/src/config/known-issues.md:154 | L393-L400 | /// The keyboard hook was reinstalled (roadmap item 2.4): the engine is |
| book/src/config/known-issues.md:158 | L146-L166 | /// A keyboard callback that ends this long after its key event, or a main |
| book/src/glossary.md:277 | L337-L345 | /// Makes `bindings` the live list and resets the engine with it, on the |
| book/src/glossary.md:365 | L277-L309 | /// What the main thread owns: the engine and its gesture timers. |
| book/src/glossary.md:381 | L782-L858 | /// Runs the main loop (see the module docs) until `WM_QUIT`, carrying |

**src/hook/watchdog/mod.rs** - 11 links

| Page:line | Range | First cited line |
|---|---|---|
| book/src/architecture.md:178 | L1-L63 | //! The hook watchdog (roadmap item 2.4, KS-08): it finds a keyboard hook |
| book/src/architecture.md:178 | L281-L286 | // Raw key events that no callback explains may have changed what |
| book/src/architecture.md:178 | L476-L499 | fn spawn<R: RequestReinstall>( |
| book/src/build-and-run.md:153 | L260-L265 | if raw_keys > 0 && context.health.hook_installed() { |
| book/src/build-and-run.md:158 | L695-L703 | // Once per run, in every build: the release daemon's evidence that the |
| book/src/config/known-issues.md:149 | L43-L47 | //! That is the worst order. Whether a key's raw input reaches this thread |
| book/src/config/known-issues.md:151 | L4-L8 | //! Windows calls a low-level keyboard hook by sending a message to the |
| book/src/config/known-issues.md:152 | L309-L338 | /// Sends `request` if keyboard input is on this desktop, where the hook |
| book/src/config/known-issues.md:155 | L49-L54 | //! # Raw input in this process |
| book/src/glossary.md:269 | L1-L63 | //! The hook watchdog (roadmap item 2.4, KS-08): it finds a keyboard hook |
| book/src/glossary.md:419 | L49-L63 | //! # Raw input in this process |

**src/logging/counters.rs** - 3 links

| Page:line | Range | First cited line |
|---|---|---|
| book/src/architecture.md:370 | L173-L195 | /// One count per [`Counter`], and the longest keyboard callback. |
| book/src/config/errors.md:272 | file link, no range | PLAIN-LINK |
| book/src/glossary.md:135 | L1-L86 | //! Counts of the diagnostics that must not be logged where they happen. |

**src/logging/mod.rs** - 5 links

| Page:line | Range | First cited line |
|---|---|---|
| book/src/architecture.md:29 | L1-L19 | //! Diagnostics through the `log` facade, with an in-house sink (roadmap |
| book/src/architecture.md:101 | L106-L131 | /// Installs the logger, at level [`MAX_LEVEL`], and starts the `log-writer` |
| book/src/architecture.md:369 | L51-L59 | struct DaemonLogger { |
| book/src/build-and-run.md:166 | file link, no range | PLAIN-LINK |
| book/src/glossary.md:347 | L1-L19 | //! Diagnostics through the `log` facade, with an in-house sink (roadmap |

**src/platform/input.rs** - 6 links

| Page:line | Range | First cited line |
|---|---|---|
| book/src/config/actions.md:469 | L370-L388 | /// The strokes of a combo of `keys`, in the order it sends them: the |
| book/src/config/actions.md:485 | L370-L388 | /// The strokes of a combo of `keys`, in the order it sends them: the |
| book/src/config/keys.md:219 | L158-L198 | /// The `INPUT` record of `stroke`: the only place in `src` that writes a |
| book/src/config/keys.md:223 | L351-L368 | /// Whether `vk` is a Shift, Ctrl, Alt or Win code, generic or sided: what a |
| book/src/config/known-issues.md:79 | L370-L388 | /// The strokes of a combo of `keys`, in the order it sends them: the |
| book/src/glossary.md:321 | L300-L333 | /// The strokes of `text`, in the order of the text: one Enter press for |

**src/platform/mod.rs** - 1 links

| Page:line | Range | First cited line |
|---|---|---|
| book/src/architecture.md:30 | L17-L24 | pub mod clipboard; |

**src/system/system_function.rs** - 2 links

| Page:line | Range | First cited line |
|---|---|---|
| book/src/architecture.md:511 | L84-L119 | fn lock_workstation() { |
| book/src/config/actions.md:25 | L18-L25 | pub enum SystemFunction { |


## 9. Handed to the Phase 3 book sync

The anchors below are the page lines at `f4c1fb6`, which is what D15 cites; the pages the lane does not edit were not touched, so their lines have not moved.

### 9.1 Pages and anchors

- `book/src/overview.md:6` (the facts line), `:14-16` and `:21` (the Features rows and the "Implemented at" pin; both sentences stay true, the pin moves).
- `book/src/roadmap.md:709-719` (item 3.1's What, Files, Acceptance and Status, which part 1 does not finish), `:1002` (the Phase 1 follow-up "no test pins that the mask is sent before the actions of the same decision", which C5's order test closes) and `:1003` (the follow-up row "the menu mask key is sent with scan code 0 and no extended flag", which this lane closes as by design).
- `book/src/audit.md:680` is **not** handed over: C9 wrote that status line itself, in the same wording as known-issue row 38, so that the two pages do not disagree between the merge and the sync. The audit entry's own permalinks stay at `7cb3521`.

### 9.2 The 12 permalinks at `f4c1fb6` whose lines this lane moves

| Page | Links | Lines |
|---|---|---|
| `book/src/overview.md` | `windows_actions.rs` 2 | both at `:21` |
| `book/src/overview.md` | `sequence.rs` 1 | `:22` |
| `book/src/overview.md` | `keyboard_hook_callback.rs` 1 | `:16` |
| `book/src/overview.md` | `main_thread.rs` 1 | `:26` |
| `book/src/overview.md` | `logging/mod.rs` 1 | `:29` |
| `book/src/overview.md` | `watchdog/mod.rs` 1 | `:17` |
| `book/src/roadmap.md` | `keyboard_hook_callback.rs` 2 | `:1044`, `:1045` |
| `book/src/roadmap.md` | `bench.rs` 1 | `:610` |
| `book/src/config/README.md` | `README.md` 1 | `:5` |
| `book/src/config/triggers-conditions.md` | `README.md` 1 | `:132` |

The other 7 links on pages the lane does not edit point into `src/config/default_config.ron`. They stay at `f4c1fb6` and need nothing: a permalink is read at the sha it names, and the file at that sha has not changed.

### 9.3 Swept and unchanged

`book/src/config/README.md:74` (the RON escapes), `book/src/glossary.md:209` and `:305`, `book/src/config/keys.md:178` and `:187`, `book/src/config/actions.md:353` and `:356`, `book/src/config/known-issues.md:166` (row 98, lane B). Their sentences needed no change; a permalink on them that points into a file this lane edits was re-pinned with the rest.

### 9.4 Q2's four non-config pages

Q2 offered the orchestrator the choice of handing `book/src/architecture.md`, `book/src/glossary.md`, `book/src/build-and-run.md` and `book/src/gaps.md` to the book sync, with the lane writing the exact replacement sentences here. The choice was not taken: C9's file list in the cut names all four, so the lane edited them and the sentences are in commit `d38260a`. No replacement text is handed over.

## 10. Manual checks for the owner

No agent ran any of these. They need a live daemon, injected input or the owner's machine.

| # | Check | How | Note from this lane |
|---|---|---|---|
| M1 | The menu mask key still reaches the input stream after the move | the ignored test `the_menu_mask_key_is_inserted_into_the_input_stream` in `src/platform/input.rs`, run by hand with `--ignored` while Notepad has the focus: 2 of 2 records, nothing typed, no menu opens | not run |
| M2 | The roadmap's own line | `Alt+J` bound to `PressKey("Left")`: the cursor moves in Notepad and no menu bar appears when Alt goes up | not run |
| M3 | The `Text` fix | `Text("a\nb")` gives two lines in Notepad; `Text("a\tb")` moves the focus in a form; a text with `\r\n` gives one line break and not two; a messenger now sends on `\n` | not run |
| M4 | KS-36's app-level half, which no unit test can settle | `PressKey("Up")` in a Remote Desktop or Hyper-V window with NumLock on moves up; `PressKey("RAlt")` acts as AltGr on a `KLLF_ALTGR` layout | **the check that matters most here**: on this machine the arrows and the navigation block get no `0xE0` prefix (section 6), which is exactly known issue 38's residual |
| M5 | The two counters after a minute of ordinary use | the next `[WARN] counters since the last report:` line in `daemon.log` reads `menu_mask_short=0 key_press_short=0`, with D11's meaning | not run |
| M6 | The real hook's latency | hold `Alt+J` bound to `PressKey("Left")` for 2 s and read `longest_callback_us` of the next counters line, before and after the lane | not run |
| M7 | The Pause residual (FU-I3) | `PressKey("Pause")` into a program that shows scan codes, and report what it receives | **on this machine the expected value is `wScan = 0x1D` with no extended flag**, because the OS returns `0xE11D`; not NumLock's `0x45` |
| M8 | The layout residual (FU-I2) | switch the keyboard layout while the daemon runs, then `PressKey` a letter into a program that shows scan codes and report what it receives | the table is read once in `MainThread::new` and is read-only afterwards |

## 11. Follow-ups declared, not implemented

| Id | What | Owner |
|---|---|---|
| FU-I1 | repair a short hook-thread batch: after a count below the batch length, send the key-ups of the strokes that were not inserted | `p3-3.1-held-modifiers` if it touches the hook path's input, otherwise the next lane that does |
| FU-I2 | a per-layout scan table through `MapVirtualKeyEx` plus a layout-change signal | a later lane; the signal must be noted by a window procedure and handled in the drain, and no registration may bypass `hook::installer` |
| FU-I3 | `PressKey("Pause")`: one `KEYBDINPUT` cannot carry the documented triple | the lane that adds the raw stroke (FU-I4), or the owner through M7. On this machine the press goes out as `0x1D`, not as NumLock's `0x45` |
| FU-I4 | the raw stroke for feature 5, the replay buffer's raw stroke | the feature 5 lane: one arm of `Stroke`, one arm of the exhaustive `input_of` match, one recorder entry. A declared deviation from `spec.md:11-12`, confirmed by the orchestrator: no production code would construct it here and dead code under `-D warnings` is not accepted |
| FU-I5 | **opened by this lane.** A measured scan code differs from Microsoft's table in a way that changes what the lane sends: no extended flag on ten navigation keys, `0x54` for Print Screen, `0xE11D` for Pause | the lane that next touches the table, or the owner through M7 and M8 |
| FU-W1 | `src/logging/writer.rs:228-241` still describes the old warning rule | its own lane; the file is in the cut's "must not change" list and was not touched |
| FU-B1 | the book pages this lane does not edit | the Phase 3 book sync, with the anchors of section 9 |

Recommendation from the cut, repeated here: the orchestrator adds FU-I1 to FU-I5 to `phase-3/follow-ups.md` with the owners above.

## 12. What was not run

- No daemon, no `swch`, no hook or raw-input installer, no `SendInput` and no input injection of any kind, no registry write, no system setting changed. The only Win32 calls made outside the test suite are the read-only queries of the probes: `MapVirtualKeyW`, `MapVirtualKeyExW`, `GetKeyboardLayout`, `GetKeyboardLayoutNameW` and one `PeekMessageW` on the probe's own thread.
- No ignored test was run. The 12 ignored tests at HEAD are `bench::latency_bench`, `core::executor::tests::the_win32_runner_opens_a_url`, `core::executor::tests::the_win32_runner_types_a_text`, the three `engine::scenarios::manual_checks` tests, `hook::ipc_server::tests::hold_the_daemon_pipe_name_for_a_manual_start`, `platform::desktop::tests::input_is_on_this_desktop_while_a_human_uses_it`, `platform::focus::tests::a_save_as_dialog_reads_as_a_dialog_with_a_focused_control`, `platform::foreground::tests::the_foreground_cache_names_the_focused_notepad`, `platform::input::tests::the_menu_mask_key_is_inserted_into_the_input_stream` (M1) and `system::registry::tests::live_registry_with_the_language_hotkey_not_assigned_has_no_combination`.
- No `cargo test --release` as a suite. The only ignored run is the bench probe of section 5, with the exact command of `src/bench.rs:10`.
- No merge, no push, no tag, no branch deletion, no `--amend`, no `--force`, no `--no-verify`, no `reset --hard`, no `stash`, no `clean`. `master` and `origin/master` are untouched.
- The official bench - three runs on P and three on H, in the tester's own worktrees - is not this lane's.

## 13. Final gate on HEAD

`d38260a`, clean working tree:

| Gate | Result | Log |
|---|---|---|
| `cargo fmt --check` | 0 | `logs/head-fmt.log` |
| `cargo check --all-targets --locked` | 0 | `logs/head-check.log` |
| `cargo clippy --all-targets --locked -- -D warnings` | 0 | `logs/head-clippy.log` |
| `cargo test --locked` | 0 - 1097 passed, 0 failed, 12 ignored, plus 7 ipc tests | `logs/head-test.log` |
| `mdbook build book -d <orch>/p3-3.1-input-module/book` | 0 | `logs/c9-final-mdbook.log` |

Working-copy note: the checkout is CRLF (`core.autocrlf=true`) and `cargo fmt` rewrites the files it formats with LF endings, so the CRLF endings were restored before every commit of this lane. At HEAD no tracked file has mixed endings (613 CRLF-only, 6 empty, 3 LF-only, 0 mixed); the three LF-only files are `.claude/workflows/ks-lane.js`, `.claude/workflows/ks-phase.js` and `docs/ks-orch/phase-3/uiaccess-scope.workflow.js`, none of which this lane touched.

DONE

## 14. Fix round (review round 1 and test round 1): C10 to C13

Four commits on `fix/input-module` after `d38260a`, red-first, no amend, no push. The rulings of `rulings.md`
("questions of Revision 4" and "test round 1") and `cut.md` Revision 4 (D17) are implemented as written;
ruling F2 was withdrawn by the orchestrator before C10 was committed, so the RCtrl assertion message at
`src/hook/main_thread.rs` was left exactly as it was.

| # | sha | subject | files | gates on that commit |
|---|---|---|---|---|
| C10 | `52ba547` | Input: the extended flag follows Microsoft's documented key list | 3 files, +292/-134 | fmt 0, check 0, clippy 0, test 1099 / 0 / 12, ipc 7 |
| C11 | `3edcd0f` | Input: push_mask refuses a batch that has no room for the mask | 2 files, +29/-4 | fmt 0, clippy 0, test 1100 / 0 / 12, ipc 7 |
| C12 | `6381f59` | Scan: the watchdog's three scans are pinned to the code reader | 1 file, +58 | fmt 0, check 0, clippy 0, test 1101 / 0 / 12, ipc 7 |
| C13 | `dfaf7b5` | Docs: the extended flag in the book, the known issues and the permalinks | 9 files, +141/-141 | fmt 0, check 0, clippy 0, test 1101 / 0 / 12, ipc 7, mdbook 0 |

Full shas: C10 `52ba5478dae74eaf9089266aa8a152db8f5ded63`, C11 `3edcd0f6399a5c8132489c0566cfe1b2a9f6dc35`,
C12 `6381f5962c53d7d7afca28ded4aa8c49667e86ec`, C13 `dfaf7b5178827b2dcc3a79928ac3614e13b53526`.

### 14.1 Red-first evidence

| Commit | Test | Predicted by the cut | Actual red |
|---|---|---|---|
| C10 | `platform::input::tests::the_table_holds_the_scan_codes_of_the_layout_independent_keys` and `hook::main_thread::tests::every_key_record_carries_its_scan_code_and_the_extended_flag` | twenty lines, `VK_INSERT:` ... and `the Left key-down carries no extended flag` | the same twenty lines in the same order (documented flag, then the rule) and the same assertion at `src\hook\main_thread.rs:1061:9`; the only difference is that a key prints as `VIRTUAL_KEY(45)`, not `VK_INSERT` (`logs/c10-red.log`) |
| C11 | `platform::input::tests::a_full_batch_takes_no_mask`, in the statement form `batch.push_mask();` | `index out of bounds: the len is 16 but the index is 16` | exactly that, at `src\platform\input.rs:77:9` (`logs/c11-red.log`); the committed test uses the final form, which does not compile before C11 |
| C12 | the new pin, with each of M10, M10a and M10b applied in turn | each mutation fails the new test and the message names the site | exactly that, one failure in the whole library each time (`logs/c12-m10.log`, `logs/c12-m10a.log`, `logs/c12-m10b.log`) |
| C13 | none | none | a docs commit has no test |

### 14.2 The pin of C12, and its three reds

- **Mechanism.** `the_watchdog_scans_read_their_ranges_through_the_code_reader` reads this file's own code
  through `scan::code_lines` and requires each of the three scan functions - `the_watchdog_injects_no_input`,
  `no_key_data_leaves_the_raw_input_read`,
  `the_buffered_read_answers_through_the_method_that_clears_its_buffer` - to contain a code line with the call
  `fn_lines(`. A local helper `test_fn_lines` delimits a function inside the tests module, which the shared
  `scan::fn_lines` does not look at. The three scans are untouched, no dependency is added and no production
  line changes; `src/scan.rs` keeps its own pin of the reader.
- **Red, M10** (the `allowed` ranges of the first scan read raw lines): `no_key_data_leaves_the_raw_input_read
  does not take its range from scan::fn_lines`, `test result: FAILED. 1100 passed; 1 failed; 12 ignored`.
- **Red, M10a** (the ranges of the injection scan): `the_watchdog_injects_no_input does not take its range from
  scan::fn_lines`, the same result line.
- **Red, M10b** (the range of the buffered read): `the_buffered_read_answers_through_the_method_that_clears_its_buffer
  does not take its range from scan::fn_lines`, the same result line.
- **Restore.** `src/hook/watchdog/mod.rs` SHA256 `59A5204C4E23BC3E75152FF551F70B88E57E04CB1CBC36A1F63F457B610D34E7`
  before each mutation and after each revert. No mutation was committed; `git status --short` is empty.
- **What the pin is not.** It is a source pin of the three call sites, not a behavioural proof that a range has
  the right shape; the range shape is `src/scan.rs`'s own pin.

### 14.3 The K1-I1 Unicode pin, re-proved against D17

The cut asks that pin to also cover that the documented list is not consulted for a Unicode stroke. No unit in
`0xE000`-`0xE0FF` can do that, because no key of Microsoft's list sits there, so the test now also runs the units
`0x5B`, `0x1D` and `0x4B` - the codes of LWin, RCtrl and Left, which are on the list. With them the cut's own
bite fires: a temporary edit that consulted `EXTENDED` in the Unicode arm failed the test with `the U+005B record
carries KEYEVENTF_EXTENDEDKEY` (`logs/c10-pin-bite-unicode.log`); `src/platform/input.rs` SHA256
`CDA59212CABF690CD0C84C345AB32C6E917A8950FF0C1F0D61C71321ACCC8278` before the bite and after the revert.

### 14.4 Deviations from the cut and the rulings

1. **C10's red prints `VIRTUAL_KEY(45)`**, not `VK_INSERT` as the cut's predicted report has it: `VIRTUAL_KEY`'s
   `Debug` prints the code. The twenty lines, their order and the assertion are as predicted.
2. **The Unicode pin gained three units** (section 14.3); without them the bite the cut asks for cannot fail.
3. **F2 was withdrawn** by the orchestrator; the RCtrl message was not touched.
4. **C11's row 103 wording**: the cut writes the new Status as `**Open**`; the page writes plain `Open` for every
   other open row, so plain `Open` is used.
5. **C13 re-pinned `book/src/gaps.md:285`** - the "Status at [`8178926`]" commit link now names `6381f59`. The cut
   lists `gaps.md` as "re-pin only"; the sentence is otherwise unchanged and stays true at the new sha.
6. **C13 re-derived 94 ranges, not 93**: `README.md` also changed between `8178926` and `6381f59` (C9 touched it)
   and one link (`build-and-run.md:318`, `README.md?plain=1`) points into it.
7. **C13 repaired one label**: `architecture.md:235` carried the label `keyboard_hook_callback.rs:417-417` against
   the single-line URL `#L417`; it is now `423-423` against `#L423`.
8. **The commit trailer names MiniMax-M4 5.5**, as in round 1.

### 14.5 What D17 makes false in this record

- **Section 4.5** (C6's pin): the record test no longer derives the Left flag from the table; it asserts the flag
  outright. The flag is no longer a function of what `MapVirtualKeyW` returned.
- **Section 6**: the column "Flag the lane sends" is wrong for the ten navigation keys - they now carry
  `KEYEVENTF_EXTENDEDKEY` - and the attribution to the layout is wrong: the cause is the Windows build, on which
  the layouts `0x04090409` and `0x04190419` agree (R1-M1). The 32-bit measured values leave the test; the
  documented low bytes and the flag per key stay.
- **Deviation 4** (C6 corrected the expected scan codes to the measured ones): those corrected values are no
  longer the expected ones; the test asserts Microsoft's documented low byte and D17's rule.
- **Deviation 5** (C6's CHANGELOG clause): the unreleased entry was rewritten in place in C10, so the clause
  "a key whose table entry carries no `0xE0` prefix is sent without the flag" is gone.
- **Section 10, M4**: "on this machine the arrows and the navigation block get no `0xE0` prefix, which is exactly
  known issue 38's residual" no longer holds; the record carries the flag, so M4's first half is expected to be
  testable. M7 is unchanged (`wScan = 0x1D`, no flag).
- **Section 11**: FU-I5 is re-scoped to Print Screen (`0x0054` against `0xE037`) and Pause (`0xE11D` against
  `0xE11D45`); the ten navigation keys leave it. FU-I2's premise is ruled out for those ten keys and it stays only
  for character keys after a layout switch. FU-I7 is new: a build that prefixes a key Microsoft's list does not
  name; the rule keeps the OS's prefix, so nothing breaks and the list would need the key.

### 14.6 C13: the permalink record

Rule as in C9 (cut D15, K1-I5, K1-M7, Q4): the sha is `git rev-parse HEAD` at the start of the commit, here
`6381f59`, the last code commit. Counts are occurrences, measured with `rg --count-matches -F`.

- **Before:** 148 occurrences of `blob/8178926/` in eight files (architecture.md 69, known-issues.md 22,
  glossary.md 21, actions.md 19, build-and-run.md 8, keys.md 7, gaps.md 1, errors.md 1).
- **After:** 148 occurrences of `blob/6381f59/` in the same eight files, 0 left at `8178926`, and no other mention
  of `8178926` anywhere in the repository. Every other sha (`f4c1fb6`, `7cb3521`, `6d67816`, the commit links) is
  untouched.
- **Ranges:** 94 re-derived from the diff between the two shas (keyboard_hook_callback.rs 41, main_thread.rs 35,
  watchdog/mod.rs 11, input.rs 6, README.md 1); 51 identical; 3 file links without a range. The 11 watchdog
  ranges came out identical, because C12's test sits after every line they cite.
- **Checks:** no cited range lies outside its file at `6381f59`; the first and last cited line of every re-derived
  range is the line it was at `8178926`; labels agree with their URLs (145 links with a range, 0 mismatches).
  Full table: `logs/c13-repin.tsv`, report `logs/c13-repin-report.txt`, label check `logs/c13-label-check.txt`.
- **Book and examples:** `mdbook build book -d <orch>/p3-3.1-input-module/book` exits 0 (`logs/c13-mdbook.log`);
  the published RON examples of the nine edited pages are byte-identical to HEAD, and all 15 blocks of
  `actions.md` and `README.md` load through the validation harness (`logs/c13-cfgcheck.log`,
  `logs/c13-cfgcheck-wrapped.log`); `git diff` removes no `### ` heading and no `<a id=` anchor.
- **Not in this commit:** row 34's Fixed link, which names the branch (R1-M3, the merge step).

### 14.7 Final gate on HEAD, and what was not run

`dfaf7b5`, clean working tree: `cargo fmt --check` 0 (`logs/fix-head-fmt.log`), `cargo check --all-targets
--locked` 0 (`logs/fix-head-check.log`), `cargo clippy --all-targets --locked -- -D warnings` 0
(`logs/fix-head-clippy.log`), `cargo test --locked` 0 - 1101 passed, 0 failed, 12 ignored, plus 7 ipc tests
(`logs/fix-head-test.log`).

Working-copy note: the checkout is CRLF and `cargo fmt` was never run as a writer in this round; every edit was
made with CRLF endings, and the touched files were checked for bare LF before each commit (0 in
`src/platform/input.rs`, `src/hook/main_thread.rs`, `src/hook/keyboard_hook_callback.rs`,
`src/hook/watchdog/mod.rs` and `CHANGELOG.md`).

Not run: the latency bench (R21 and R22 on the new HEAD are the tester's, in test round 2), any ignored test, the
daemon, `swch`, any hook or raw-input installer, any `SendInput` or input injection, any registry write.

FIX ROUND DONE

## 15. Fix round 2 (review round 2 and test round 2): C14 and C15

Two commits on `fix/input-module` after `dfaf7b5`, both test-only plus one comment clause, red-first, no amend, no push. The rulings are `rulings.md`, last section ("review round 2 and test round 2"), and `cut.md` Revision 5. No production line changes in either commit and no behaviour changes, so there is no CHANGELOG entry, and the bench of test round 2 on `dfaf7b5` stands for the new HEAD.

| # | sha | subject | files | gates on that commit |
|---|---|---|---|---|
| C14 | `0a2819a` | Input: the table test pins the OS prefix and the rule, not the outcome | `src/platform/input.rs`, +40/-7 | fmt 0, check 0, clippy 0, test 1102 / 0 / 12, ipc 7 |
| C15 | `5c67875` | Scan: the watchdog pin counts every range it takes from the code reader | `src/hook/watchdog/mod.rs`, +18/-6 | fmt 0, check 0, clippy 0, test 1102 / 0 / 12, ipc 7 |

Full shas: C14 `0a2819aff3870a9b0780cb7b6934692251bfd3c1`, C15 `5c678757a257d0984843c6b2328b3c6cfb4353b8`.

### 15.1 Red-first evidence

| Commit | Temporary edit on the parent, reverted and never committed | Red | Green |
|---|---|---|---|
| C14 | the new test plus the OS-prefix disjunct removed from the rule (M9) | `the OS prefix gives the flag even for a key off the list` at `src\platform\input.rs:926:9`, `test result: FAILED. 1101 passed; 1 failed; 12 ignored` (`logs/c14-red-m9.log`) | the test passes on the parent and at C14 |
| C14 | the table test pointed at a table that prefixes `VK_RETURN` (`0xE01C`) | `VIRTUAL_KEY(13): the record's extended flag is true, expected false` at `src\platform\input.rs:912:9` (`logs/c14-red-outcome.log`) | the same substitution passes at C14 (`logs/c14-green-outcome.log`) |
| C15 | M12b, the same ranges from a local brace-balancing helper plus a dummy `fn_lines(` call | none: `test result: ok. 1102 passed; 0 failed; 12 ignored` and ipc 7 (`logs/c15-c14-decoy.log`) | at C15 `no_key_data_leaves_the_raw_input_read takes every range from scan::fn_lines`, `test result: FAILED. 1101 passed; 1 failed; 12 ignored` (`logs/c15-c15-decoy.log`) |
| C15 | one range of `no_key_data_leaves_the_raw_input_read` back in its pre-C2 raw-line form, the other two left on the reader | none: `test result: ok. 1102 passed; 0 failed; 12 ignored` and ipc 7 (`logs/c15-c14-range.log`) | at C15 the same assertion and the same result line (`logs/c15-c15-range.log`) |

`src/platform/input.rs` and `src/hook/watchdog/mod.rs` were restored to their committed bytes after every temporary edit; the driver prints `RESTORED_HASH_EQUAL=True` each time (`tools/r3_c14.py`, `tools/r3_c15.py`). Nothing of the temporary edits was committed: `git diff dfaf7b5..HEAD` is 2 files, +58/-13, and every added line is inside a `mod tests` or is a comment line (`tools/r3_scope_check.py`: 0 added lines outside the tests modules that are not comments).

### 15.2 What C14 and C15 changed

- **C14, R2-F1.** `the_os_prefix_sets_the_flag_for_a_key_that_is_not_on_the_list` builds a synthetic `ScanTable` whose `raw[VK_A]` is `0xE01E` and asserts that the OS prefix alone gives `KEYEVENTF_EXTENDEDKEY` to a key the list does not name.
- **C14, R2-M1.** The table test asserts the documented outcome for the keys of Microsoft's list only; for a key whose documented flag is `false` the rule line of D17 is the assertion. The rule line still asserts no flag for those keys on this build.
- **C14, R2-M2.** One clause in the doc comment of `EXTENDED_KEYS`: Microsoft's table carries a Power row (`0xE05E`) that the list does not hold, the prose list of the same page does not name Power either, and the key is unreachable today. The raw literal `VIRTUAL_KEY(0x5E)` is not added.
- **C15, R2-F2 / R2-M3.** `the_watchdog_scans_read_their_ranges_through_the_code_reader` counts the calls whose text is `fn_lines(&text,` per body and asserts **1** for `the_watchdog_injects_no_input`, **3** for `no_key_data_leaves_the_raw_input_read` and **1** for `the_buffered_read_answers_through_the_method_that_clears_its_buffer`, and asserts that no line of the body pairs `position(` with `trim()`. The three scans are untouched. The limit that a range computed in a helper outside the body is not caught is stated in the comment of the test.

### 15.3 Deviations from the rulings and the cut

1. **The new test of C14 carries one assertion more than the tester's closing test**: it asserts first that `VK_A` is off `EXTENDED_KEYS`, so that the test cannot pass for the wrong reason if the list ever gains the key. The closing test's own assertions are unchanged, including the message.
2. **The doc comment of the table test was reworded** with the outcome-line change, so that it no longer says every key is checked against the documented outcome. It is a comment inside the tests; the only comment clause outside the tests is the Power clause of `EXTENDED_KEYS` (R2-M2).
3. **C14 applies R2-M1 in its literal form** - the outcome line is dropped for every key whose documented flag is `false`, not only for the four keys Microsoft's table gives a prefixed form - which is the first of the reviewer's two shapes. The rule line still pins "no flag" for all of them on this build.
4. **The C15 pin assembles its two idiom tokens** (`concat!("posi", "tion(")` and `concat!("tri", "m()")`) where the reviewer wrote plain literals, as the rest of this file's scans do, so that a test does not match itself. The counted call token `fn_lines(&text,` is the reviewer's.
5. **The commit trailer names MiniMax-M4 5.5**, as in the earlier rounds.

### 15.4 Final gate on HEAD, and what was not run

`5c67875`, clean working tree: `cargo fmt --check` 0 (`logs/fix2-head-fmt.log`), `cargo check --all-targets --locked` 0 (`logs/fix2-head-check.log`), `cargo clippy --all-targets --locked -- -D warnings` 0 (`logs/fix2-head-clippy.log`), `cargo test --locked` 0 - 1102 passed, 0 failed, 12 ignored, plus 7 ipc tests (`logs/fix2-head-test.log`).

Working-copy note: the checkout is CRLF and `cargo fmt` was never run as a writer in this round; every edit was made with CRLF endings, and the two touched files carry 0 bare LF before each commit.

Not run: the latency bench (the bench of test round 2 on `dfaf7b5` stands, as neither commit changes a production line), any ignored test, the daemon, `swch`, any hook or raw-input installer, any `SendInput` or input injection, any registry write. The only Win32 call outside the test suite was a read-only `MapVirtualKeyW` probe (`0x5E` gives 0 in modes 0 and 4), which backs the Power clause of the comment.

FIX ROUND 2 DONE
