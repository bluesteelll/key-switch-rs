APPROVED -- Critical 0 / Important 0 / Minor 4

# Code review r2: p3-3.1-input-module @ dfaf7b5 (delta C10-C13)

Round 2, delta-scoped as briefed: the four fix-round commits C10 `52ba547`, C11 `3edcd0f`, C12 `6381f59`, C13 `dfaf7b5`,
and the closure of the round-1 findings and rulings. C1-C9 were not re-reviewed except where a fix-round commit touches the same
lines. Read-only: no repository file was written, no build, no test, no bench, no git state change; the daemon, `swch`, no hook
or raw-input registration, no `SendInput`, no registry write. One read-only `MapVirtualKeyW` probe was run in a PowerShell
process outside the repository (an in-memory `Add-Type` P/Invoke, the same shape the architect used in Revision 4); it queries
the calling thread's keyboard layout and writes nothing.

## Gate

**Not verified by me.** The brief forbids builds and tests while the tester works in its own worktrees, so I ran neither
`cargo fmt --check` nor `cargo clippy --all-targets --locked -- -D warnings`. The gate evidence I read is the developer's:
`impl.md:566-569` (per commit) and `impl.md:676-678` (HEAD: fmt 0, check 0, clippy 0, 1101 passed / 0 failed / 12 ignored,
plus 7 ipc), with the exit codes in `logs/c10-*` ... `logs/fix-head-*`. I did not open those logs. Everything I verified
first-hand is cited below and listed in section 7.

## 1. Closure of the round-1 findings and the rulings

| ID | Round-1 severity | Verdict | Decisive location and what I read there |
|---|---|---|---|
| R1-I1 | Important | **Closed** | The rule is `src/platform/input.rs:246-251`, exactly D17's "if and only if": `w_scan != 0 && (((raw >> 8) & 0xFF) == 0xE0 || EXTENDED.get(usize::from(vk.0)).copied().unwrap_or(false))`. `wScan` stays the low byte (`:240`), `wVk` is never zeroed (`:255`), no `KEYEVENTF_SCANCODE` in `input_of`, the sentinel on every record (`:273`). The list is `:169-206` (36 entries; the length is in the type, so a dropped or added entry does not compile without editing it), the index `:211-224`. My probe reproduces the facts the rule rests on: 26 prefixed virtual keys, all 26 of them on the list; 103 untranslated codes, `0xE8` among them; `VK_LEFT` `0x004B` with no prefix. The second half of the ruling is closed too: `book/src/audit.md:680`, `book/src/config/known-issues.md:82` (row 38) and `CHANGELOG.md:375-382` carry the same rule and the same three exclusions, and each matches the code. The roadmap criterion `book/src/roadmap.md:717` ("Left down (extended)") is met. The three residuals the scout found are section 2 and section 3 below; none of them leaves that criterion unmet. |
| R1-I2 | Important | **Closed** | `book/src/config/known-issues.md:171` (row 103) has its first clause back and no longer says "without the extended flag"; the clause matches the code (Insert is on the list, `input.rs:201`). `book/src/config/actions.md:358` now lists "whether `Shift+Insert` pastes in every terminal" where it promised a scan code. |
| R1-M1 | Minor | **Closed in the code and the book; open in letter in `impl.md` (R2-M4)** | The module test comment (`input.rs:857-865`), the main-thread test comment (`main_thread.rs:1035-1041`) and `book/src/config/keys.md:226` name the Windows build 10.0.26300 and the two layouts that agree; no page attributes the missing prefix to the layout any more. `impl.md` section 6 still prints "Flag the lane sends: no" for the ten navigation keys and still says the cause "is a property of the layout or of this OS build is undetermined" (`impl.md:148-160`, `:177`); `impl.md` 14.5 names both as false. |
| R1-M2 / F3 | Minor | **Closed** | `input.rs:77-87`: `if self.len + 2 > BATCH_CAPACITY { return false; }`, the guard `push_press` already had (`:93-95`); the caller loops (`keyboard_hook_callback.rs:334-338`); the test `a_full_batch_takes_no_mask` (`input.rs:1121-1129`). Every other caller pushes into a fresh batch (`src/bench.rs:838`, `input.rs:944,981,1151,1272,1349`, `keyboard_hook_callback.rs:1332,1346,1355`), so no caller can silently lose the mask today. |
| R1-M3 | Minor | **Open by design, not a finding** | `known-issues.md:78` still links `.../commit/fix/input-module`; the ruling keeps it with the merge step. |
| R1-M4 / F4 | Minor | **Closed for the 36 listed keys; open in letter for four keys outside the list (R2-M1)** | The 32-bit raw values left the test; `DOCUMENTED` (`input.rs:772-855`) holds the documented low byte and the documented flag, and the rule line (`:897-903`) is build-independent. The outcome line (`:892-896`) is not, for Print Screen, Pause, NumLock and Enter - see section 2.2. |
| F1 (RED) | Important (test round 1) | **Closed as ruled; the pin is weaker than it could be (R2-M3)** | The pin is `src/hook/watchdog/mod.rs:2845-2876`. C12 is +58 lines in one file with no deletion (`git show --stat 6381f59`), all inside `mod tests` (which opens at `:1241`), so no scan, no production line, no dependency and no hook-path line changed. The three mutations fail by construction: removing a body's only `fn_lines(` call makes `reads_code` false and the assertion prints the site's name (`:2867-2874`). |
| F2 | Minor | **Withdrawn; nothing to close** | `main_thread.rs:1081-1092` is unchanged and is the correct failure text of an assertion that checks the flag is set. |
| F5 | Observation | **Closed** | `keyboard_hook_callback.rs:345-346`: "The loop ends only because `send_counted` empties the batch; a sender that left strokes in it would spin." Comment only, no behaviour change. |

