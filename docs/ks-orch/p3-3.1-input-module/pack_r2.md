# Context pack r2 - lane `p3-3.1-input-module` (roadmap item 3.1, KS-36)

Scout: project-analyst. Read-only; no build, no test, no git change was made in producing this pack.
Everything below was read at the HEAD named in section 1. Where a lane document cites an anchor that has
moved, the current anchor is given.

---

## 1. State

| Fact | Value |
|---|---|
| Repository / branch | `C:/projects/switch-rs`, `fix/input-module` |
| HEAD | `dfaf7b5178827b2dcc3a79928ac3614e13b53526` (`dfaf7b5`) |
| Base | `master` = `fc97949`; 13 commits over it; tree clean |
| Round-2 scope | C10-C13 only, plus the closure of the round-1 findings |

Commits, oldest first: `1130882`, `eae9dff`, `6e61758`, `35b0920`, `b76df14`, `cf749c9`,
`d3925bc`, `8178926`, `d38260a` (C9, end of round 1), then the fix round `52ba547`,
`3edcd0f`, `6381f59`, `dfaf7b5`.

| # | sha | subject | files (`git diff --stat`) | gates the developer reports |
|---|---|---|---|---|
| C10 | `52ba547` | Input: the extended flag follows Microsoft's documented key list | `CHANGELOG.md` 13, `src/hook/main_thread.rs` 25, `src/platform/input.rs` 388 (3 files, +292/-134) | fmt 0, check 0, clippy 0, test 1099/0/12, ipc 7 (`impl.md:566`) |
| C11 | `3edcd0f` | Input: push_mask refuses a batch that has no room for the mask | `src/hook/keyboard_hook_callback.rs` 8, `src/platform/input.rs` 25 (2 files, +29/-4) | fmt 0, clippy 0, test 1100/0/12, ipc 7 (`impl.md:567`) |
| C12 | `6381f59` | Scan: the watchdog's three scans are pinned to the code reader | `src/hook/watchdog/mod.rs` 58 (1 file, +58) | fmt 0, check 0, clippy 0, test 1101/0/12, ipc 7 (`impl.md:568`) |
| C13 | `dfaf7b5` | Docs: the extended flag in the book, the known issues and the permalinks | 9 book files, +141/-141 (`architecture.md` 106, `audit.md` 2, `build-and-run.md` 18, `config/actions.md` 38, `config/errors.md` 4, `config/keys.md` 14, `config/known-issues.md` 48, `gaps.md` 4, `glossary.md` 48) | fmt 0, check 0, clippy 0, test 1101/0/12, ipc 7, mdbook 0 (`impl.md:569`) |

Gate evidence on disk (not re-run by me): `logs/c10-fmt.log` `FMT_EXIT=0`, `logs/c10-check.log`
`CHECK_EXIT=0`, `logs/c10-clippy.log` `CLIPPY_EXIT=0`; the same three for `c11-*`, `c12-*`,
`c13-*`; on HEAD `logs/fix-head-{fmt,check,clippy,test}.log`. The HEAD test summary is quoted in
`impl.md:676-678`: "1101 passed, 0 failed, 12 ignored, plus 7 ipc tests".

Trailers name `Co-Authored-By: Claude MiniMax-M4 5.5 <noreply@anthropic.com>` (`impl.md:632`,
deviation 8); CLAUDE.md's git-flow rule names `Opus` for every role but the tester (`Sonnet`).

---

## 2. What the rulings asked, commit by commit

| Ruling | Requirement | Claimed by | Where it is | Does it say that? |
|---|---|---|---|---|
| R1-I1 | new rule: the flag for the documented list when the OS gives no prefix; Pause, mask, Unicode, table shape, the read-only test, the hook-path cost. Q8: `wScan` stays the low byte, the flag carries the prefix | C10 | `src/platform/input.rs:236-278` (rule), `:169-206` (list, 36), `:211-224` (index), `:866-914` (the rewritten test), `:918-936`, `:941-977` (the two new tests) | Yes: `input.rs:244-249` = `if w_scan != 0 && (((raw >> 8) & 0xFF) == 0xE0 || EXTENDED.get(usize::from(vk.0)).copied().unwrap_or(false))`. Three points of difference with the cut's wording: 3.6 |
| R1-I1 (2nd half) | `audit.md:680`, row 38 and the CHANGELOG say exactly what the code does | C10, C13 | `book/src/audit.md:680`, `book/src/config/known-issues.md:82`, `CHANGELOG.md:375-382` | Yes: audit.md and row 38 carry the same sentence; the CHANGELOG the same rule and the same three exclusions (section 5) |
| R1-I2 | restore row 103's caveat about Insert / `Shift+Insert` (MC6); correct `actions.md:358` | C13 | `book/src/config/known-issues.md:171`, `book/src/config/actions.md:358` | Yes: the first clause is back ("...with its scan code and, for the keys of Microsoft's extended-key list, the extended-key flag (KS-36): whether `Shift+Insert` pastes in every terminal is not verified (manual check MC6)"); actions.md now says "whether `Shift+Insert` pastes in every terminal" instead of "the scan code of the keystroke" |
| R1-M1 | the missing prefix is a property of the OS build, not the layout | C10, C13, report | `input.rs:856-864`, `main_thread.rs:1035-1041`, `keys.md:226`, `impl.md:630-648` | Yes: the four places name the Windows build (10.0.26300) and the two layouts that agree; "layout" is no longer the cause |
| R1-M2 | `push_mask` gets a capacity check | C11 | `input.rs:77-87`, test `:1120-1131` | Yes: `if self.len + 2 > BATCH_CAPACITY { return false; }`, returns `bool` |
| R1-M3 | row 34's Fixed link names a commit | **not done, by design** | `known-issues.md:78` still links `.../commit/fix/input-module` | The ruling keeps R1-M3 with the merge step (`rulings.md`) |
| R1-M4 | the flag assertion no longer depends on the OS build | C10 | `input.rs:775-863` (`DOCUMENTED: &[(VIRTUAL_KEY, Option<u8>, bool)]`), test `:866-914` | Partly: the documented low bytes and the rule are build-independent, but the *outcome* assertion for the five keys outside the list is not (7, Q3) |
| F1 (RED) | the three watchdog scans are pinned; M10, M10a, M10b each fail a test that names the site; no scan weakened, no dependency, no hook-path change | C12 | `watchdog/mod.rs:2845-2876` (the pin), `:2824-2838` (`test_fn_lines`) | Yes for the three mutations (`logs/c12-m10.log:1133,1139`, `logs/c12-m10b.log:1143,1149`). The pin's limit: 7, Q1 |
| F2 | **withdrawn** by the orchestrator; no change anywhere | - | `main_thread.rs:1091-1092` unchanged | The message "the RCtrl key-down carries no extended flag" is the correct failure text of an assertion that checks the flag *is* set (`rulings.md`, F2) |
| F3 | same as R1-M2 | C11 | as R1-M2 | Yes |
| F4 | same as R1-M4 | C10 | as R1-M4 | Partly (7, Q3) |
| F5 | C11 adds the comment naming the overflow loop's dependency on `send_counted` | C11 | `keyboard_hook_callback.rs:345-346` | Yes, comment only |

