CHANGES REQUESTED -- Critical 0 / Important 2 / Minor 4

# Code review r1: p3-3.1-input-module @ d38260a

| Item | Value |
|---|---|
| Repository | `C:/projects/switch-rs` |
| Branch | `fix/input-module` |
| HEAD examined | `d38260a2a49b72fcf27d3eb6ce86c296742761ea` (C9) |
| Base | `master` = `origin/master` = `fc97949ba1037edf55eb24a41129fa2d460c8156` |
| Working tree at HEAD | clean |
| Lane diff | 28 files, +2300/-805 |
| Reviewer | ks-code-reviewer, round 1 |
| Commands run | `cargo fmt --check` (exit 0), `cargo clippy --all-targets --locked -- -D warnings` (exit 0), read-only git, read-only `MapVirtualKeyW` / `MapVirtualKeyExW` / `GetKeyboardLayoutList` probe |
| Commands not run | `cargo test`, the bench, the daemon, `swch`, any hook installer, `SendInput`, any registry write, any ignored test |

## Gate

```
cargo fmt --check                                          -> exit 0
cargo clippy --all-targets --locked -- -D warnings         -> exit 0
```

Both static gates are green at HEAD. The third gate (`cargo test --locked`) is
the tester's; I did not run it and I do not report it.

## 1. The first question: are the records inert, do they work, or can the claim
##    not be settled without injection?

**Answer: (2) with a correction. The records are not inert -- the `wScan` field
is delivered to the target application even without `KEYEVENTF_SCANCODE`, so
the lane's record shape is a sound and widely used one, and switching to
`KEYEVENTF_SCANCODE` with `wVk = 0` is not required. But the second half of the
lane's claim is false on this machine: the ten navigation keys the roadmap
names get no `KEYEVENTF_EXTENDEDKEY`, which is exactly the defect KS-36
describes. The lane fixes the builder half of KS-36 for RCtrl, RAlt, Win, Apps,
the numpad Divide and the media keys, and does not fix it for the arrows and
the editing cluster.**

### 1.1 Why the records are not inert (no injection needed to settle this)

1. **Microsoft, `KEYBDINPUT`.** `KEYEVENTF_SCANCODE` (0x0008): "If specified,
   `wScan` identifies the key and `wVk` is ignored." The flag makes `wScan`
   authoritative; without it `wVk` identifies the key. The page never says the
   `wScan` field is discarded when the flag is absent, and its Remarks say the
   opposite of "ignored": "The virtual key value of a key can change depending
   on the current keyboard layout or what other keys were pressed, but the scan
   code will always be the same."
2. **Microsoft's own PowerToys Keyboard Manager dev docs**, section "SendInput
   Special Scenarios / Scan code": "Certain applications (such as Windows
   Terminal) may filter out key events which are set to scan code 0. **Even
   though the `KEYEVENTF_SCANCODE` flag is not set, the `wScan` field is still
   sent**, which defaults to 0. To avoid this issue we use the `MapVirtualKey`
   API to find the scan code from the virtual key code." That is this lane's
   design, written by the team that ships the Windows keyboard remapper.
3. **An A/B trace of the exact combination, from a shipped remapper** (OpenLogi
   PR #1958, AprilNEA/OpenLogi), reporting the `WM_KEYDOWN` the window
   receives: `wVk=VK_RIGHT, wScan=0, flags=0` with Shift held arrives as a bare
   Right; `wVk=VK_RIGHT, wScan=0x4D, KEYEVENTF_EXTENDEDKEY` arrives as
   `KEYDOWN VK_RIGHT scan=0x4d ext=1 shift=1`; and `wVk=0, wScan=0x4d,
   KEYEVENTF_SCANCODE` alone arrives as `KEYDOWN wParam=0x66 (VK_NUMPAD6)`. The
   same PR states: "`wVk` + `wScan` + `KEYEVENTF_EXTENDEDKEY` is equivalent to
   the canonical form ... so there is no need to switch to
   `KEYEVENTF_SCANCODE`".
4. **Chromium's `ui_controls_internal_win.cc`** says the complementary thing:
   "When sending keyboard events by SendInput() function, Windows does not
   'smartly' add scan code if virtual key-code is used. So these key events
   won't have scan code." That is consistent with (2): with `wScan = 0` the
   application sees no scan code, because the OS does not synthesise one -- the
   field is passed through.

So the record the lane builds (`wVk` set, `wScan` set, no
`KEYEVENTF_SCANCODE`) is delivered as built. The claim "the records are inert
as far as the scan code goes" is refuted.

### 1.2 What the lane sends, and what is wrong with it

`src/platform/input.rs:165-198`, the only record writer:

```
Stroke::Key { vk, up } => wVk = vk
                         wScan = (raw & 0xFF) as u16,  raw = table.lookup(vk)
                         dwFlags = KEYEVENTF_EXTENDEDKEY when ((raw >> 8) & 0xFF) == 0xE0
                                   | KEYEVENTF_KEYUP when up
                         time = 0, dwExtraInfo = injected_sentinel()
```

`raw` is `MapVirtualKeyW(vk, MAPVK_VK_TO_VSC_EX)`, read once at start-up into
a 256-entry table (`src/platform/input.rs:111-156`, built from
`MainThread::new` at `src/hook/main_thread.rs:721`).

I ran a read-only probe on this machine (no injection, no hook, no registry
write): `GetKeyboardLayout(0)` is `0x4090409` (en-US), and

| Key | Microsoft's documented code | `MapVirtualKeyW`, mode 4, this thread (en-US) | `MapVirtualKeyExW`, mode 4, hkl `0x4190419` | Flag the lane sends |
|---|---|---|---|---|
| VK_LEFT / RIGHT / UP / DOWN | `0xE04B` `0xE04D` `0xE048` `0xE050` | `0x004B` `0x004D` `0x0048` `0x0050` | same | none |
| VK_INSERT / HOME / PRIOR / DELETE / END / NEXT | `0xE052` `0xE047` `0xE049` `0xE053` `0xE04F` `0xE051` | `0x0052` `0x0047` `0x0049` `0x0053` `0x004F` `0x0051` | same | none |
| VK_SNAPSHOT | `0xE037 0x0054` | `0x0054` | same | none |
| VK_PAUSE | `0xE11D45 0xE046 0x0045` | `0xE11D` | same | none |
| VK_RCONTROL / RMENU / LWIN / RWIN / APPS / DIVIDE | `0xE01D` `0xE038` `0xE05B` `0xE05C` `0xE05D` `0xE035` | same | same | **yes** |
| VK_NUMPAD4 | `0x004B` | `0x004B` | same | none |

Two facts follow, and both matter.

- **The missing `0xE0` prefix is not a property of the keyboard layout.** The
  thread's layout is en-US and returns the same prefix-less values as the
  Russian layout installed beside it. The lane's record (`impl.md:144`,
  `:177`; `src/platform/input.rs:708-714`; `book/src/config/keys.md:226`)
  attributes it to "the layout this lane ran on (`00000419`)". That is wrong,
  and it is the reason `impl.md:177` leaves the cause "undetermined".