## 2. The three questions the scout raised, read against the code

### 2.1 C12's pin checks a token, not a use (pack Q1)

`watchdog/mod.rs:2867-2874` asserts `body.iter().any(|line| line.contains(concat!("fn_", "lines(")))`. The pin therefore
verifies "the body mentions a call", not "every range the scan uses comes from the reader". Three consequences, each read off
the code:

1. `no_key_data_leaves_the_raw_input_read` takes **three** ranges (`:2951-2953`). Any one surviving call keeps the pin green,
   so reverting a single range inside that scan to raw lines passes. The F1 weakness is per range - a raw-line range ends at the
   first line that is exactly `"}"`, which can be before the end of the function - so this is the same defect class, narrower.
2. A decoy passes (the pack's M12): a dead `let _ = fn_lines(&text, ...)` next to raw ranges leaves the pin green and the scan
   back in its pre-C2 form.
3. The substring `fn_lines(` also occurs in `test_fn_lines(` (`:2824`), so a scan that switched to the local helper would
   satisfy the pin. That helper balances braces over `code_lines`, so it is not weaker; the imprecision is in the check.

The pin's doc comment claims only "reverting one of them to raw lines fails here and names it" (`:2844`), which is true
for the three sites, and the ruling's behavioural acceptance - M10, M10a, M10b each red with the site named - is met.

**Is it acceptable as the closure of F1?** Yes as the ruling wrote it; no if the orchestrator wants the guard to hold per range.
The stronger assertion, which needs no change to the three scans, is to count the calls and to forbid the raw-line idiom in the
same body:

```rust
let calls = body
    .iter()
    .filter(|line| line.contains(concat!("fn_", "lines(&text,")))
    .count();
assert_eq!(calls, expected, "{name} takes every range from scan::fn_lines"); // 3, 1, 1
let raw = body
    .iter()
    .any(|line| line.contains("position(") && line.contains("trim()"));
assert!(!raw, "{name} computes a range on raw lines");
```

The decoy then fails twice (four calls, and the idiom), a per-range revert fails (two calls), and matching `fn_lines(&text,`
also excludes `test_fn_lines(`. It adds no production line, no dependency and no hook-path line. What it still cannot stop is
a range computed in a helper outside the body; that limit belongs in the comment, not in the assertion. Severity: Minor (R2-M3),
because the ruling's acceptance is met and the residual needs a deliberate edit; the tester's M12 will show whether the
orchestrator wants it closed in this lane.

### 2.2 The read-only test asserts the outcome for the keys outside the list (pack Q3)

`input.rs:891-903` asserts both the outcome (`extended != expected_extended`, `:892-896`) and the rule
(`let rule = ki.wScan != 0 && (os_prefix || expected_extended)`, `:897-903`). D17 prescribes both (cut.md:1094-1098,
assertions 3 and 4), so the test is what the cut asked for - but assertion 3 and the rule disagree for a key whose documented
flag is `false` and whose code the build prefixes: the rule sets the flag through its OS-prefix term, the outcome line expects
none.

Microsoft's table gives four keys of `DOCUMENTED` such an alternative: Print Screen `0xE037`, Pause `0xE046`, NumLock
`0xE045` ("as seen in legacy keyboard messages") and the keypad Enter `0xE01C` (`VK_RETURN` covers both Enters). Right
Shift has no prefixed code, so its outcome line is safe; so are the function keys, the numpad digits, Escape, Tab and the left
modifiers.

**Is it a defect? Yes, Minor (R2-M1).** On a build whose `MapVirtualKeyW` follows the table for one of those four keys,
`cargo test` reports "the record's extended flag is true, expected false" while the record is exactly what Q9 ruled (the OS's
prefix is kept, so no key loses a flag the OS gives). It also makes R1-M4's closure claim - "the flag assertion no longer
depends on the OS build" - untrue for those four keys. On this build all four are unprefixed (my probe: `0x0054`,
`0x0000E11D`, `0x0045`, `0x001C`), so nothing is red today and no record changes.