Declared deviations, `impl.md:614-628`: the red prints `VIRTUAL_KEY(45)` not `VK_INSERT`; the
Unicode pin gained three units; F2 withdrawn; row 103's status is plain `Open`; `gaps.md:285`
re-pinned; 94 ranges re-derived, not 93; one label repaired (`architecture.md:235`); the trailer names
MiniMax-M4. Each was checked against the tree (sections 2 and 6): none contradicts the code.

---

## 3. D17 as implemented

### 3.1 The rule

`src/platform/input.rs:236-278`, the `Stroke::Key` arm at `:237-255`: `let raw =
table.lookup(vk);` (`:239`), `let w_scan = (raw & 0xFF) as u16;` (`:240`), then
`:244-249`

```rust
            if w_scan != 0
                && (((raw >> 8) & 0xFF) == 0xE0
                    || EXTENDED.get(usize::from(vk.0)).copied().unwrap_or(false))
            {
                flags |= KEYEVENTF_EXTENDEDKEY;
            }
```

`wVk = vk`, never zeroed (`:253`); `KEYEVENTF_SCANCODE` never set; `time = 0` (`:270`);
the sentinel on every record (`:271`). Cut D17 states the same rule term for term.

### 3.2 List, index, exclusions

- `const EXTENDED_KEYS: [VIRTUAL_KEY; 36]` (`input.rs:169-206`), one entry per line, 170-205. The
  36 names, in order: `VK_CANCEL`, `VK_LWIN`, `VK_RWIN`, `VK_APPS`, `VK_SLEEP`, `VK_DIVIDE`,
  `VK_RCONTROL`, `VK_RMENU`, `VK_BROWSER_BACK`, `VK_BROWSER_FORWARD`, `VK_BROWSER_REFRESH`,
  `VK_BROWSER_STOP`, `VK_BROWSER_SEARCH`, `VK_BROWSER_FAVORITES`, `VK_BROWSER_HOME`, `VK_END`,
  `VK_LEFT`, `VK_RIGHT`, `VK_UP`, `VK_DOWN`, `VK_VOLUME_MUTE`, `VK_VOLUME_DOWN`,
  `VK_VOLUME_UP`, `VK_MEDIA_NEXT_TRACK`, `VK_MEDIA_PREV_TRACK`, `VK_MEDIA_STOP`,
  `VK_MEDIA_PLAY_PAUSE`, `VK_LAUNCH_MAIL`, `VK_LAUNCH_MEDIA_SELECT`, `VK_LAUNCH_APP1`,
  `VK_LAUNCH_APP2`, `VK_INSERT`, `VK_HOME`, `VK_PRIOR`, `VK_DELETE`, `VK_NEXT`.
  **The cut's list, name for name and in the same order** (cut.md Revision 4, the 36-entry table).
  Membership only, no scan code and no flag (`input.rs:163-168`).
- `const fn extended_index() -> [bool; 256]` (`:211-222`) builds the index at compile time and
  refuses a list entry above `0xFF`; `const EXTENDED: [bool; 256] = extended_index();` (`:224`).
- The read (`:248`) has the same out-of-range shape as `ScanTable::lookup` (`:127-129`), so a
  key above `0xFF` cannot panic.
- Exclusions, each verified absent from the list: Print Screen, Pause, NumLock, Enter, right Shift - the
  module doc says so (`input.rs:168`).
- Untranslated codes: `w_scan != 0` is the first term (`:244`), so a code the OS does not
  translate (103 on the measured build, the mask `0xE8` among them) gets `wScan = 0`, no flag, and
  the list is never consulted.
- The mask `0xE8`: `MENU_MASK_VK: u16 = 0xE8` (`src/core/constants.rs:48`); the record keeps
  `wVk = 0xE8`, `wScan = 0`, no flag.

### 3.3 The Unicode arm

`input.rs:257-262`: `KEYEVENTF_UNICODE` plus `KEYEVENTF_KEYUP` on the up stroke,
`wVk = VIRTUAL_KEY(0)`, `wScan = unit` (`:263`); it reads neither the table nor the list. The
K1-I1 pin (`:1176-1207`) now runs the units `0xE000`, `0xE0FF`, `0x5B`, `0x1D`, `0x4B`
(`:1179-1186`); the last three are the codes of LWin, RCtrl and Left and are on the list, which is what
makes the list-not-consulted property observable (`impl.md:605-613`; red at
`logs/c10-pin-bite-unicode.log`).

### 3.4 The table representation

`input.rs:123-149`: `struct ScanTable { raw: [u32; 256] }`, `lookup -> u32` (`:127-129`),
`from_map_virtual_key()` (`:133-143`, the only `MapVirtualKeyW` call site, with a SAFETY
comment), `ScanTable::ZERO` (`:119-121`); `init_scan_table()` (`:150-152`) is called on the
main thread in `MainThread::new` **before** the `installed` check
(`main_thread.rs:718-729`, call at `:721`). One representation only: no `ScanEntry`, no `u16`
table, no second flag bit.

### 3.5 The tests that pin each of these