- **The extended bit is what separates the arrow from the numpad digit** for a
  program that keys on the scan code. `PressKey("Up")` therefore still goes out
  as `wVk = VK_UP, wScan = 0x48, dwFlags = 0`, and `0x48` without `E0` is
  numpad 8. That is KS-36's own example, unchanged by this lane.

### 1.3 What that means for the lane

- The roadmap's **What** for item 3.1 (`book/src/roadmap.md:711`) requires
  "`KEYEVENTF_EXTENDEDKEY` is set for the arrows, Ins, Del, Home, End, PgUp,
  PgDn, RCtrl, RAlt, Win and Apps", and its **Acceptance**
  (`book/src/roadmap.md:717`) requires "`(Left, [LAlt])` builds LAlt up, **Left
  down (extended)**, Left up (extended), ...". The lane delivers the flag for
  four of those eleven names and not for the other seven (the four arrows plus
  Ins/Del/Home/End/PgUp/PgDn). The builder half of the criterion is therefore
  **not met**, and the status lines the lane wrote say it is (see R1-I1).
- **What M4 settles, and what it cannot.** M4
  (`PressKey("Up")` in an RDP or Hyper-V window with NumLock on must move the
  cursor up; `PressKey("RAlt")` must act as AltGr on a `KLLF_ALTGR` layout)
  settles the application-level half that no unit test can reach: whether a
  given client honours `wVk`, whether it honours `wScan`, and what it makes of
  a scan code with no prefix. It cannot make the missing flag appear, so on this
  machine M4 is expected to fail its first half; `PressKey("RAlt")` is the half
  that should pass, because `VK_RMENU` keeps `0xE038` and the flag.
- **What the lane must state in the meantime.** That the builder half is fixed
  only for the keys whose table entry carries the `0xE0` prefix; that the ten
  navigation keys are not fixed on this Windows build; and that the cause is the
  OS build, not the layout. Until then the wording in `audit.md:680` and
  known-issue row 38 overstates what the code does.

### 1.4 If the design had needed `KEYEVENTF_SCANCODE` with `wVk` zero

It does not (section 1.1), and the choice the lane made is the better one. Had
it been required, the consequences would have been:

- **The measured prefix-less values would have become authoritative and
  strictly worse.** The OpenLogi trace shows `wVk=0, wScan=0x4d,
  KEYEVENTF_SCANCODE` arriving as `VK_NUMPAD6`: the record would name the key
  by a scan code that on this build is the numpad's.
- **The mask key could not be sent at all in that form.** `MENU_MASK_VK` (0xE8)
  has no translation, `MapVirtualKeyW` returns 0, and `wScan = 0` with
  `KEYEVENTF_SCANCODE` is not a key. The menu mask would have had to keep the
  virtual-key form, so "one record shape" would have been lost.
- **The Unicode records are unaffected.** They already carry `wVk = 0` and the
  UTF-16 unit in `wScan` with `KEYEVENTF_UNICODE`
  (`src/platform/input.rs:178-184`), which Microsoft's page requires.
- **Every record test in the lane would have had to be rewritten**: the eight
  `ki.wVk == vk` assertions in
  `the_table_holds_the_scan_codes_of_the_layout_independent_keys`
  (`src/platform/input.rs:795-798`), `every_key_record_carries_its_scan_code_and_the_extended_flag`
  (`src/hook/main_thread.rs:1042-1108`), the mask record test
  (`src/platform/input.rs:1093-1112`) and the Unicode record test
  (`src/platform/input.rs:1006-1027`).