**What changes, and does it weaken the test?** For a key whose documented flag is `false`, assert the rule line only (or give
the third column of `DOCUMENTED` an `Option<bool>` and skip the outcome line when it is `None`). It does not weaken the
test: the rule line still asserts `flag == (os_prefix || false)`, which on this build is `false`, so "no flag for Enter,
NumLock, Print Screen and Pause" stays pinned here; the 36 list keys are unaffected, and for them the outcome line is implied by
the rule line anyway (`expected_extended == true` makes the rule line assert `true`); `wVk`, the low byte, `time` and
the sentinel assertions stay. What it gives up is the assertion that a key the list does not name never carries the flag even
when the OS prefixes it - which is precisely the assertion that is wrong.

The same shape sits at `input.rs:961`, where the mask's `wScan == 0` is read from the process table; `0xE8` is not a
documented virtual key and both mapping modes return 0, so I do not raise it.

### 2.3 `VK_POWER` (pack Q4)

Facts, each established here:

- Microsoft's table (fetched 2026-12-06) gives `0xE05E` twice: "Generic Desktop / System Power Down" and "Keyboard/Keypad /
  Keyboard Power". `VK_POWER` is `0x5E` and has a virtual key of its own. The definition in `input.rs:163-165` and in D17
  - "the virtual keys whose documented Scan 1 Make code carries the `0xE0` prefix and which have a virtual key of their own" -
  therefore yields 37 keys, and the list holds 36. "System Wake Up" `0xE063` is a third prefixed row, but it has no Win32
  virtual key of its own, so it is correctly out.
- `VK_POWER` **does not exist in `windows` 0.62.2**: a recursive search of the crate source
  (`~/.cargo/registry/src/index.crates.io-*/windows-0.62.2/src`) finds no `VK_POWER`. D17's claim that every constant of the
  list exists in the enabled feature holds for the 36; adding Power would need the raw literal `VIRTUAL_KEY(0x5E)`, which the
  cut's own rule excludes.
- The config **cannot name it**: `parse_vk` (`src/data/vk_name.rs:96-176`) has no Power arm, and `KeySpec::parse` has no
  numeric form (`src/data/key_spec.rs:168` falls through to `parse_vk`). Every `Stroke::Key` in the crate comes from a
  parsed name or from the mask constant, so no record can carry `VK_POWER` today.
- On this build `MapVirtualKeyW(0x5E, 4) == 0` and mode 0 `== 0` (my probe), so even a hypothetical record would stop at
  `w_scan != 0` and get no flag either way.

**Is the omission a defect, a no-op or a declared deviation?** A **harmless no-op in behaviour**, because the key is
unreachable three times over: no constant, no name, no translation. What is wrong is that it is **not written down**:
`input.rs:163-168` states the definition and enumerates the exclusions - Print Screen, Pause, NumLock, Enter and right Shift -
without naming Power, so a reader who checks the list against the definition finds an unexplained gap. R2-M2 (Minor): one clause
in that comment plus a declared deviation in `impl.md`, no code change. The clause can say that Microsoft's own "Extended-Key
Flag" prose does not name Power either, since D17 took membership from the table rather than the prose - the same reason Print
Screen is out (Q10) while the prose names it.