| Property | Test | Line |
|---|---|---|
| the rule per key against the documented low byte and prefix | `the_table_holds_the_scan_codes_of_the_layout_independent_keys` | `input.rs:866-914` (data `:775-863`) |
| index and list cannot disagree | `the_extended_key_index_agrees_with_the_documented_list` | `input.rs:918-936` |
| no flag with `wScan == 0` (mask, zero table, key above 0xFF) | `a_record_without_a_scan_code_never_carries_the_extended_flag` | `input.rs:941-977` |
| a zero-table batch has no scan code and no flag | `a_batch_built_with_the_zero_table_has_no_scan_code_and_no_flag` | `input.rs:978-997` |
| the process table is what `MapVirtualKeyW` returns | `the_process_table_is_what_map_virtual_key_returns` | `input.rs:999-1016` |
| the Unicode arm reads no table and no list | `a_unicode_stroke_is_the_unit_itself_with_no_extended_flag` | `input.rs:1176-1207` |
| a private-use unit keeps its unit | `text_strokes_keeps_a_private_use_unit_and_its_record_has_no_extended_flag` | `input.rs:1084-1118` |
| the mask key: vk 0xE8, `wScan == 0`, no flag, sentinel | `the_menu_mask_key_is_vk_e8_down_then_up_tagged_with_the_sentinel` | `input.rs:1269-1289` |
| the Left record carries the flag outright | `every_key_record_carries_its_scan_code_and_the_extended_flag` | `main_thread.rs:1043-1096` (Left down `:1061-1063`, up `:1075-1077`, RCtrl `:1081-1092`) |

### 3.6 Where the implementation differs from cut.md D17

1. **The cost sentence.** D17: "the key-to-action path changes by at most one load and one branch per key
   record, and by nothing at all for an ordinary key." The code charges the load and the branch to every
   record whose `wScan != 0` and whose code the OS did not prefix - an ordinary letter key is such a
   record (`raw = 0x001E` for `A`), so the read at `input.rs:248` happens for it too. "Nothing
   at all" holds only for a key the OS does not translate. The narrower sentence of the same section
   ("one bounds-checked read of a 256-byte `const` array in `.rodata` and one branch") and C10's
   commit message are correct.
2. **The test asserts the outcome, not only the rule, for the keys outside the list.** D17 (Q9): "the test
   therefore asserts the rule for those keys, not the outcome." The test asserts both
   (`input.rs:895-900` the outcome, `:901-909` the rule). On this build they agree for every key of
   `DOCUMENTED`; for the five excluded keys the outcome is a per-build fact (7, Q3).
3. **The list is not exactly "the virtual keys whose documented Scan 1 Make code carries the `0xE0`
   prefix and which have a virtual key of their own".** Microsoft's table gives the Power key
   (`Keyboard Power` / `System Power Down`) the Scan 1 Make code `0xE05E`, and `VK_POWER` (0x5E) has
   a virtual key of its own; `VK_POWER` is **not** in `EXTENDED_KEYS` (`:169-206`), and the
   measured OS prefix set of Revision 4 does not contain 0x5E either, so a `PressKey("Power")` record
   carries no flag on this build. The cut's list of 36 does not name it either, so the code matches the cut -
   but the cut's own definition of the set does not hold for that row of the table.
4. **D17's claim about the NumLock sentence is stale.** D17: the sentence "is not considered an extended
   key despite appearing in the extended key name table" "is not on the page as read (unverified)". The page
   fetched on 2026-12-06 **does** carry it ("Note that the *Num Lock* key has a separate scan code from the
   *Pause* key ..., and is not considered an extended key despite appearing in the extended key name table.
   The right-hand *Shift* key is not considered an extended key either; it has a separate scan code
   (`0x36`) instead."). The implementation is unaffected (NumLock and right Shift are excluded, as the
   prose says); the cut's stated basis is wrong. Source:
   <https://learn.microsoft.com/en-us/windows/win32/inputdev/about-keyboard-input>.
5. **The two new tests were never red.** D17 says they "arrive green, because they name symbols that do not
   exist before the commit". C10's demonstrated red is the two *rewritten* tests (`logs/c10-red.log`).

### 3.7 The entries against Microsoft's table (checked row by row)

Source: <https://learn.microsoft.com/en-us/windows/win32/inputdev/about-keyboard-input> (the "Scan Codes"
table). Rows with an `0xE0`-prefixed Scan 1 Make code:

| Microsoft's row (Scan 1 Make) | Virtual key | In the list? |
|---|---|---|
| Arrows 0xE04B / 0xE04D / 0xE048 / 0xE050 | `VK_LEFT`, `VK_RIGHT`, `VK_UP`, `VK_DOWN` | yes (`input.rs:186-189`) |
| Insert / Home / PageUp / Delete / End / PageDown 0xE052 / 0xE047 / 0xE049 / 0xE053 / 0xE04F / 0xE051 | `VK_INSERT`, `VK_HOME`, `VK_PRIOR`, `VK_DELETE`, `VK_END`, `VK_NEXT` | yes (`:202-205`) |
| Right Ctrl / Right Alt 0xE01D / 0xE038; Left and Right GUI, Application 0xE05B / 0xE05C / 0xE05D | `VK_RCONTROL`, `VK_RMENU`, `VK_LWIN`, `VK_RWIN`, `VK_APPS` | yes (`:171-173`, `:176-177`) |
| Keypad Divide 0xE035; Break (note 2) 0xE046; System Sleep 0xE05F | `VK_DIVIDE`, `VK_CANCEL`, `VK_SLEEP` | yes (`:170`, `:174-175`) |
| Consumer media 0xE010 / 0xE019 / 0xE020 / 0xE022 / 0xE024 / 0xE02E / 0xE030 | `VK_MEDIA_*`, `VK_VOLUME_*` | yes (`:190-196`) |
| Consumer AC 0xE032 / 0xE065 / 0xE066 / 0xE067 / 0xE068 / 0xE069 / 0xE06A | `VK_BROWSER_*` | yes (`:178-185`) |
| Consumer AL 0xE021 / 0xE06B / 0xE06C / 0xE06D | `VK_LAUNCH_APP2`, `VK_LAUNCH_APP1`, `VK_LAUNCH_MAIL`, `VK_LAUNCH_MEDIA_SELECT` | yes (`:197-200`) |
| **System Power Down / Keyboard Power 0xE05E** | **`VK_POWER` (0x5E)** | **no** - the one row the cut's definition misses (3.6.3) |
| PrintScreen (note 1) 0xE037 0x0054 | `VK_SNAPSHOT` | no - ruled out by Q10 (`rulings.md`) |
| Pause 0xE11D45 0xE046 0x0045 | `VK_PAUSE` | no - D17's `0xE1` case |
| Num Lock (note 3, legacy) 0x0045 0xE045 | `VK_NUMLOCK` | no - the prose says it is not an extended key |
| Keypad ENTER 0xE01C | none of its own (`VK_RETURN` covers both) | no - D17's Enter case |

---