## 2. Per-commit verdicts

| # | sha | Subject | Verdict | Reason |
|---|---|---|---|---|
| C1 | `1130882` | Bench: rows R21v and R22, the probe and the carry-out row | accept | `git show 1130882 -- src/hook/keyboard_hook_callback.rs` is one word on one line (`pub(super)` -> `pub(crate)` on `carry_out`); the rest is `src/bench.rs` and a CHANGELOG line. No behaviour, no call site. |
| C2 | `eae9dff` | Scan: the three line-based scans read code, not lines (FU-S1) | accept | `tests_start` and `fn_lines` move into `src/scan.rs` (`:259-291`) and read `code_lines`; the three migrated scans and the watchdog's three tests call them (`src/logging/mod.rs:375-402`, `src/hook/keyboard_hook_callback.rs:1896-1939`, `src/hook/watchdog/mod.rs:2821`, `:2882`, `:2918`). `fn_lines` panics loudly when the signature is gone. |
| C3 | `6e61758` | Input: the scan that pins one injection site (red) | accept | The declared red commit: `src/platform/input.rs` holds only its tests module (+106) and `src/platform/mod.rs` gains `pub mod input;`. Tests before implementation, as the cut requires. |
| C4 | `35b0920` | Input: one module builds and sends every key record | accept | D1-D5, D9, D14. The four old builders are gone; `git show master:src/data/sequence.rs` confirms `type_text` already sent one `SendInput` for the whole text, `press_key` one for two records and `press_combo` one for the combo, so the port changes no send shape. `combo_events` / `unreleased_keys` keep their semantics (pinned by `the_key_ups_left_after_a_cut_short_combo`). |
| C5 | `b76df14` | Input: the mask joins the first key batch of its decision | accept | D10, D11. `dispatch` is gone (grep finds only `ipc_server::dispatch` and `dispatch_sent_messages`). The recorded red differs from the cut's prediction for a stated and verified reason. |
| C6 | `cf749c9` | Input: every key record carries its scan code and the extended flag | **changes requested** | The rule is implemented exactly as cut D7 prescribes, but its result contradicts the roadmap's What for item 3.1 for ten keys (R1-I1), and the deviation is attributed to the layout when it is the OS build (R1-M1). |
| C7 | `d3925bc` | Input: Text presses Enter and Tab | accept | D8. `text_strokes` (`src/platform/input.rs:305-333`) collapses `\r\n`, `\n`, `\r` to one Enter and `\t` to one Tab, keeps the order and the surrogate pairs, and the whole text stays one `SendInput`. `src/config/default_config.ron` is comment-only, 4 insertions and 4 deletions. |
| C8 | `8178926` | Bench: row R21, the build of the masked batch | accept | `r21_build_records` (`src/bench.rs:830-844`) times `Batch::new` + `push_mask` + `push_press` + `build_records`, with `init_scan_table()` once in the setup, so the writes read the real table. It measures the build half it claims. |
| C9 | `d38260a` | Docs: item 3.1 part 1 in the book, the README and the permalinks | **changes requested** | Known-issue row 103 lost a clause that is still true and `actions.md:358` still points the reader at it (R1-I2); row 34's Fixed link names a branch, not a commit (R1-M3). The rest of the commit is sound. |

No commit mixes unrelated items: each touches the files its subject names, and
C1's only product line is the visibility widening.

## 3. Findings

### R1-I1 (Important, C6 and C9) -- the builder half of KS-36 is not met for the ten navigation keys, and two status lines say it is

**Where**: `src/platform/input.rs:168-177` (the flag rule), `book/src/audit.md:680`,
`book/src/config/known-issues.md:82` (row 38). **Confidence**: CONFIRMED
(read-only `MapVirtualKeyW` / `MapVirtualKeyExW` probe on this machine, plus the
roadmap text).

**Problem.** `input_of` derives `KEYEVENTF_EXTENDEDKEY` from the byte above the
low byte of `MapVirtualKeyW(vk, MAPVK_VK_TO_VSC_EX)`, as cut D7 prescribes. On
this Windows build the OS returns no `0xE0` prefix for Insert, Home, PgUp,
Delete, End, PgDn and the four arrows -- for the thread's en-US layout and for
the Russian layout installed beside it alike (section 1.2). Those ten records
therefore carry `wScan` equal to the numpad's code and no extended flag. The
roadmap's **What** for item 3.1 (`book/src/roadmap.md:711`) requires the flag for
'the arrows, Ins, Del, Home, End, PgUp, PgDn, RCtrl, RAlt, Win and Apps', and
its **Acceptance** (`:717`) requires 'Left down (extended)'. Four of the eleven
names get the flag; seven do not.

**Why it matters.** The extended bit is what tells a scan-code consumer the
arrow from the numpad digit: `0x48` with `E0` is Up, `0x48` without it is numpad
8. The lane's own status wording -- 'every synthesized key press carries its
scan code and the extended-key flag' (`audit.md:680`, row 38) -- is false for
exactly the keys KS-36 names, and it is repeated in the CHANGELOG's Changed
entry. Row 38's own problem statement, which the lane rewrote, now says the
residual exists 'where the OS gives the key no `0xE0` prefix', which on this
machine is those ten keys; the row's status and its statement contradict each
other inside one table row. A roadmap acceptance criterion is the definition of
done, so an unmet one is a defect and not a note.