## 3. Statements of the cut, the record and the book that the code contradicts

| # | Statement | Where it sits | True? | Does it mislead about the hook path? |
|---|---|---|---|---|
| 1 | "Relative to `d38260a` the key-to-action path changes by at most one load and one branch per key record, and by nothing at all for an ordinary key." | `cut.md:1123-1124` (D17, "Cost on the hook path") | **False.** `input.rs:246-251` short-circuits only on `w_scan != 0`; an ordinary letter is translated and unprefixed (`0x001E` for A), so it pays the bounds-checked read and the branch like every other record. "Nothing at all" holds only for the 103 untranslated codes. | It understates a per-record cost of the order of a nanosecond, on every key record. The narrower sentence of the same section ("one bounds-checked read of a 256-byte `const` array in `.rodata` and one branch") and C10's commit message are true, and the code comment at `input.rs:242-245` is true. The bench rows R21 and R22 are the measurement. |
| 2 | "The sentence D7 quoted ('is not considered an extended key despite appearing in the extended key name table') is not on the page as read; whether an earlier revision carried it was not checked (unverified)." | `cut.md:1002-1004` (D17, "The list and its source") | **False as of today.** The page fetched on 2026-12-06 carries it verbatim, followed by the right-Shift sentence ("The right-hand *Shift* key is not considered an extended key either; it has a separate scan code (`0x36`) instead"). | No. The implementation is unaffected: NumLock and right Shift are out of the list, which is what the prose says. The cut's stated basis for the exclusion is stale. |
| 3 | "the flag assertion no longer depends on the OS build" | `cut.md:1113-1117` (D17, "R1-M4's CI scenario disappears") | **False for four keys** - Print Screen, Pause, NumLock, Enter - because of the outcome line at `input.rs:892-896` (section 2.2). | No; it is a test-truth claim, and it is the claim R1-M4 was closed on. |
| 4 | "Both arrive green, because they name symbols that do not exist before the commit" | `cut.md:1110-1111` | True as written. The two new tests were never red; C10's demonstrated red is the two rewritten tests. | No. The pin value of the two new tests rests on the tester's round-2 mutations. |
| 5 | "The extended-key flag follows Microsoft's documented list, not the OS's prefix" | `keys.md:226`, `audit.md:680`, `known-issues.md:82`, `glossary.md:203` and `:453`, `architecture.md:523`, `CHANGELOG.md:375-382` | True, with the rule's OS-prefix term kept as Q9 ruled. Every page I read at HEAD says what the code does. | No. |
| 6 | The list's own definition | `input.rs:163-168` | Incomplete for the Power row (section 2.3). | No. |

`impl.md` 14.5 already lists what D17 makes false in the developer's record (sections 4.5, 6, deviations 4 and 5, section 10's M4,
section 11's FU-I5/FU-I2/FU-I7), so the record is not silently stale; item 4 above is the one that is not declared there.

## 4. The hook path

**What C10-C12 add per event: one bounds-checked read of a `const` array and the branches around it. Nothing else.**

- C10's only production hunk in `src/platform/input.rs` is `@@ -155,25 +155,99 @@ pub(crate) fn table()`: the list, the `const fn`, `EXTENDED` and the
  rule. The other three hunks are inside `mod tests`, and C10's `main_thread.rs` diff touches only the test at `:1032-1082`.
- Per key record: `EXTENDED.get(usize::from(vk.0)).copied().unwrap_or(false)` (`input.rs:248`). No allocation (no `Vec`,
  `Box` or `String` added), no lock (no `Mutex`, `RwLock` or `RefCell`; the `OnceLock` is untouched since C6), no Win32 call
  (`MapVirtualKeyW` is still only in `ScanTable::from_map_virtual_key`, `input.rs:133-143`, at start-up), no `log::` (the
  module imports only `counters`), no panic path (`unwrap_or`, and no `assert!` at run time - the `assert!` in
  `extended_index` is inside a `const fn` and is evaluated at compile time).