## 4. The round-1 findings and their closure

| ID | Closure |
|---|---|
| R1-I1 | Closed by C10 (rule, list, index, tests, comment) and C13 (the pages). The three residual points of 3.6 are the round-2 material. |
| R1-I2 | Closed by C13: `known-issues.md:171`, `actions.md:358`. |
| R1-M1 | Closed by C10 (comments), C13 (`keys.md:226`) and `impl.md:630-648`. |
| R1-M2 | Closed by C11: `input.rs:77-87`, test `:1120-1131`, retry loop `keyboard_hook_callback.rs:330-338`. |
| R1-M4 | Closed for the 36 listed keys; the five outside keep a build-dependent outcome assertion (3.6.2). |
| F1 | Closed by C12's pin (`watchdog/mod.rs:2845-2876`); the three mutations are red (`logs/c12-m10*.log`). The pin's own limit: 7, Q1. |
| F2 | Withdrawn; `main_thread.rs:1092` is the correct failure text of an assertion that checks the flag *is* set. |
| F3 | Same as R1-M2, closed by C11. |
| F4 | Same as R1-M4; the cut's CI path (K3-M2) is not needed for the 36 listed keys. |
| F5 | Closed by C11: the comment at `keyboard_hook_callback.rs:345-346`. |

---

## 5. Doc truth

Read at `dfaf7b5`; the line numbers are current (C13 was the last commit).

- **`book/src/audit.md:678`** (heading) and **`:680`** (status line): "not independently verified.
  **Partly fixed** (roadmap item 3.1): every synthesized key press carries the scan code the OS gives the
  key, and `KEYEVENTF_EXTENDEDKEY` for every key on Microsoft's extended-key list, whether or not the OS
  gives that key's code the `0xE0` prefix; Print Screen, Pause and NumLock get no flag, and the
  app-level half - RDP, VM, games, AltGr - is not verified." **Matches the code**
  (`input.rs:244-249`; the three exclusions are absent from the list). The finding text and the
  `Location:` links (pinned to `7cb3521`) are untouched, as CLAUDE.md requires.
- **`book/src/config/known-issues.md:78`** (row 34): status "**Fixed** (roadmap item 3.1): `\n`,
  `\r` and `\r\n` press Enter and `\t` presses Tab"; the Where column still links the branch
  `.../commit/fix/input-module` - R1-M3, the merge step's job.
- **`book/src/config/known-issues.md:82`** (row 38): problem "Not verified: programs that read scan
  codes may take a synthesized Print Screen for SysRq and a synthesized Pause for left Ctrl; the arrows,
  Ins/Del/Home/End/PgUp/PgDn, right Ctrl/Alt, Win, Apps and the keypad Divide carry the extended-key
  flag"; status word for word the sentence of `audit.md:680` (K1-M12 satisfied); Where
  `src/platform/input.rs` (a path, not a link); Audit `KS-36`. **Matches the code**: the named
  keys are all in the list, Print Screen and Pause are not.
- **`book/src/config/known-issues.md:171`** (row 103): first clause restored - "The paste keystroke goes
  out by virtual-key code with its scan code and, for the keys of Microsoft's extended-key list, the
  extended-key flag (KS-36): whether `Shift+Insert` pastes in every terminal is not verified (manual
  check MC6)."; status plain `Open`; Audit `KS-36`. Master's wording
  (`fc97949:book/src/config/known-issues.md`, row 103) said "with scan code 0 and no extended-key flag ...
  whether `Shift+Insert` works in every terminal without the extended flag is not verified"; the
  restored clause matches the code (`Insert` is on the list, `input.rs:202`; the record carries
  `wScan = 0x52` plus the flag) and the old qualifier "without the extended flag" would now be false.
- **`book/src/config/actions.md:358`**: now lists "whether `Shift+Insert` pastes in every terminal"
  where it used to list "the scan code of the keystroke". **Matches the code**. The warning above it
  (`:352-353`) still says "until roadmap item 3.1" - that is the held-modifier half, not this lane
  (Q7).
- **`book/src/config/keys.md:219`** (section 6.8's rule): the code goes to `SendInput` "with the
  scan code the OS gives the key on the daemon's keyboard layout, and with `KEYEVENTF_EXTENDEDKEY` for
  every key on Microsoft's extended-key list, whether or not the OS gives that key's code the `0xE0`
  prefix (Print Screen, Pause and NumLock get no flag)", linking `src/platform/input.rs:226-277` - that
  range is the doc comment and the whole of `input_of` (`:226-235` doc, `:236` the fn), read
  and confirmed. **Matches the code.**
- **`book/src/config/keys.md:226`** (the warning): the flag follows Microsoft's documented list, not
  the OS's prefix; on "the Windows build this page was measured on (10.0.26300)" the OS gives the arrows,
  Home/End, Insert/Delete and PageUp/PageDown no `0xE0` prefix and the module sets the flag anyway; the
  keys that still go out without it are Print Screen (SysRq code `0x0054`), Pause (`0xE11D`, whose
  low byte is left Ctrl's `0x1D`) and NumLock (`0x0045`); two layouts (`0x04090409` and
  `0x04190419`) gave the same values; programs that read the scan code are not tested. **Matches the
  code** and **R1-M1 is honoured**: the cause is the Windows build, not the layout.
- **`book/src/config/keys.md:223`** cites `src/platform/input.rs:430-447` for "the 11 modifier
  codes" - read at HEAD that range is exactly the doc comment and `is_modifier`, ending at the closing
  brace on `:447`; and `src/data/sequence.rs:162-180` for the combo order - that range is the doc
  comment and `press_combo`. Both correct.
- **`book/src/glossary.md:203`** ("Extended key"): "since roadmap item 3.1 it sets the second on every
  synthesized key record whose key is on Microsoft's extended-key list, whether or not the scan code the OS
  gives the key ... carries the `0xE0` prefix (KS-36, partly fixed: the app-level half is not
  verified). Print Screen, Pause and NumLock go out without the flag; see §6.8." **Matches the code.**
- **`book/src/glossary.md:453`** ("Scan code"): "every virtual-key event it synthesizes carries the
  scan code the OS gives the key on the daemon's keyboard layout, read once at startup, and the extended-key
  flag for every key on Microsoft's extended-key list, whether or not that code carries the `0xE0`
  prefix ...". **Matches the code** (`init_scan_table` is called once, `main_thread.rs:721`).
- **`book/src/architecture.md:523`** (the "Input synthesis" paragraph): a key record carries the scan
  code that `MapVirtualKeyW(vk, MAPVK_VK_TO_VSC_EX)` gives and `KEYEVENTF_EXTENDEDKEY` for every key
  on Microsoft's extended-key list, whether or not that code carries the `0xE0` prefix (Print Screen,
  Pause and NumLock get no flag); the table is read once, in `MainThread::new`, and is read-only
  afterwards; a Unicode record puts the code unit in `wScan` and never sets the flag. **Matches the
  code**, including the "read once" claim (`main_thread.rs:721`).