**Failure.** Bind `Alt+J` to `PressKey("Up")` and press it in a Remote Desktop or
Hyper-V window with NumLock on. The record is `wVk = VK_UP`, `wScan = 0x48`,
`dwFlags = 0`. A client that keys on the scan code resolves `0x48` without `E0`
to numpad 8 and types '8' instead of moving the cursor. The same holds for Left
(`0x4B` -> numpad 4), Home (`0x47` -> numpad 7), Insert (`0x52` -> numpad 0) and
the other six. Before the lane the record was `wScan = 0`, also wrong in a
different way; the lane does not make it worse, but it does not fix it either
and it says it did.

**What to do.** Pick one of the two and say which in the book:
(a) derive the flag from something that reports the prefix for those keys --
Microsoft's documented extended set is the only source I found that does -- and
keep D7's 'no hand list' objection in view by recording why the OS's own answer
is not sufficient here; or
(b) keep the rule and correct the claim: `audit.md:680`, row 38 and the CHANGELOG
entry must say that the builder half is fixed only for the keys whose table
entry carries the `0xE0` prefix, that the ten navigation keys are not fixed on
this Windows build, and that M4's first half is expected to fail for them.
Either way FU-I5 should name the OS build, not the layout (R1-M1).

**Checked and found correct.** The record shape itself: `wVk` set, `wScan` set,
`KEYEVENTF_SCANCODE` never set, `time` 0, the sentinel on every record. The
Unicode arm (`src/platform/input.rs:178-184`) sets `wVk = 0`, takes the unit from
`wScan` and combines `KEYEVENTF_UNICODE` only with `KEYEVENTF_KEYUP`, which is
what Microsoft's page requires. The flag is set for RCtrl, RAlt, LWin, RWin,
Apps, the numpad Divide and the seven media keys, and `0xE1` (Pause) gets none,
as D7 asks.

### R1-I2 (Important, C9) -- known-issue row 103 lost the clause that is still true, and `actions.md:358` still sends the reader to it

**Where**: `book/src/config/known-issues.md:171` (row 103) and
`book/src/config/actions.md:358`. **Confidence**: CONFIRMED (the diff, and the
remaining text of the row).

**Problem.** C9 deleted the first clause of row 103 -- 'The paste keystroke goes
out by virtual-key code with scan code 0 and no extended-key flag, as `Combo`
steps do (KS-36): whether `Shift+Insert` works in every terminal without the
extended flag is not verified (manual check MC6)' -- and kept only the UIPI
half. `impl.md` deviation 10 records the deletion as an interpretation of an
ambiguous cut instruction, but not its consequence. Three things are now wrong:

1. The deleted clause is still true. `VK_INSERT` gets `wScan = 0x52` and no
   extended flag on this build (section 1.2), which is the shape that made MC6
   open; `Paste(keys: "Shift+Insert")` is still unverified in terminals.
2. The row's status still reads 'Open until roadmap item 3.1' and its Audit
   column still links KS-36, although the remaining text is about UIPI, which
   has nothing to do with item 3.1 or with KS-36.
3. `actions.md:358` still lists 'the scan code of the keystroke' among the
   limits of rows 93 to 106. The page now points at a row that no longer
   mentions it.

**Why it matters.** The book's known-issues page is the index a reader checks a
config against, and the config reference points at it. A live caveat was removed
from the index while the condition it describes is unchanged, and a
cross-reference now promises a limit that is not there.

**Failure.** A reader configures `( keys: "F16", action: Paste(text: "...",
keys: "Shift+Insert") )`, finds that a terminal does not paste, opens
`actions.md` section 13.11, follows 'rows 93 to 106 (... the scan code of the
keystroke ...)' to row 103 and finds only a paragraph about UIPI. Nothing in the
book tells them that `Shift+Insert` is sent with `wScan = 0x52` and no
`KEYEVENTF_EXTENDEDKEY` on this build.

**What to do.** Either restore the clause with the lane's new facts (the
keystroke now carries the OS's scan code for the key, which for Insert has no
`0xE0` prefix on this build, so MC6 stays open and the row keeps its KS-36
link), or drop 'the scan code of the keystroke' from `actions.md:358` and give
the UIPI half its own status. Do not leave the row half-deleted.

### R1-M1 (Minor, C6 and C9) -- the missing prefix is attributed to the keyboard layout; it is not the layout

**Where**: `src/platform/input.rs:708-714` (the test's comment),
`book/src/config/keys.md:226` (the warning), `impl.md:144` and `:177`.
**Confidence**: CONFIRMED (read-only probe, section 1.2).

**Problem.** The comment says 'the layout this lane ran on (00000419, hkl
0x04190419) makes `MapVirtualKeyW` return the same low byte with no prefix'; the
book says 'on the layout this page was checked on (`00000419`) the arrows,
Home/End, Insert/Delete and PageUp/PageDown have none'; `impl.md:177` says
'Whether the missing prefix is a property of the layout or of this OS build is
undetermined; the layout must not be switched to find out.'

The probe settles it without switching anything: the calling thread's layout is
`0x4090409` (en-US) and returns `0x004B` for `VK_LEFT`, `0x0052` for `VK_INSERT`,
`0x0047` for `VK_HOME` and `0x0053` for `VK_DELETE` in mode 4; and
`MapVirtualKeyExW` with the two installed layouts (`0x4090409` and `0x4190419`)
returns the same values for both. The cause is the OS build, or something other
than the layout.