- C11 adds one comparison per decision (`input.rs:78`) and a `while` loop (`keyboard_hook_callback.rs:334-338`) whose body
  never runs in production, because `carry_out` creates the batch (`:330`) and pushes the mask first (`:334`). If it ever ran it
  would terminate: `push_mask` returns `false` only when `len + 2 > 16`, so the batch is not empty, `send_counted` clears it
  unconditionally (`input.rs:353`, also under `cfg(test)`), and the next call succeeds. No `assert!` was added to the hook
  path, as C11's message says.
- C12 changes no production line: `mod tests` opens at `watchdog/mod.rs:1241`, the pin is at `:2846`, and the commit is 58
  insertions with no deletion.
- **The `const fn` index is sound.** `extended_index` (`input.rs:211-222`) asserts `code < 256` inside a `const fn`, so a
  list entry above `0xFF` does not compile; a key above `0xFF` reads `None` through `get` and yields `false`, pinned with
  `VIRTUAL_KEY(0xFFFF)` at `input.rs:967-973`. `the_extended_key_index_agrees_with_the_documented_list` (`:919`) pins
  index against list for all 256 codes, and the second loop pins the list against `DOCUMENTED`.
- One open point on the cost, not a finding: `EXTENDED` is a `const`, and `EXTENDED.get(..)` takes a reference to it. Constant
  promotion should put that array in `.rodata`, but I did not inspect the assembly (no build). If it were not promoted, each
  record would copy 256 bytes; the bench rows R21 and R22 of test round 2 would show it, and a `static` would remove the doubt.

## 5. Commit hygiene

| Check | Result |
|---|---|
| One coherent item per commit | C10 the rule, list, index, tests and the CHANGELOG entry (3 files, +292/-134); C11 the capacity guard, the caller's loop and the F5 comment (2 files, +29/-4); C12 the pin (1 file, +58); C13 the book pages and the permalinks (9 book files, +141/-141). |
| Subject `<Area>: <what>` | "Input:", "Input:", "Scan:", "Docs:" - all four. |
| Co-author trailer | All four end with a blank line and `Co-Authored-By: Claude MiniMax-M4 5.5 <noreply@anthropic.com>`, which names the model that wrote them. CLAUDE.md's git-flow rule names `Opus` for every role but the tester; on this machine the developer runs on MiniMax-M4 and Revision 4 asks for the model that writes the commit. Substance met; the literal in CLAUDE.md is stale for this machine - an observation for the orchestrator, not a finding. |
| No amend | Author date equals committer date on all four (17:49:32, 17:50:40, 17:53:31, 17:59:59 on 2026-12-06). |
| No force, reset or stray file | 13 commits over `master`, no merge commit (`git log --merges master..HEAD` is empty), `git status --short` empty. |
| CRLF preserved | 0 bare LF in the nine files I checked: `input.rs`, `main_thread.rs`, `keyboard_hook_callback.rs`, `watchdog/mod.rs`, `CHANGELOG.md`, `architecture.md`, `keys.md`, `known-issues.md`, `glossary.md`. |
| CHANGELOG | C10 rewrote the unreleased entry in place; C11 added none and says why (the guard is unreachable today and changes no record, counter or log line). Acceptable. |

## 6. Doc truth and permalinks

- **Counts confirmed first-hand.** `blob/6381f59/` occurs 148 times in eight files, split 69 architecture.md, 22
  known-issues.md, 21 glossary.md, 19 actions.md, 8 build-and-run.md, 7 keys.md, 1 gaps.md, 1 errors.md - the developer's 148 and
  the scout's per-file split. `blob/8178926/` occurs 0 times in `book/src`, and `git grep -F 8178926` over the repository
  finds nothing.
- **The links into `src/platform/input.rs` are exact at HEAD.** `keys.md:219` cites `input.rs:226-277`: the doc comment opens
  at 226, `input_of` at 236, its closing brace at 277. `keys.md:223` cites `input.rs:430-447`: the doc comment at 430,
  `is_modifier` at 432, the closing brace at 447. Known-issue row 35 cites `input.rs:449-467`: the doc comment at 449,
  `combo_events` at 453, the closing brace at 467. The other 138 permalink targets I did not sample.