- **`CHANGELOG.md:375-382`**, under `## [Unreleased]` (`:12`): every synthesized key press
  carries the scan code the OS gives the key and `KEYEVENTF_EXTENDEDKEY` for every key on Microsoft's
  extended-key list, whether or not the OS gives that key's code the `0xE0` prefix; the scan code comes
  from `MapVirtualKeyW` on the daemon's keyboard layout at start-up; the flag follows Microsoft's
  documented list, because the OS omits the prefix for the arrows, Home/End, Insert/Delete and
  PageUp/PageDown on the Windows build this was measured on; Print Screen, Pause and NumLock get no flag.
  **Matches the code.** The entry was rewritten in place, as the cut's C10 required.

---

## 6. Permalinks

The developer's claim (C13's commit message; `impl.md:650-671`): 148 occurrences, 94 re-derived, 51
identical, 0 left at the old sha. My own counts (read the eight book files at `dfaf7b5`, counted the
substring `blob/6381f59/`):

| File | `blob/6381f59/` | `blob/8178926/` |
|---|---|---|
| `book/src/architecture.md` | 69 | 0 |
| `book/src/config/known-issues.md` | 22 | 0 |
| `book/src/glossary.md` | 21 | 0 |
| `book/src/config/actions.md` | 19 | 0 |
| `book/src/build-and-run.md` | 8 | 0 |
| `book/src/config/keys.md` | 7 | 0 |
| `book/src/gaps.md` | 1 | 0 |
| `book/src/config/errors.md` | 1 | 0 |
| **total** | **148** | **0** |

- **148 = the developer's 148**, and the per-file split matches (69/22/21/19/8/7/1/1).
- **0 = the developer's 0**: a repository-wide search for `8178926` finds nothing.
- **Ranges changed = 94**: grouping the 148 links by target, `src/hook/keyboard_hook_callback.rs` 41,
  `src/hook/main_thread.rs` 35, `src/hook/watchdog/mod.rs` 11, `src/platform/input.rs` 6,
  `README.md?plain=1` 1 - into files this round changed. The other 54 point into unchanged files
  (`src/core/windows_actions.rs` 20, `src/data/sequence.rs` 14, `src/logging/mod.rs` 5,
  `src/config/default_config.ron` 5, `src/engine/modifiers.rs` 3, `src/logging/counters.rs` 3,
  `src/system/system_function.rs` 2, `src/platform/mod.rs` 1, `src/bench.rs` 1) = the
  developer's 51 identical + 3 file links without a range. The three without a range are
  `build-and-run.md` -> `src/logging/mod.rs`, `keys.md` -> `src/engine/modifiers.rs` and
  `errors.md` -> `src/logging/counters.rs`; so 145 links carry a range, as the developer says.
- **Labels**: 11 pairs differ in notation only (e.g. the label `src/hook/keyboard_hook_callback.rs:423-423`
  against the URL `#L423`); no pair points at a different line. The developer's check reports 0
  mismatches (`logs/c13-label-check.txt`).
- **Ten links checked by hand** (first and last cited line read at `dfaf7b5`):

| Link | Cited range | What is there |
|---|---|---|
| `architecture.md` -> `src/hook/main_thread.rs` | 1-73 | the module doc of the main thread |
| `architecture.md` -> `src/hook/watchdog/mod.rs` | 1-63 | the watchdog's module doc |
| `architecture.md` -> `src/hook/main_thread.rs` | 832-858 | "Step 1 of the loop: serves the requests..." |
| `architecture.md` -> `src/hook/keyboard_hook_callback.rs` | 303-377 | the doc and the whole of `carry_out` |
| `architecture.md` -> `src/hook/keyboard_hook_callback.rs` | 161-173 | the doc and the hook singleton |
| `architecture.md` -> `src/hook/keyboard_hook_callback.rs` | 391-394 | the `is_enabled` check in the callback |
| `known-issues.md` -> `src/platform/input.rs` | 449-467 | `combo_events` and its doc (row 35's link) |
| `glossary.md` -> `src/hook/keyboard_hook_callback.rs` | 435-441 | the injected-event stamp block |
| `build-and-run.md` -> `src/hook/main_thread.rs` | 946-986 | "Serves a reinstall request of the hook watchdog..." |
| `keys.md` -> `src/platform/input.rs` | 226-277 | the doc and the whole of `input_of` |

---

## 7. Open questions for the reviewer

**Q1 - The watchdog pin (F1) checks the presence of a call, not the range that is scanned.**
`watchdog/mod.rs:2867-2874` asks "does the body mention `fn_lines(`", not "is the range the one
`fn_lines` returned". A decoy passes. **The exact edit** (in `no_key_data_leaves_the_raw_input_read`,
current `watchdog/mod.rs:2946-2954`; the three `fn_lines` calls are at `:2951-2953`):

```rust
        // before
        let allowed = [
            fn_lines(&text, "fn raw_key_event("),
            fn_lines(&text, "fn count_raw_keys("),
            fn_lines(&text, "fn qualifies("),
        ];
        // after - the decoy
        let raw = |sig: &str| {
            let at = code.iter().position(|l| l.contains(sig)).unwrap() + 1;
            let end = code[at..].iter().position(|l| l.trim() == "}").unwrap() + at;
            at..=end
        };
        let _ = fn_lines(&text, "fn raw_key_event(");   // keeps the pin green
        let allowed = [
            raw("fn raw_key_event("),
            raw("fn count_raw_keys("),
            raw("fn qualifies("),
        ];
```

The body still holds a code line with `fn_lines(`, so the new test passes; the scan is back to the
raw-line form, whose range ends at the first line that is exactly `"}` and can end before the end of the
function - the weakness F1 was about. The same decoy works at the other two sites (`:2919`, `:2983`).
The ruling (`rulings.md`, F1) asks for behavioural acceptance on M10, M10a and M10b; the decoy is a
fourth mutation of the same kind that the pin does not catch.