**Why it matters.** The book tells a reader on an en-US machine that the arrows
would get the flag on their layout, and they will not. It also sends FU-I2 (a
per-layout table through `MapVirtualKeyEx`) down a path that cannot fix it.

**Failure.** A reader with an en-US layout reads `keys.md` section 6.8, sees the
warning scoped to layout `00000419`, concludes their arrows are fine, binds
`PressKey("Up")` and gets numpad 8 in an RDP window.

**What to do.** Say 'on the Windows build this was measured on' in the test
comment, in `keys.md:226` and in `impl.md` section 6; record the two layouts and
the fact that both agree; and tell the orchestrator that FU-I2's premise is
ruled out for these ten keys.

### R1-M2 (Minor, C4) -- `push_mask` has no capacity guard

**Where**: `src/platform/input.rs:74-85`. **Confidence**: PLAUSIBLE (the shape
is wrong; no reachable path today).

**Problem.** `push_mask` writes `self.strokes[self.len]` and
`self.strokes[self.len + 1]` with no bounds check, while `push_press` right below
it checks `self.len + 2 > BATCH_CAPACITY` and returns `false`. The doc comment
states the invariant ('It is called on an empty batch only, so it cannot
overflow') but nothing enforces it.

**Checked**: the only production caller is `carry_out`, which calls it on a batch
it has just built with `Batch::new()`
(`src/hook/keyboard_hook_callback.rs:329-334`); the other callers are four tests
and `r21_build_records` (`src/bench.rs:838`), all on an empty batch. So there is
no reachable failure today.

**Failure (if a future caller breaks the convention).** A caller that pushes the
mask after a press, with `len` 15 or 16, panics with an index out of bounds. In
the hook callback that is the one place a panic must never happen: CLAUDE.md
rule 1 and KS-08 -- a panic there leaves a phantom-blocked keyboard.

**What to do.** Make the invariant impossible to break silently: return `bool`
as `push_press` does, or take the empty batch by value, or put an
`assert!(self.is_empty(), "invariant: the mask is pushed on an empty batch")` in
front of the two writes.

### R1-M3 (Minor, C9) -- row 34's Fixed link names a branch, not a commit

**Where**: `book/src/config/known-issues.md:78` (row 34, Where column) against
the legend at `:11`. **Confidence**: CONFIRMED.

**Problem.** The legend says '**Fixed**: the problem is gone; **Where** links the
merge commit that fixed it.' Row 34 links
`https://github.com/bluesteelll/key-switch-rs/commit/fix/input-module`, a branch
name. The URL resolves while the branch exists and returns 404 once it is
deleted, and it names no commit.

**Why it matters.** Every other Fixed row in the table links a sha. A reader who
follows this one after the merge gets a 404.

**Failure.** After the merge step deletes `fix/input-module`, the link in row 34
of the published known-issues page is dead.

**What to do.** Replace it with the merge commit's sha at the merge step; the
lane's hand-off list already names this, so it is a hand-off item and not a code
change.

### R1-M4 (Minor, C6) -- the read-only table test pins this build's values, and the cut's second-machine rule cannot be exercised inside the lane

**Where**: `src/platform/input.rs:687-820`. **Confidence**: PLAUSIBLE.

**Problem.** `EXPECTED` holds exact raw values (`0x0052`, `0x0047`, `0x0049`,
`0x0053`, `0x004F`, `0x0051`, `0x004B`, `0x0048`, `0x004D`, `0x0050`, `0x0054`,
`0xE11D`) and the test fails on any disagreement. They are correct for this build
and, as the probe shows, for both installed layouts -- so the scout's fear of a
layout-dependent failure is not confirmed. But a build or an environment where
`MapVirtualKeyW` reports Microsoft's documented `0xE0` prefixes fails the suite,
and D7's second-machine rule only escalates to the orchestrator; no CI run of
this branch exists yet, because only the merge step pushes.

**Failure.** On a runner whose `MapVirtualKeyW(VK_LEFT, MAPVK_VK_TO_VSC_EX)`
returns `0xE04B`, `cargo test --locked` fails with 'VK_LEFT: the table holds
0x0000E04B, expected 0x0000004B' and eleven more lines, and the merge's CI gate
goes red on a commit that is correct by the cut's own rule.

**What to do.** Keep the assertion (D7 forbids weakening it) but make the
hand-off explicit: the values in `EXPECTED` are this build's, not Microsoft's, and
a CI disagreement is an orchestrator decision between a table per OS build and a
table per layout. Note that with R1-M1 settled, a per-layout table (FU-I2) would
not change these ten keys.
## 4. Checked and found correct

### 4.1 The three `unsafe` blocks (`src/platform/input.rs`)

- `:133` `MapVirtualKeyW(code as u32, MAPVK_VK_TO_VSC_EX)` inside
  `from_map_virtual_key`. The SAFETY comment says it takes two scalars, reads no
  memory of ours and only reads the calling thread's layout. True: the signature
  is `(UINT, UINT) -> UINT`. It is reached only from `init_scan_table`
  (`:145-147`), which `MainThread::new` calls at `src/hook/main_thread.rs:721`,
  before the `installed` check; `table()` (`:154-156`) uses `get()` and falls back
  to `ZERO_TABLE`, so no path reaches it from the hook thread.
- `:215` `std::slice::from_raw_parts(slots.as_ptr().cast::<INPUT>(), len)`. The
  invariant holds: `fill_records` (`:201-207`) is the only writer of `slots`, it
  writes through `zip(batch.strokes())` so exactly `batch.len()` slots, and
  `batch.len() <= BATCH_CAPACITY` is the array's own length (`push_press` returns
  `false` at `len + 2 > 16`; `push_mask` is called on an empty batch).
  `MaybeUninit<INPUT>` has the size and alignment of `INPUT`, so the cast is
  layout-sound; `INPUT` is plain data with no drop glue; the slice is only read,
  by `SendInput`, and by `.len()` in `build_records`. The sizes are pinned by
  `a_record_and_its_buffer_have_the_size_the_build_assumes` (`:670`).