- **Every page I read says what the code does**: `audit.md:680`, `known-issues.md:82` and `:171`, `actions.md:358`,
  `keys.md:219` and `:226`, `architecture.md:523`. In `architecture.md:523` "the table is read once, in `MainThread::new`,
  and is read-only afterwards" means the table is read from the OS once (`init_scan_table`, `main_thread.rs:721`) and is
  read-only afterwards; the per-record read of the 256-entry array is a memory read, not a Win32 call. Precise enough; noted.
- **No stale claim is left in `book/src`**: a search for the old wordings ("without the extended flag", "scan code 0 and no",
  "follows the scan code") finds only the new warning at `keys.md:226` and the still-true mask row `roadmap.md:1003`.
  `README.md:92`, `:380` and `:981` say "with its scan code" and "with the key's scan code and extended-key flag", which is
  true and not build-specific.
- Row 34's Fixed link still names the branch (`known-issues.md:78`): R1-M3, the merge step.

## 7. What I verified first-hand

1. The rule, the list, the index, the `const fn`, `input_of`, `push_mask`, `push_press`, `send_counted`, `ScanTable`,
   `init_scan_table` and the six module tests named above, read at `dfaf7b5`.
2. The pin, `test_fn_lines` and the three scans in `src/hook/watchdog/mod.rs`, and that C12 is +58/-0 inside `mod tests`.
3. `carry_out`'s mask loop and the F5 comment in `src/hook/keyboard_hook_callback.rs`; that `send_counted` clears the batch
   on every path.
4. `vk_name.rs` (`parse_vk` has no Power arm) and `key_spec.rs:168` (no numeric form).
5. A read-only `MapVirtualKeyW` probe on this build, layout `0x04090409`: 26 prefixed virtual keys (`03 5B 5C 5D 5F 6F A3 A5
   A6 A7 A8 A9 AA AB AC AD AE AF B0 B1 B2 B3 B4 B5 B6 B7`), all 26 on the list; 103 untranslated codes; `VK_POWER` `0x5E` 0 in
   modes 4 and 0; `VK_SNAPSHOT` `0x0054`; `VK_PAUSE` `0x0000E11D`; `VK_NUMLOCK` `0x0045`; `VK_RETURN` `0x001C`;
   `VK_RSHIFT` `0x0036`; `VK_LEFT` `0x004B`; `0xE8` 0.
6. A recursive search of `windows` 0.62.2 in the local registry: no `VK_POWER`.
7. Microsoft's "About Keyboard Input" page, fetched 2026-12-06: the `0xE05E` rows, the NumLock and right-Shift sentences, and
   the "Extended-Key Flag" prose list (which names Print Screen and the keypad Enter, and does not name Power or the media keys).
8. The cited line ranges, the permalink counts, the absence of `8178926`, the commit dates and stats, the empty
   `git status`, and the line endings of nine touched files.

## 8. Findings

| ID | Severity | Commit | What | Evidence | What would close it |
|---|---|---|---|---|---|
| R2-M1 | Minor | C10 | The read-only table test asserts the documented outcome for the four keys outside the list whose documented code has an `0xE0` form (Print Screen `0xE037`, Pause `0xE046`, NumLock `0xE045`, keypad Enter `0xE01C`), so the test contradicts the rule's OS-prefix term and keeps an OS-build dependency where R1-M4's closure claims there is none. | `input.rs:892-896` (outcome) against `:897-903` (rule); `DOCUMENTED` `:772-855`; `cut.md:1113-1117` | For a key whose documented flag is `false`, assert the rule line only, or give `DOCUMENTED` an `Option<bool>` third column. The rule line still pins "no flag" for those keys on this build, so nothing is weakened. |
| R2-M2 | Minor | C10 | `EXTENDED_KEYS`'s doc comment states a definition the list does not satisfy for the Power row and enumerates the exclusions without naming Power, so the gap is unexplained. Behaviourally a no-op: no `VK_POWER` in `windows` 0.62.2, no config name, no translation on this build. | `input.rs:163-168`; Microsoft's table `0xE05E` ("System Power Down", "Keyboard Power"); `vk_name.rs:96-176`; my probe `MapVirtualKeyW(0x5E, 4) == 0` | One clause in the comment (Power is on the table, not in the prose list, and is unreachable today) plus a declared deviation or follow-up in `impl.md`. No code change; none is possible without the raw literal `VIRTUAL_KEY(0x5E)`. |
| R2-M3 | Minor | C12 | The pin verifies that a scan body mentions `fn_lines(`, not that every range the scan uses comes from it: the three ranges of one scan pass on any one surviving call, a decoy passes, and `test_fn_lines(` contains the same substring. | `watchdog/mod.rs:2867-2874`, `:2951-2953`, `:2824` | Count the calls per body (3, 1, 1, matching `fn_lines(&text,`) and assert that no line of the body pairs `position(` with `trim()`. No change to the three scans, no production line, no dependency. |
| R2-M4 | Minor | C10 / the record | R1-M1's letter is not met in `impl.md`: section 6 still prints "Flag the lane sends: no" for the ten navigation keys and still says the cause "is a property of the layout or of this OS build is undetermined"; 14.5 names both as false but the lines stand. | `impl.md:148-160`, `:177` against `impl.md` 14.5; the ruling's "Correct ... `impl.md:144`/`:177`" | Correct the two lines, or state in 14.5 that section 6 is superseded by D17 (partly done). The orchestrator may rule this closed in substance: 14.5 makes the record non-misleading. |