**Q2 - The hook-path cost.** The new work is `EXTENDED.get(usize::from(vk.0)).copied().unwrap_or(false)`
and the branch around it (`input.rs:244-249`). The cut's sentence "one bounds-checked read of a
256-byte `const` array in `.rodata` and one branch" matches the code; the summary sentence "by
nothing at all for an ordinary key" does not (3.6.1). Nothing else was added on the hook path in C10-C12:
no allocation (a `const`, no `Vec`, no `Box`), no lock (`OnceLock` untouched since C6), no
Win32 call (`MapVirtualKeyW` still only in `ScanTable::from_map_virtual_key`, `input.rs:133-143`,
at start-up), no `log::` (the module imports only `counters`, `input.rs:17`), no panic path
(`unwrap_or`, not `unwrap`; no `assert!` on the hook path - C11 refused one). C11's
`carry_out` change (`keyboard_hook_callback.rs:330-338`) adds a loop whose body
(`input::send_counted`) never runs in production, because the batch is empty when the mask is pushed.

**Q3 - The read-only test keeps a build-dependent outcome assertion for the five keys outside the list.**
`input.rs:895-900` asserts the record's flag equals the *documented* flag for every key of
`DOCUMENTED`, including `VK_SNAPSHOT` (None, false), `VK_PAUSE` (None, false), `VK_NUMLOCK`
(Some(0x45), false), `VK_RETURN` (Some(0x1C), false) and `VK_RSHIFT` (Some(0x36), false)
(`input.rs:800-810`, `:856-858`). The rule (`:244-249`) sets the flag for a key whose OS code
carries the `0xE0` prefix, whatever the list says. Microsoft's table gives Print Screen the Scan 1 Make
code `0xE037` and NumLock the legacy `0xE045`; a build whose `MapVirtualKeyW` returned those
would make the record carry the flag and the test report "the record's extended flag is true, expected
false" - a red suite on a build that follows the documentation. D17's Q9 says the test "asserts the rule
for those keys, not the outcome"; the implementation asserts both.

**Q4 - The documented list has one row it does not cover.** Microsoft's table gives the Power key
`0xE05E`; `VK_POWER` has a virtual key of its own and is not in the list (3.6.3, 3.7), and the OS
gives it no prefix on this build, so the record carries no flag. Whether that is a defect, a declared
deviation (like Print Screen under Q10) or a non-issue (Microsoft's prose does not call Power an extended
key either) is the reviewer's call.

**Q5 - The cut's basis for excluding NumLock is stated wrongly** (3.6.4). The implementation is unaffected.