- `:245` `SendInput(records, size_of::<INPUT>() as i32)`. `records` is a live,
  fully initialised slice on the caller's frame; `cbSize` is the size of one
  `INPUT`; every record carries the sentinel because `input_of` is the only
  writer. Under `cfg(test)` the call is replaced by the recorder unless
  `force_real_send` is on, and only the `#[ignore]`d manual test turns it on
  (`:1167-1174`).

### 4.2 The hook path (`src/hook/keyboard_hook_callback.rs:313-371`)

- **No batch for an ordinary key.** `if !mask && fire.is_empty() { return false; }`
  (`:325-327`): two compares, no `Batch`, no record buffer, no recorder entry.
- **No press is split.** `push_press` adds the key-down and the key-up together or
  nothing; the overflow loop (`:341-343`) sends the full batch first and pushes
  again, and `send_counted` always empties the batch (`:274`), so the loop
  terminates after one iteration. No path sends a key-down without its key-up.
- **Batch order.** Mask first (`:331-334`), then the actions in order; a fast
  action that sends no key ends the batch before it runs (`:350-351`), a slow
  action ends it before it is queued (`:361-363`), and the end of `fire` sends
  what is left (`:369`). Pinned by
  `carry_out_sends_the_mask_and_the_first_key_in_one_batch` (`:1070`),
  `carry_out_keeps_the_order_of_a_decision_with_a_posted_message` (`:1110`) and
  `carry_out_sends_no_mask_stroke_when_the_decision_asks_for_none` (`:1170`).
- **Counters.** `send_counted` bumps `MenuMaskShort` and `KeyPressShort` at most
  once each per call, each only when the batch held that kind, and `Batch::clear`
  (`:100-104`) resets `len`, `mask` and `keys`, so a second batch of the same
  decision carries only its own kinds. Pinned by
  `a_short_batch_bumps_the_counter_of_each_kind_it_carried` (`:1318`), including
  the two-batch overflow case. `force_sent` is thread-local and is used by two
  tests only (`src/data/sequence.rs:337` goes through `send_strokes`, which bumps
  nothing), so the counter test cannot be made flaky by a parallel test.
- **The sentinel.** `injected_sentinel()` is written in one production place,
  `input_of` (`:194`), on every record kind; pinned per record by
  `every_record_of_every_batch_kind_carries_the_sentinel` (`:980`) and by the
  injection-site scan.
- **No double injection.** `carry_out` calls `fast.run()` only for
  `strokes() == None` (`:346-355`); the three key actions go through the batch.
  `FastAction::run` still contains `send_press` for them
  (`src/core/windows_actions.rs:222-232`), and its only other caller,
  `Win32Runner::action` (`src/core/executor/mod.rs:169`), is unreachable for a
  fast action in production: `submit` is called only in `carry_out`'s slow arm
  (`:363`).

### 4.3 The ported builders and their call sites

- `src/data/sequence.rs`: `type_text` (`:144-152`), `press_key` (`:156-160`),
  `press_combo` (`:168-180`) and `release_unreleased` (`:187-196`) now call
  `input::text_strokes` / `input::send_strokes` / `input::combo_events` /
  `input::unreleased_keys`. The three warning texts are unchanged and
  `send_or_warn` (`:201-205`) keeps them. Compared against
  `git show master:src/data/sequence.rs`: the old `type_text` already sent one
  `SendInput` for the whole text, the old `press_key` one for two records, the
  old `press_combo` one for the combo, and the old `unreleased_keys` filtered on
  the key-up flag with the same `sent.min(len)` clamp. No behaviour changed.
- The deleted pin `the_paste_adds_no_injection_site` is gone from
  `src/data/sequence.rs`, and its coverage is taken by
  `the_input_module_is_the_only_injection_site` (`src/platform/input.rs:558-616`),
  which counts `SendInput(`, `KEYBDINPUT {`, `injected_sentinel()`,
  `MapVirtualKeyW(` and `force_real_send` per file over `code_lines` +
  `production_lines`, with the tokens assembled so the file does not match itself.
  The scan reads code, so a token in a comment or a string cannot hide; it
  excludes `src/bench.rs`, `src/scan.rs` and `*/testing.rs`, which are test-only.
  Note that `production_lines` cuts at `#[cfg(test)]` + `mod tests {`, so the
  `#[cfg(test)]` items before `mod tests` are counted as production: that makes
  the scan stricter, not weaker.