**R2-M1, Failure.** A Windows build whose `MapVirtualKeyW(VK_SNAPSHOT, MAPVK_VK_TO_VSC_EX)` returns `0xE037` (Microsoft's
documented code), or `0xE045` for `VK_NUMLOCK`, or `0xE01C` for `VK_RETURN`, or `0xE046` for `VK_PAUSE`: the record
carries `KEYEVENTF_EXTENDEDKEY` (correct under Q9), and `cargo test` fails with "VIRTUAL_KEY(44): the record's extended flag
is true, expected false". Confidence: CONFIRMED for the code shape (read at `:891-902`); PLAUSIBLE for the failure, because no
second build was available. The fact that would settle it is `MapVirtualKeyW` for those four keys on a second Windows build or
on the CI runner.

**R2-M2, Failure.** A reader who checks `EXTENDED_KEYS` against the definition in its own comment finds 37 keys where the
list has 36, with no stated reason; if the config ever gains a "Power" name and a build translates `0x5E`, the record would go
out without the flag. Confidence: CONFIRMED for the gap and for its present unreachability (crate search, `parse_vk`, probe).

**R2-M3, Failure.** The tester's M12 (a dead `fn_lines` call plus raw ranges), or a revert of one of the three ranges of
`no_key_data_leaves_the_raw_input_read` to the pre-C2 raw-line form: the new test passes, and the scan is back in the form
whose range can end before the end of the function, so a key-data line inside `qualifies` or `raw_key_event` could slip past
it. Confidence: CONFIRMED for the pin's shape (read at `:2867-2874`); the decoy was not run.

**R2-M4, Failure.** A reader of `impl.md` section 6 alone concludes that `PressKey("Left")` goes out without the extended
flag and that the cause may be the keyboard layout. Confidence: CONFIRMED (read).

## 9. What I could not verify

1. **The gate.** No `cargo fmt --check`, no `cargo clippy --all-targets --locked -- -D warnings`, no `cargo test` - the
   brief forbids builds while the tester works. The numbers in section "Gate" are the developer's, and I did not open `logs/`.
2. **The latency bench on `dfaf7b5`** - R21, R22 and the D16 gate `H R22 p50 <= P R22 p50 + H R21 p50` are the tester's round 2.
3. **The behaviour of `MapVirtualKeyW` on any build but 10.0.26300**, which is what R2-M1's failure and the residual of R1-M4
   depend on.
4. **Whether `&EXTENDED` is promoted to `.rodata`** - no assembly was inspected.
5. **The strength of C12's pin against a decoy or a per-range revert** - read, not run.
6. **138 of the 148 permalinks** - I checked the counts, the absence of the old sha, and the three links into
   `src/platform/input.rs`; the developer's `logs/c13-repin.tsv`, `logs/c13-repin-report.txt` and
   `logs/c13-label-check.txt` are the only evidence for the rest.
7. **The app-level half of KS-36** (RDP, VM, games, AltGr) and the manual checks M4, M7, M8 and MC6 - never run by anyone.
8. **The 12 ignored tests and the daemon itself** - by rule.