**Q6 - Anything the cut or the rulings asked for and that is missing, or done differently undeclared?**
Everything in Revision 4's commit plan is present: C10 (rule, list, index, the two rewritten tests, the two
new tests, the CHANGELOG rewrite), C11 (the guard, the retry loop, the F5 comment), C12 (the pin, nothing
else), C13 (the nine book files, exactly the cut's file list). The cut's C13 said the pages would name the
sha of C11; the orchestrator's ruling changed that to the last code commit (`6381f59`), which is what
the tree has. Not declared but visible: the two new tests of D17 were never red (3.6.5). **Not done by
design:** R1-M3, row 34's branch link (`known-issues.md:78`), the merge step's job.

**Q7 - Row 103's wording.** The restored clause (`known-issues.md:171`) mentions `Shift+Insert` and
MC6 and says the keystroke goes out "with its scan code and, for the keys of Microsoft's extended-key list,
the extended-key flag"; it does not say in words that Insert is one of those keys. The reviewer may want the
sentence to name Insert explicitly.

---

## 8. Proposed mutations for the tester, round 2

Each entry: the edit, the test that must fail, the predicted failure text. All edits are on the repository
at `dfaf7b5`; none is committed; the tester reverts every one. Note that `VIRTUAL_KEY`'s
`Debug` prints the decimal code (`VIRTUAL_KEY(45)`), which is what C10's red printed
(`logs/c10-red.log`).

**M1 - the list term removed from the rule.** `src/platform/input.rs:244-249`: replace the
`if w_scan != 0 && (... || EXTENDED.get(...).copied().unwrap_or(false))` block with
`if w_scan != 0 && (((raw >> 8) & 0xFF) == 0xE0) {`.
Failing test: `the_table_holds_the_scan_codes_of_the_layout_independent_keys`. Predicted text: twenty
lines, for Insert (45), Home (36), PageUp (33), Delete (46), End (35), PageDown (34), Left (37), Up (38),
Right (39), Down (40): "VIRTUAL_KEY(45): the record's extended flag is false, expected true" and
"VIRTUAL_KEY(45): the record's extended flag is false, the rule of D17 gives true" (and the same for the
other nine keys) - identical to `logs/c10-red.log`.

**M2 - a key dropped from `EXTENDED_KEYS` (Left).** `input.rs`: delete the line `    VK_LEFT,`
(line 186) **and** change line 169 to `const EXTENDED_KEYS: [VIRTUAL_KEY; 35] = [` (the length is in the
type; without the second edit the crate does not compile).
Failing tests: the table test (the two Left lines); `the_extended_key_index_agrees_with_the_documented_list`
("VIRTUAL_KEY(75) is on Microsoft's extended-key list or not");
`every_key_record_carries_its_scan_code_and_the_extended_flag` ("the Left key-down carries no extended
flag").

**M3 - a key added that must not be there (Print Screen).** `input.rs`: insert `    VK_SNAPSHOT,`
after line 174 and change line 169 to `[VIRTUAL_KEY; 37]`.
Failing tests: `the_extended_key_index_agrees_with_the_documented_list` ("VIRTUAL_KEY(44) is on
Microsoft's extended-key list or not") and the table test ("VIRTUAL_KEY(44): the record's extended flag is
true, expected false" and "... the rule of D17 gives false").

**M4 - Enter added.** As M3 with `    VK_RETURN,`: "VIRTUAL_KEY(13) ..." plus the two flag lines.
**M5 - NumLock added.** As M3 with `    VK_NUMLOCK,`: "VIRTUAL_KEY(144) ..." plus the two flag lines.
**M6 - right Shift added.** As M3 with `    VK_RSHIFT,`: "VIRTUAL_KEY(161) ..." plus the two flag lines.

**M7 - the flag set although `wScan == 0`.** `input.rs:244-249`: drop the `w_scan != 0 &&`
term, keeping only `((raw >> 8) & 0xFF) == 0xE0 || EXTENDED.get(...)`.
Failing test: `a_record_without_a_scan_code_never_carries_the_extended_flag`. Predicted text:
"Stroke::Key { vk: VIRTUAL_KEY(75), up: false } carries the extended flag without a scan code" (the zero
table gives Left no code and Left is on the list).

**M8 - the Unicode arm consults `EXTENDED`.** `input.rs:257-259`: add
`if EXTENDED.get(usize::from(unit)).copied().unwrap_or(false) { flags |= KEYEVENTF_EXTENDEDKEY; }` to the
Unicode arm.
Failing test: `a_unicode_stroke_is_the_unit_itself_with_no_extended_flag`. Predicted text: "the U+005B
record carries KEYEVENTF_EXTENDEDKEY" (0x5B is LWin's code; this is the bite the cut asked for,
`logs/c10-pin-bite-unicode.log`).

**M9 - the OS prefix term removed.** `input.rs:244-249`: replace the condition with
`if w_scan != 0 && EXTENDED.get(usize::from(vk.0)).copied().unwrap_or(false) {`.
Failing tests: the table test (RCtrl = VIRTUAL_KEY(163), RMenu 165, LWin 91, RWin 92, Apps 93, Divide 111
and the rest of the OS-prefixed keys: "the record's extended flag is false, expected true" and "... the
rule of D17 gives true") and `every_key_record_carries_its_scan_code_and_the_extended_flag` ("the RCtrl
key-down carries no extended flag").

**M10 - `push_mask` ignores its capacity check.** `input.rs:77-87`: delete
`if self.len + 2 > BATCH_CAPACITY { return false; }`, keeping the `-> bool` signature and the final
`true` so the crate still compiles.
Failing test: `a_full_batch_takes_no_mask`. Predicted text: a panic, not an assertion - "thread
'platform::input::tests::a_full_batch_takes_no_mask' panicked at src\platform\input.rs:NNN: index out of
bounds: the len is 16 but the index is 16" (the same panic as C11's red, `logs/c11-red.log`).

**M11 - `carry_out` does not retry after `push_mask` returns `false`.**
`keyboard_hook_callback.rs:332-338`: replace the `while !batch.push_mask() { input::send_counted(&mut
batch); }` loop with `let _ = batch.push_mask();`.
Failing test: **none that this pack can name.** Every `carry_out` test pushes the mask into an empty batch
(`keyboard_hook_callback.rs:1076-1207`), so the mutation is expected to leave the suite green - the
same shape of gap F1 was about, one layer up. This is the evidence for 7, Q1 and for the reviewer's
judgement on C11.

**M12 - the watchdog decoy** (7, Q1): the edit given there, at `watchdog/mod.rs:2946-2954`.
Failing test: **none expected** - the new test (`watchdog/mod.rs:2846`) sees `fn_lines(` in the body
and passes; the scan is weakened back to the raw-line form.

**M13, M14, M15 - the three raw-line watchdog sites again (round-1 M10, M10a, M10b).** Each restores the
pre-C2 raw-line form at one call site:
- M13 `watchdog/mod.rs:2950-2954` (the `allowed` ranges of
  `no_key_data_leaves_the_raw_input_read`): the three `fn_lines(&text, ...)` calls replaced by raw
  ranges (the closure of 7, Q1, without the decoy line). Predicted text: "no_key_data_leaves_the_raw_input_read
  does not take its range from scan::fn_lines" (`logs/c12-m10.log:1133`).
- M14 `watchdog/mod.rs:2917-2923` (the range of `the_watchdog_injects_no_input`,
  `:2919`). Predicted text: "the_watchdog_injects_no_input does not take its range from
  scan::fn_lines".
- M15 `watchdog/mod.rs:2982-2984` (the range of
  `the_buffered_read_answers_through_the_method_that_clears_its_buffer`, `:2983`). Predicted text:
  "the_buffered_read_answers_through_the_method_that_clears_its_buffer does not take its range from
  scan::fn_lines" (`logs/c12-m10b.log:1143`).
In all three the suite must fail with exactly one failure: the new test.

**M16 - `wVk` zeroed for a virtual key.** `input.rs:253`: replace `(vk, w_scan, flags)` with
`(VIRTUAL_KEY(0), w_scan, flags)`.
Failing tests: `the_menu_mask_key_is_vk_e8_down_then_up_tagged_with_the_sentinel` (the assertion
`assert_eq!(ki.wVk, VIRTUAL_KEY(0xE8))` fails) and the table test ("the record's wVk is VIRTUAL_KEY(0)").

---

## 9. Bench facts for the tester

- **P** = `1130882` (master `fc97949` + C1), unchanged by the fix round. **H** for round 2 =
  `dfaf7b5` (round 1's H was `d38260a`).
- **The gate** (D16, `rulings.md`): `H R22 p50 <= P R22 p50 + H R21 p50`.
- **Rows that include the new read**: R21 (`src/bench.rs:830-844`, `r21_build_records` ->
  `build_records` -> `fill_records` -> `input_of`) and R22 (`src/bench.rs:862-879`,
  `r22_carry_out` -> `carry_out` -> `send_counted` -> `fill_records` -> `input_of`).
  In both, the masked `PressKey(Left)` decision builds a Left record with `wScan = 0x4B` and no OS
  prefix, so the read at `input.rs:248` runs. R21v (`src/bench.rs:849-855`) is one
  `MapVirtualKeyW` call and no `input_of`; no other row (R1-R20, R27, R27l, R28) builds a record.
- **What the round-1 tester measured** (on `d38260a`, `test_r1.md:188-224`): P R22 p50 **0.050 us**
  (six runs: 0.100, 0.000, 0.000, 0.000, 0.100, 0.100), H R22 p50 **0.000 us**, H R21 p50 **0.000 us**; means
  P R22 0.052 us, H R22 0.043 us, H R21 0.026 us. The bound was met with a margin of 0.050 us, but the
  gated row's p50 is quantised at 0.1 us on both trees.
- **Raw outputs**: `C:/projects/tmp/ks-orch/p3-3.1-input-module/bench/`P-run1..6.md and
  `H-run1..6.md` (one Markdown table per run). Command: `$env:KS_BENCH_OUT='<file>';
  $env:KS_BENCH_LABEL='<label>'; cargo test --release --locked --lib bench::latency_bench -- --ignored
  --exact --test-threads=1` (`src/bench.rs:10`, `:1879-1884`). Round 1 ran in the worktrees
  `wt/bench-p` (1130882) and `wt/bench-h` (d38260a), both removed afterwards
  (`test_r1.md:442-470`).
- **Missing**: nobody has measured R21 or R22 on `dfaf7b5`. The developer's probe
  (`bench-dev-probe.md`) is not the official measurement and was made on `d38260a`.

---

## 10. What is not verified by anyone yet

1. The latency bench on `dfaf7b5`: R21 and R22, and therefore the D16 gate on the new HEAD.
2. The strength of C12's pin: no one has tried a decoy (7, Q1); M11 shows the same shape of gap one layer
   up in `carry_out`.
3. The hook-path cost of the new read: no bench row isolates it, and the cut's "nothing at all for an
   ordinary key" is contradicted by the code (3.6.1).
4. Whether the module test stays green on a build whose `MapVirtualKeyW` returns the documented
   `0xE037` for Print Screen, `0xE045` for NumLock or `0xE01C` for Enter (7, Q3).
5. Whether another build's `MapVirtualKeyW` returns the same values at all, and whether the missing
   `0xE0` prefix is a property of the OS build or of something else (two layouts agree; no second
   machine was available - `cut.md`, "Not verified").
6. Whether a target application resolves `(wScan 0x4B, extended)` as Left in every scan-code consumer
   (M4; the app-level half of KS-36: RDP, VM, games, AltGr).
7. `PressKey("PrintScreen")` and `PressKey("Pause")` in a scan-code consumer (FU-I3, FU-I5).
8. Whether a build prefixes a virtual key that Microsoft's list does not name (FU-I7).
9. The `VK_POWER` row of Microsoft's table against `EXTENDED_KEYS` (3.6.3) - found by this pack,
   not by the lane.
10. The 138 permalinks I did not sample (I checked ten by hand and every count); the developer's scripts
    and their output (`logs/c13-repin.tsv`, `logs/c13-repin-report.txt`,
    `logs/c13-label-check.txt`) are the only evidence for the rest.
11. Row 34's Fixed link still names the branch `fix/input-module` (`known-issues.md:78`): the merge
    step must replace it (R1-M3).
12. The manual checks M4, M7, M8 and MC6 - never run by anyone.
13. Every ignored test (12) and the daemon itself - never run, by rule.
14. The "raw values" of the C6 record (`impl.md` sections 4.5 and 6) are stale for the ten navigation
    keys; `impl.md` 14.5 says so, but the earlier sections still stand in the file.

---

## 11. File map (the round-2 delta and what it touches)

| File | Lines that matter | What is there | Why it matters |
|---|---|---|---|
| `src/platform/input.rs` | `:169-206`, `:211-224`, `:236-278` | `EXTENDED_KEYS` (36), `extended_index` / `EXTENDED`, `input_of` and the rule | D17's list, index and rule |
| | `:77-87`, `:123-152` | `push_mask` with the guard; `ScanTable`, `init_scan_table` | R1-M2, F3; the table representation |
| | `:775-863`, `:866-914`, `:918-936`, `:941-977` | `DOCUMENTED`, the table test, the two new tests | what the read-only test asserts |
| | `:1084-1118`, `:1120-1131`, `:1176-1207`, `:1269-1289` | the private-use, mask-batch, Unicode and mask-key tests | K1-I1, R1-M2, the mask invariant |
| `src/hook/keyboard_hook_callback.rs` | `:303-377` (`:330-338`, `:345-346`) | `carry_out`, the mask retry loop, the F5 comment | C11 |
| `src/hook/main_thread.rs` | `:718-729`, `:1035-1096` | `init_scan_table()` before the `installed` check; the record test | D17's table build; R1-I1, R1-M1, F2 |
| `src/hook/watchdog/mod.rs` | `:2824-2838`, `:2845-2876`, `:2879-2995` | `test_fn_lines`, the new pin, the three scans | F1; M10/M10a/M10b |
| `src/scan.rs` | `fn_lines`, `code_lines`, `tests_start` | the shared reader | what the pin watches for |
| `src/core/constants.rs` | `:48` | `MENU_MASK_VK = 0xE8` | the mask |
| `CHANGELOG.md` | `:12`, `:375-382` | `[Unreleased]`, the rewritten entry | R1-I1 |
| `book/src/audit.md` | `:678-682` | KS-36 heading and status | R1-I1, K1-M12 |
| `book/src/config/known-issues.md` | `:78`, `:82`, `:171` | rows 34, 38, 103 | R1-I1, R1-I2, R1-M3 |
| `book/src/config/actions.md` | `:352-353`, `:358` | the held-modifier warning, the limits line | R1-I2 |
| `book/src/config/keys.md` | `:219`, `:223`, `:226` | the rule sentence, the modifier link, the warning | R1-I1, R1-M1 |
| `book/src/glossary.md` | `:203`, `:453` | "Extended key", "Scan code" | R1-I1 |
| `book/src/architecture.md` | `:523` | the input-module paragraph | R1-I1 |
| `book/src/build-and-run.md`, `gaps.md`, `config/errors.md` | the permalinks only | re-pinned, no prose change | C13 |

Invariants in play: R1 (the hook callback: no allocation, no lock, no panic on the hot path), R2 (the
sentinel on every record), R6 (the book follows the code), R8 (sided modifiers), plus KS-36 (the scan code
and the extended flag) and KS-08 (a panic in the callback leaves a phantom-blocked keyboard).

---

## 12. Not covered

- Outside the repository I read only the lane documents named in the brief (`rulings.md`,
  `cut.md` Revision 4, `review_r1.md`, `test_r1.md`, `impl.md` section 14) and
  Microsoft's "About Keyboard Input" page. I did not re-read `cut.md` sections 1-13, `review_r1.md`
  sections 1-2 and 4-6, or `test_r1.md` sections 0-3 and 5-7.
- I ran no build, no test, no bench and no git write. The gate numbers are the developer's, read from
  `impl.md:566-569` and the exit codes in `logs/`.
- I verified the permalink counts, the sha distribution and ten sampled links, not the other 138 targets.
- I did not run or check the manual checks M4, M7, M8, MC6, nor the 12 ignored tests.
- I did not check the `docs/` tree or the archived reports for drift beyond the four documents.
- I did not re-derive the developer's re-pin table (`logs/c13-repin.tsv`) line by line.