- `src/core/executor/paste.rs`: the `Desk` signatures are unchanged; `ComboSent`
  is `pub` because `Desk::press` is a pub trait method, and the `#[cfg(test)]`
  `Win32Desk` still panics at every call (`:185-205`), so no test can reach a
  keystroke. `src/data/paste.rs:17` imports `is_modifier` from the module, and
  `src/engine/modifiers.rs:145-161` pins the two-way agreement with `MODIFIERS`.
- `src/system/system_function.rs`: `SystemFunction::key()` (`:47-56`) is the one
  place that names `VK_CAPITAL`, `execute` reads it (`:35-40`) and
  `FastAction::strokes` asks for it (`src/core/windows_actions.rs:198`).

### 4.4 The scans

- FU-S1: `tests_start` and `fn_lines` (`src/scan.rs:259-291`) read `code_lines`,
  so a brace in a string or a comment is no brace, and `fn_lines` panics with
  'no complete function `...` before the tests module' when the signature is
  gone, so a rename fails a scan loudly instead of passing it.
- The no-`log::` scan takes the whole non-test part of `src/platform/input.rs`
  (`src/logging/mod.rs:383`); the module names no `log::` at all.
- The watchdog's three tests use the shared helpers
  (`src/hook/watchdog/mod.rs:2821`, `:2882`, `:2918`), and
  `the_watchdog_injects_no_input` still scans the four watchdog files whole plus
  the four reinstall functions, with the tokens assembled.
- The gesture-path scan lists `src/platform/input.rs`
  (`src/hook/keyboard_hook_callback.rs:1923`) and reads `code_lines`.

### 4.5 The hot path, per event class

| Event class | What the lane adds | What it removes |
|---|---|---|
| An injected event, no decision | nothing: it passes before `decide_event` | nothing |
| An ordinary key | two compares (the early return) | nothing |
| A fast action that sends no key | `Batch::new()` (64 bytes of stack, two flag stores), one `strokes()` call, one empty `send_counted` | nothing |
| One key action, or the mask alone | one `OnceLock` load for the table, two `input_of` writes into a 640-byte uninitialised stack buffer, one slice, one `SendInput` of 2 records | the old builder's own array; no allocation, no lock, no timer, no extra Win32 call |
| The mask and one key action | as above, 4 records | **one `SendInput` instead of two** |
| A slow action | `Batch::new()`, one empty `send_counted`, then `submit` | nothing |
| The executor's `Text` | off the hook path: one `Vec<Stroke>` and one `Vec<INPUT>` on the executor | nothing on the hook path |
| Start-up | 256 `MapVirtualKeyW` calls on the main thread, once, before the hook exists | nothing |

No allocation, no lock, no blocking, no new Win32 call and no new timer on the
hook path. The 640-byte buffer is `MaybeUninit`, so it costs stack and no
initialisation. The owner's rule (key-to-action latency is the top non-functional
priority) is respected, and for a masked decision the lane removes one
`SendInput`.

### 4.6 The bench rows (C1, C8)

- `r21_build_records` (`src/bench.rs:830-844`) times what it claims: the batch
  build and the four `input_of` writes through `build_records`, with no
  `SendInput`, no recorder entry and no counter. `init_scan_table()` runs once in
  the setup, so the writes read the real table. The slice's `.len()` lets the
  compiler drop the slice itself, which costs nothing to measure.
- `r22_carry_out` (`:862-879`) builds its decisions before the samples, drains
  `fast_actions_run()` after each sample, and does not call `SendInput` under
  `cfg(test)`. It does not drain `input::recorded()`, so the ring fills and drops
  inside the timing; that is a fixed-array store on HEAD against a thread-local
  `Vec` push on P, which the cut states as an asymmetry in HEAD's favour.
- **Is the D16 gate meaningful?** It bounds the added build cost by the measured
  build cost (`H R22 p50 <= P R22 p50 + H R21 p50`), which is a real if weak
  bound. What it cannot see is the one thing that dominates in production -- the
  `SendInput` call, and the fact that a masked decision now makes one instead of
  two. The cut says so, and the lane states the saving without a number. I
  accept that; the official three-run measurement is the tester's.

### 4.7 House rules

- **ASCII**: the changed source files carry no new non-ASCII character. The two
  added lines that contain one (`src/config/default_config.ron:173`,
  `src/data/sequence.rs:138`) reuse characters already present at master (the
  rocket of the `Text` example and an em dash).
- **Line endings**: no changed file has a bare LF; every one is CRLF-only.
- **`expect`**: no new `unwrap()`. The module uses `unwrap_or` on proven
  fallbacks and `expect` with a message in the scans.
- **`Display`**: no new variant of an enum that has a `Display` impl. `Stroke`,
  `Recorded` and `ComboSent` are new types with `Debug` only, which R6 does not
  require.
- **Dependencies**: `Cargo.toml` and `Cargo.lock` are untouched.
- **`#[allow]`**: the lane removed one (`press_vk`'s
  `#[cfg_attr(test, allow(dead_code))]`) and added none; the ones that remain
  (`src/system/system_function.rs:16`, `src/data/binding.rs:136`,
  `src/data/key_combination.rs:41`, `src/lib.rs:28`) are pre-existing and carry
  a justifying comment.
- **Tests**: in `#[cfg(test)] mod tests` at the bottom of each file, with real
  `VK_*` constants; the one manual test is `#[ignore = "manual: ..."]`.
- **Print macros**: none added.
- **The sentinel**: on every synthesized event, through the single writer.

## 5. The developer's recorded deviations (`impl.md` sections 6-8)

| # | Recorded deviation | Verdict |
|---|---|---|
| 1 | C5's red differs from the cut's prediction (one batch of two strokes, not two batches of two) | **accept**. The reason is verifiable: at C4 the key action still went through `FastAction::run`, which records nothing under test, so the parent's record held only the mask. The red is real and the prediction was wrong about its shape. |
| 2 | C4 took `ScanTable::from_map_virtual_key` and `Batch::clear` from C6 | **accept**. C3's scan demands exactly one `MapVirtualKeyW(` call site, so the table had to exist in C4; the dead-code allowance was removed when `init_scan_table` began to call it. |
| 3 | C5 deleted `dispatch` | **accept**. D10's table replaces it and an unused private function fails clippy. |
| 4 | C6 corrected the expected scan codes to the measured ones under D7 | **accept as procedure, reject as outcome**. The procedure is exactly D7's correction rule and no assertion was dropped. But the corrected values are what makes R1-I1 a defect, and the attribution to the layout is wrong (R1-M1). |
| 5 | C6's CHANGELOG entry carries one clause more than the cut's sentence | **accept**. The clause ('so a key whose table entry carries no `0xE0` prefix is sent without the flag') is the honest qualifier the cut's sentence lacked. |
| 6 | C6's commit message contains one wrong sentence about the OS's reverse mapping | **accept**. A commit message cannot be amended under the lane's rules, the correction is in `impl.md`, and I found no file in the tree that repeats the sentence. |
| 7-9, 11-13 | the C9 permalink record: the 7-character sha, `errors.md`'s facts line, `known-issues.md:10`, the five `default_config.ron` ranges, `actions.md:68`, and the defects the re-pin produced and repaired | **accept**. I verified a sample of the re-derived targets rather than the counts: `src/core/windows_actions.rs:334` and `:351` are the `spawn` and the `ShellExecuteW`; `src/config/default_config.ron:305` and `:345-356` are the `Ctrl+Pause` example and the LShift `DoubleTap` block; `keys.md:219` -> `input.rs:158-198` is `input_of`; `keys.md:223` -> `:351-368` is `is_modifier`; `actions.md:469` and `known-issues.md:79` -> `:370-388` is `combo_events`; `glossary.md:321` -> `:300-333` is `text_strokes`. All in range, all on the function the sentence names. |
| 10 | known-issue row 103 lost its first clause | **reject the judgement, accept the record**. The deletion is recorded, but its consequence was not assessed: the clause is still true (R1-I2). |
| 14 | the commit trailer names `MiniMax-M4 5.5` rather than `Opus` | **accept**. CLAUDE.md asks for the model that wrote the commit; the developer named it truthfully. The routing expectation is the orchestrator's, not a code defect. |

**The 'Facts describe commit' convention**: satisfied. Every edited page names a
sha (`8178926`) and the branch, and none claims to describe the head of the lane.
`architecture.md:30` cites `src/platform/mod.rs:17-24`, which is the eight `pub
mod` lines (verified). `audit.md` changed exactly one line, its KS-36 status line,
which is all CLAUDE.md allows.

**The three scout findings that are not in the lane's record**:

1. *The inverted assertion message at `src/hook/main_thread.rs:1094-1097`* --
   **REFUTED**. `assert!(cond, msg)` prints `msg` when `cond` is false, so
   'the RCtrl key-down carries no extended flag' is the correct failure text for
   an assertion that the flag is set. Nothing to fix.
2. *`push_mask` has no capacity guard* -- **confirmed as R1-M2** (Minor,
   PLAUSIBLE, no reachable path).
3. *The read-only table test pins this machine's measured values* -- **confirmed
   as R1-M4**, with the correction that the values are this build's and hold for
   both installed layouts, so the risk is an OS-build difference, not a layout
   difference.

## 6. Areas not examined

- **`cargo test --locked`, the bench and the mutation sweep**: the tester's. I
  ran only the two static gates.
- **The 12 ignored tests and the owner's manual checks M1-M8**: never run, by
  rule. M4 is discussed in section 1.3 because it is the check that matters here;
  its result is not known.
- **What a target application does with the record**: no injection was performed
  and none is allowed. Section 1.1 rests on Microsoft's pages, Microsoft's own
  PowerToys note and third-party A/B traces, not on an observation of this
  daemon.
- **The full permalink reconciliation of C9** (165 -> 148, 25 identical, 123
  re-derived, 13 plain paths, 3 dropped, 0 out of range): I did not re-run the
  counting scripts. I checked the arithmetic of `impl.md` 8.2 against the diff
  and verified eight of the re-derived targets by hand.
- **`mdbook build` and the `cfgcheck` harness**: the developer's record; not
  re-run.
- **The held-modifier half of item 3.1** (`p3-3.1-held-modifiers`), `src/logging/
  writer.rs` (FU-W1) and the engine's decision logic: outside this lane's diff or
  untouched by it.
- **The full text of the three critiques**: read only through `cut.md` and
  `rulings.md`.

REVIEW DONE
