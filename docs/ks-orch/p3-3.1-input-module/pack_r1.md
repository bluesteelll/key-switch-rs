# Context pack r1 - p3-3.1-input-module (roadmap item 3.1, part 1 of 2; KS-36)

Scout: project-analyst. Read-only pass over the lane inputs and the tree at HEAD.

| Item | Value |
|---|---|
| Repository | `C:/projects/switch-rs` |
| Branch | `fix/input-module` |
| HEAD examined | `d38260a2a49b72fcf27d3eb6ce86c296742761ea` (C9) |
| Base | `master` = `origin/master` = `fc97949ba1037edf55eb24a41129fa2d460c8156` |
| Working tree | clean at HEAD (`git status --short` empty) |
| Lane diff | 28 files, +2300/-805 (`git diff --stat master..HEAD`) |
| Commits | 9 (C1 `1130882`, C2 `eae9dff`, C3 `6e61758`, C4 `35b0920`, C5 `b76df14`, C6 `cf749c9`, C7 `d3925bc`, C8 `8178926`, C9 `d38260a`) |
| Inputs read | lane `spec.md`, `notes-from-lane-3.md`, `cut.md` (936 lines), `rulings.md`, `impl.md` (558 lines), `bench-dev-probe.md`, `state.md`; `phase-3/follow-ups.md`; `p3-3.4-groundwork/cut.md`, `p3-3.5-budget-bench/cut.md`, `p3-3.2-seq-chord-matching/{test_r1.md,test_r2.md,mutate.ps1}` |
| Sources read | `CLAUDE.md`; `src/platform/input.rs`, `src/platform/mod.rs`, `src/scan.rs`, `src/hook/keyboard_hook_callback.rs`, `src/hook/main_thread.rs`, `src/hook/watchdog/mod.rs`, `src/core/windows_actions.rs`, `src/system/system_function.rs`, `src/data/sequence.rs`, `src/data/paste.rs`, `src/core/executor/paste.rs`, `src/core/executor/testing.rs`, `src/engine/modifiers.rs`, `src/logging/{mod,counters}.rs`, `src/bench.rs`, `CHANGELOG.md`; book pages `audit.md`, `config/{known-issues,errors}.md` |
| Not run | no cargo command, no test, no bench, no daemon, no `swch`, no hook, no `SendInput`, no registry write, no ignored test, no git write |

Every anchor below was read on the tree at HEAD unless the line says otherwise. Where a cut anchor no longer
exists, the current one is given. Claims about the lane's own records are attributed to `impl.md` / `cut.md`.

## 1. Scope in one screen

### 1.1 What the lane is

Roadmap item 3.1 "Single input module" (`book/src/roadmap.md:709-719`), **part 1 of 2**: the *builder* half.
After this lane `src/platform/input.rs` is the only place in `src` that writes a `KEYBDINPUT` and the only place
that calls `SendInput`; every virtual-key stroke carries the scan code `MapVirtualKeyW(MAPVK_VK_TO_VSC_EX)`
gives and `KEYEVENTF_EXTENDEDKEY` when the byte above that code's low byte is `0xE0`; `Text` presses Enter for
`\n`, `\r`, `\r\n` and Tab for `\t`, in one `SendInput`; the menu mask key shares the `SendInput` with the
first key-injecting action of its decision; the two short-batch counters count a batch kind once per batch.

### 1.2 Owner rules that constrain it

| Rule | Where it binds in this lane |
|---|---|
| Lowest key-to-action latency (CLAUDE.md, owner decision 2026-10-19) | fixed-capacity batch on the stack, no allocation, no lock, no Win32 call per key; R22's gate `H R22 p50 <= P R22 p50 + H R21 p50` (`cut.md` D16) |
| No key may ever stick | a press is never split between two `SendInput` calls (`Batch::push_press` returns `false` on a full batch, `src/platform/input.rs:87-98`; `carry_out` sends and pushes again, `src/hook/keyboard_hook_callback.rs:341-343`). A **short** batch is counted, not repaired (FU-I1) |
| Every synthesized event carries `injected_sentinel()` (CLAUDE.md rule 3) | one writer: `input_of`, `src/platform/input.rs:194`; pinned by `platform::input::tests::the_input_module_is_the_only_injection_site` (`src/platform/input.rs:558`) |
| RON config untouched | no config field, key name or default changes; only two comment lines in `src/config/default_config.ron` (C7) |
| Hook callback is the hot path | the module names no `log::` at all; the no-`log::` scan takes its whole non-test part (`src/logging/mod.rs:383`) |

### 1.3 Non-goals of this lane

- **The held-modifier half** of item 3.1 - the roadmap line "`(Left, [LAlt])` builds LAlt up, Left down (extended),
  Left up (extended), LAlt down, E8 down, E8 up" (`book/src/roadmap.md:717`) - belongs to `p3-3.1-held-modifiers`
  (`cut.md` Q7, section 8). An ACCEPT of this lane must not be read as closing roadmap item 3.1.
- **FU-I1 to FU-I5** are declared, not implemented (`impl.md` section 11).
- The app-level half of KS-36 (RDP, VM, games, AltGr) stays a manual check (M4).
- `src/logging/writer.rs` (FU-W1) is in the cut's "must not change" list and was not touched.
- The raw stroke of new feature 5 (FU-I4) - a declared deviation from `spec.md:11-12`, confirmed by the orchestrator
  (`rulings.md`, round 1).

## 2. The cut's decisions D1-D16, with the anchor at HEAD

Cut: `<orch>/p3-3.1-input-module/cut.md` (CUT READY, revision 3). Each row: what it requires in the code, then the
anchor at `d38260a`.

| # | What the decision requires | Anchor at HEAD `d38260a` |
|---|---|---|
| D1 | New `src/platform/input.rs`; it imports exactly `crate::core::constants` and `crate::logging::counters` | imports `src/platform/input.rs:16-17`; `pub mod input;` `src/platform/mod.rs:21`; pin `the_module_imports_only_the_sentinel_and_the_counters` (`input.rs:622`) |
| D2 | `Stroke` (Key/Unicode + direction); `Batch` of 16 on the stack; `push_press` returns `false` when full, so a press is never split | `BATCH_CAPACITY` `:20`; `Stroke` `:25-41`; `Batch` `:44-104`; `push_mask` `:76-85`; `push_press` `:87-98`; `clear` `:100-104` |
| D3 | One record writer (`input_of`) sets the sentinel on every record; `send_counted` fills a fixed `[MaybeUninit<INPUT>; 16]`, `send_strokes` a heap buffer (executor only) | `input_of` `:165-198` (`KEYBDINPUT {` `:189`, sentinel `:194`); `fill_records` `:201-207`; `records_prefix` `:210-216`; `build_records` `:225-231`; `send_counted` `:251-278`; `send_strokes` `:280-303` |
| D4 | Exactly three `unsafe` blocks, each with its own SAFETY invariant | `MapVirtualKeyW` `:133` (SAFETY `:130-132`); `from_raw_parts` `:215` (SAFETY `:211-214`); `SendInput` `:245` (SAFETY `:241-244`) |
| D5 | `cfg(test)` seam: one ordered thread-local ring of 8 entries; `force_sent`, `force_real_send`; the recorder sits **before** `mod tests` | `Recorded` `:413-431`; `RING_ENTRIES` `:433`; `Ring` `:437-479`; `thread_local!` `:481-490`; `record` `:491`; `recorded` `:498`; `force_sent` `:505`; `force_real_send` `:517`; `prefix_of` `:528`; `call_send_input` `:233-249`; `mod tests` `:540` |
| D6 | `ScanTable` (`[u32; 256]`, raw value untruncated), built once on main **before** the `installed` check; `table()` uses `get()`, never `get_or_init` | `ScanTable` `:111-137`; `ZERO_TABLE` `:139`; `SCAN_TABLE` `:140`; `init_scan_table` `:145-147`; `table` `:154-156`; call site `src/hook/main_thread.rs:721`, `installed` `:722-729` |
| D7 | The flag is derived from the byte above the low byte (`((raw >> 8) & 0xFF) == 0xE0`), never from a hand list; `0xE1` gets none; a Unicode stroke is exempt | `src/platform/input.rs:168-177` (flag `:170-172`, `wScan` `:176`); Unicode arm `:178-184`; pin `the_table_holds_the_scan_codes_of_the_layout_independent_keys` (`:697-825`) |
| D8 | `text_strokes`: one Enter press for `\r\n`, `\n`, `\r`; one Tab press for `\t`; the rest as Unicode pairs; the whole text is one `SendInput` | `text_strokes` `src/platform/input.rs:305-335`; `type_text` `src/data/sequence.rs:144-153`; `send_strokes` `input.rs:280-303` |
| D9 | `FastAction::strokes()` and `SystemFunction::key()` say whether an action injects a key; the old builders are deleted | `src/core/windows_actions.rs:194`; `src/system/system_function.rs:47`; `send_press` `src/platform/input.rs:337-341`; the deleted builders are absent at HEAD |
| D10 | `carry_out` builds one batch: mask first, then the actions; a non-input action, a slow action, a full batch and the end of `fire` end a batch | `src/hook/keyboard_hook_callback.rs:313-370` (early return `:325`, `push_mask` `:332`, overflow `:341`, non-input `:349`, slow `:357`, final send `:369`) |
| D11 | The two counters count a **batch** kind once per batch; a send empties the batch and clears both flags | `src/logging/counters.rs:28-32`, `:137-138`; bumps `src/platform/input.rs:265-272`; `Batch::clear` `:100-104`; pin `a_short_batch_bumps_the_counter_of_each_kind_it_carried` (`keyboard_hook_callback.rs:1318`) |
| D12 | Five scans: the injection-site scan, the no-`log::` scan, FU-S1's three migrations, the modifier pin, the gesture-path file list | `src/platform/input.rs:558-620`; `src/logging/mod.rs:383`; `src/scan.rs:118`, `:261`, `:273`, `:296`; `src/engine/modifiers.rs:145-159`; `src/hook/watchdog/mod.rs:2821`, `:2882`, `:2918`; `src/hook/keyboard_hook_callback.rs:1896`, `:1923` |
| D13 | The ignored manual injection test moves into the module and stays ignored; the pin `the_paste_adds_no_injection_site` is deleted | moved test `src/platform/input.rs:1168-1175`; the deleted pin is absent at HEAD |
| D14 | The executor keeps its four wrappers and the three warning texts | `src/data/sequence.rs:144`, `:156`, `:168`, `:187`, `:201-205` |
| D15 | A page is edited when its sentences change; the permalinks into the edited files are re-pinned to the lane's sha | the re-pinned sha is `8178926` (C8); `src/platform/mod.rs` has 24 lines and its 8 `pub mod` lines are `:17-24`, the range `book/src/architecture.md:30` cites (verified) |
| D16 | Bench rows R21 (evidence), R21v (probe), R22 (gate); P = `master` + C1 | `src/bench.rs:164-176`, `:823-844` (R21), `:846-855` (R21v), `:857-879` (R22), registration `:2131`, `:2137`, `:2143` |

## 3. Per-commit table

Files per commit from `git show --stat`; the pin column names the red test or the pin that proves the commit.

| # | sha | Files touched | What it must achieve | The red / pin that proves it |
|---|---|---|---|---|
| C1 | `1130882` | `src/bench.rs` (+63/-2), `src/hook/keyboard_hook_callback.rs` (1 line), `CHANGELOG.md` | Add rows R21v and R22; widen `carry_out` to `pub(crate)` so `crate::bench` can time it. P = `master` + C1. | No red (the bench is ignored, counted apart). Proof: the three gates plus one bench run. The one product change is `pub(super) fn carry_out` -> `pub(crate) fn carry_out`, one line, nothing else in the file changed. |
| C2 | `eae9dff` | `src/scan.rs` (+81), `src/logging/mod.rs`, `src/hook/keyboard_hook_callback.rs`, `src/system/system_function.rs`, `src/hook/watchdog/mod.rs` (+130/-112) | FU-S1: the three line-based scans read code, not lines; `tests_start` and `fn_lines` move into `src/scan.rs`. | Red (compile error) on the parent: `scan::tests::fn_lines_and_production_lines_read_code_not_lines` - two `E0425` (`fn_lines`, `tests_start`), `logs/c2-red.log`. Bite proof `impl.md` 4.1. |
| C3 | `6e61758` | `src/platform/input.rs` (new, tests only, +106), `src/platform/mod.rs` | **Declared red commit.** The scan that pins one injection site (D12 item 1) plus the import-set assertion of D1. | Red = the predicted five-line report (`impl.md` section 3): `SendInput(` in 4 files, `KEYBDINPUT {` in 4, `injected_sentinel()` in 5, `MapVirtualKeyW(` in 0, `force_real_send` in 0. |
| C4 | `35b0920` | `src/platform/input.rs` (+741), `src/core/windows_actions.rs`, `src/data/sequence.rs` (-343), `src/system/system_function.rs`, `src/data/paste.rs`, `src/core/executor/{paste,testing}.rs`, `src/engine/modifiers.rs`, `src/hook/keyboard_hook_callback.rs`, `src/logging/mod.rs`, `CHANGELOG.md` (+919/-493) | D1-D5, D9, D14: one module builds and sends every key record; the four old builders are deleted; the mask and the key still go out in separate calls. | Red = C3's scan (now green). Pins: the record tests (`input.rs:654`, `:670`, `:980`, `:1006`, `:1032`), `send_press_records_one_key_press` (`:1065`), the moved tests (`:1093`, `:1115`, `:1125`), the engine-side modifier pin (`src/engine/modifiers.rs:145`), `src/platform/input.rs` in the gesture-path file list (`keyboard_hook_callback.rs:1923`). Bite proof `impl.md` 4.3. |
| C5 | `b76df14` | `src/hook/keyboard_hook_callback.rs` (+387), `src/platform/input.rs` (+25), `src/logging/counters.rs`, `src/core/windows_actions.rs` (-3), `CHANGELOG.md` (+380/-45) | D10, D11: the mask joins the first key batch of its decision; `dispatch` is deleted; the recorder gains `NotInput`/`Queued`; a send empties the batch and clears the flags; the counters change meaning. | Red = `carry_out_sends_the_mask_and_the_first_key_in_one_batch` (`src/hook/keyboard_hook_callback.rs:1070`); the cut predicted two batches of two strokes, the red was **one batch of two strokes** (deviation 5.1). Pins: `:1110`, `:1170`, `:1318`; the three pre-existing `carry_out` tests stay green (`:1377`, `:1414`, `:1442`). |
| C6 | `cf749c9` | `src/platform/input.rs` (+191), `src/hook/main_thread.rs` (+81), `CHANGELOG.md` (3 files, +273/-5) | D6, D7: `ScanTable::from_map_virtual_key`, the `OnceLock`, `init_scan_table()`, `table()`'s new body, the call in `MainThread::new` before the `installed` check. | Red = `hook::main_thread::tests::every_key_record_carries_its_scan_code_and_the_extended_flag` (`src/hook/main_thread.rs:1042`): "the Left key-down's wScan is 0, expected 0x4B" (`impl.md` section 3). Pins: the read-only table test (`src/platform/input.rs:697`), `a_batch_built_with_the_zero_table_has_no_scan_code_and_no_flag` (`:825`), `the_process_table_is_what_map_virtual_key_returns` (`:846`). |
| C7 | `d3925bc` | `src/platform/input.rs` (+138), `src/data/sequence.rs` (+126), `src/config/default_config.ron` (4/4), `CHANGELOG.md` (4 files, +257/-18) | D8: `Text` presses Enter and Tab; the macro step and the `Text` action share one batch and one call. | Red = `data::sequence::tests::type_text_presses_enter_for_a_newline` (`src/data/sequence.rs:362`): "stroke 2 is Unicode { unit: 10 }, expected Key { vk: VIRTUAL_KEY(13) }". Pins: `text_strokes_presses_enter_and_tab_and_keeps_the_order_of_the_text` (`input.rs:864`), the private-use unit test (`:931`), the long-text acceptance (one `Recorded::Batch`, `len == 4000`, `truncated == true`). |
| C8 | `8178926` | `src/bench.rs` (+35), `CHANGELOG.md` (2 files, +38) | Bench row R21, the build of the masked batch through `input::build_records`; its setup calls `init_scan_table()` once so the writes read the real table. | No red (ignored bench). Pin: `build_records` (`src/platform/input.rs:225-231`) and the row (`src/bench.rs:823-844`). |
| C9 | `d38260a` | `README.md`, `book/src/{architecture,audit,build-and-run,gaps,glossary}.md`, `book/src/config/{actions,errors,keys,known-issues}.md` (10 files, +161/-160) | D15: the sentence-level book edits and the re-pinning of the permalinks into the files the lane edits, to the sha of C8 (`8178926`). | No red (a docs commit). Proof: `mdbook build` exits 0; the RON examples of the edited pages load through the `cfgcheck` harness (15 of 15); `git diff` shows no removed `-### ` heading and no `-<a id=` anchor; the permalink record in `impl.md` section 8. |

## 4. Hot-path facts a reviewer must check

### 4.1 What `carry_out` does per decided event now

`src/hook/keyboard_hook_callback.rs:313-370`. It is called from the hook callback (`:373` ff., the call site at the
decision branch) and from the main loop's timer drain.

1. **Early return** (`:325-327`): `if !mask && fire.is_empty() { return false; }`. An ordinary key builds **no batch at
   all** - no `Batch`, no record buffer, no recorder entry. Two compares.
2. **`Batch::new()`** (`:329`): a 64-byte stack array of 16 `Stroke` plus `len`, `mask`, `keys`
   (`src/platform/input.rs:54-64`). No heap.
3. **Mask push** (`:332`): `batch.push_mask()` adds the menu mask key's down and up and sets the `mask` flag
   (`input.rs:76-85`). It is called on an empty batch only.
4. **Walk of `fire`** (`:334-367`): for a fast action with a key, `while !batch.push_press(vk) { input::send_counted(&mut batch); }`
   (`:341-343`) - a full batch is sent first, so a press is never split between two calls. For a fast action with no
   key: `send_counted` (`:350`), then `fast.run()` (`:351`), then `record(NotInput)` under test (`:353`). For a slow
   action: `send_counted` (`:361`), then `hook.submit(action, target)` (`:363`), then `record(Queued)` (`:365`).
5. **End of `fire`**: `send_counted` (`:369`) sends what is left.

**What ends a batch**: a fast action that sends no key; a slow action; a full batch (the overflow send); and the end
of `fire`. `send_counted` on an empty batch returns at once, sends nothing, records nothing and bumps nothing
(`input.rs:252-255`).

**`ran_action`** is true when the mask or a fast action ran on this thread; a queued action does not count.

### 4.2 What `send_counted` does

`src/platform/input.rs:251-278`.

- **The fixed buffer** (`:256-257`): `[MaybeUninit<INPUT>; BATCH_CAPACITY]` on `send_counted`'s own frame, built with
  `std::array::from_fn(|_| MaybeUninit::<INPUT>::uninit())`. 16 slots, 640 bytes of stack for a 40-byte `INPUT`
  (the `size_of` is pinned by `a_record_and_its_buffer_have_the_size_the_build_assumes`, `input.rs:670`).
- **`fill_records`** (`:201-207`, called at `:258`): writes `batch.len()` records through `input_of` and returns the
  count. The slots beyond `len` are never written.
- **`records_prefix`** (`:210-216`, called at `:259`): builds the slice over the written prefix. **The third
  `unsafe` block** is `std::slice::from_raw_parts` at `:215`.
- **The send** (`:259`): `call_send_input(records_prefix(&slots, len))` -> the only `SendInput(` in `src`, at `:245`
  (the second `unsafe` block is `MapVirtualKeyW` at `:133`).
- **The recorder entry** (`:261-267`, `cfg(test)` only): `Recorded::Batch { strokes: batch.strokes, len, truncated: false, sent }`.
  `truncated` is always `false` here, because a `Batch` cannot exceed `BATCH_CAPACITY`; the flag is only ever `true`
  for the executor path (`send_strokes`, `:295`).
- **The counters** (`:268-275`): if `sent != len`, `MenuMaskShort` is bumped when the batch held the mask and
  `KeyPressShort` when it held a key press - **once per batch**, each independently.
- **The batch is emptied** (`:277`): `batch.clear()` sets `len = 0`, `mask = false`, `keys = false`
  (`input.rs:100-104`), so a second batch of the same decision carries only its own kinds.

### 4.3 Where the sentinel is written

`injected_sentinel()` is written in **one** production place: `input_of`, `src/platform/input.rs:194`
(`dwExtraInfo: injected_sentinel()`). The definition and the reader are in `src/core/constants.rs` (the scan expects
2 occurrences there, 1 in the module). The scan that pins this: `platform::input::tests::the_input_module_is_the_only_injection_site`
(`input.rs:558-620`), whose expected table is `SendInput(` -> `src/platform/input.rs`: 1; `KEYBDINPUT {` -> 1;
`injected_sentinel()` -> `src/core/constants.rs`: 2 and `src/platform/input.rs`: 1; `MapVirtualKeyW(` -> 1;
`force_real_send` -> 1.

### 4.4 Where the scan table is built and read

- **Built**: `ScanTable::from_map_virtual_key`, `src/platform/input.rs:128-137`, 256 `MapVirtualKeyW` calls, once.
  Reached only through `init_scan_table()` (`:145-147`, `SCAN_TABLE.get_or_init`), called from `MainThread::new`
  at `src/hook/main_thread.rs:721`, **before** the `installed` check at `:722`.
- **Read**: `table()` (`:154-156`) uses `SCAN_TABLE.get().unwrap_or(&ZERO_TABLE)` - never `get_or_init`, so no path
  reaches `MapVirtualKeyW` from the hook thread. `fill_records` (`:202`) and `send_strokes` (`:285`) call it once per
  send; `input_of` takes the table as a parameter (`:165`).
- **The value**: the raw `u32` from `MapVirtualKeyW`, untruncated. `lookup` (`:122-124`) returns 0 for a code above
  `0xFF`.

### 4.5 Cost per event class

Per key-down the lane **adds**: no heap allocation (the batch is 64 bytes of stack, the record buffer 640 bytes of
stack), no lock, no timer, no wake-up, no new Win32 call on the hook thread (the table is an index), one `OnceLock`
load per record (`injected_sentinel()` is `SENTINEL.get_or_init`). Per key-down the lane **removes**: for a masked
decision, **one `SendInput` instead of two** (the mask and the first key press share one call) - a saving the bench
cannot measure, because the bench injects nothing (`cut.md` D16, R-13).

| Event class | Cost at HEAD | Anchor |
|---|---|---|
| An injected event, no decision (`decide_event` -> `None`) | passes before `decide_event`; no `carry_out` | `keyboard_hook_callback.rs:245`, `:292-302` |
| An ordinary key (no mask, empty `fire`) | the early return: two compares, no batch | `:325-327` |
| A fast action that sends no key (`SwitchLanguage`, `SwitchLanguageBackward`, `PostMessage`, `DoNothing`) | `Batch::new()` (64 bytes, two flag stores), one `strokes()` call, one empty `send_counted` (one `is_empty` check, no record buffer), then the action | `:349-354`, `input.rs:252-255` |
| The mask alone, or one key action (`PressKey`, `Media`, `ToggleCapsLock`) | one `SendInput` of 2 records; the build is 2 `input_of` writes into the 16-slot buffer and one slice | `input.rs:201-216`, `:259` |
| The mask **and** one key action | **one** `SendInput` of 4 records (was two calls of 2) | `:332`, `:341`, `:369` |
| A slow action (`Launch`, `OpenUrl`, `Text`, `Paste`, `Sequence`) | `Batch::new()`, one empty `send_counted`, then `hook.submit` | `:357-366` |
| An auto-repeat of a `PressKey` binding; a timer that fires a key action | the same per repeat / the same path as the callback's | `windows_actions.rs:214-236`; the main loop's drain |
| Start-up | 256 `MapVirtualKeyW` calls on the main thread, before `hook.install()` | `main_thread.rs:721` |

**The executor's `Text`**: off the hook path. `text_strokes` builds a `Vec<Stroke>`
(`input.rs:305-335`), `send_strokes` builds a `Vec<INPUT>` on the heap and calls `SendInput` **once** for the whole
text (`input.rs:280-303`), however long it is; the recorder entry carries `len = strokes.len()` and
`truncated = strokes.len() > BATCH_CAPACITY` (`:295`). The two `Vec`s are the executor's, not the hook path's.

## 5. The developer's recorded deviations and observations - each one a "verify"

Source: `impl.md` sections 6, 7 and 8. Each row says what the developer wrote and where a reviewer should look.

| # | What the developer recorded | Where to verify |
|---|---|---|
| 5.1 | **C5's red differed from the cut's prediction**: the cut predicted *two* batches of two strokes, the red was **one** batch of two strokes, because at C4 the key action still went through `FastAction::run`, which records nothing under test. | `git show -s --format=%B b76df14`; `logs/c5-red.log`; the test `src/hook/keyboard_hook_callback.rs:1070` |
| 5.2 | **Work moved between C4 and C5**: `ScanTable::from_map_virtual_key` and `Batch::clear` came in at C4 (with dead-code allowances); `Recorded::NotInput`/`Queued` were left to C5; `FastAction::strokes` carried an allowance until `carry_out` called it; `send_or_warn` gives `press_key` the same `inputs` suffix; `SystemFunction::execute` reads `self.key()` so `VK_CAPITAL` is named once; `ComboSent` is `pub` because `Desk::press` is a pub trait method. | `src/platform/input.rs:128-137`, `:100-104`, `:413-431`; `src/core/windows_actions.rs:194`; `src/data/sequence.rs:201-205`; `src/system/system_function.rs:38`, `:47` |
| 5.3 | **C5 deleted `dispatch`**: D10's table replaces it and an unused private function fails clippy. | no `fn dispatch` in `src/hook/keyboard_hook_callback.rs` at HEAD (verified by grep); `cut.md` D10 |
| 5.4 | **C6 corrected the expected scan codes to the measured ones** under D7's rule and renamed the test; no assertion was dropped or ignored. | `src/platform/input.rs:697-825` (the `EXPECTED` table and the comments that name FU-I5) |
| 5.5 | **C6's CHANGELOG entry carries one clause more than the cut's sentence**: the scan code and the flag come from `MapVirtualKeyW` on the daemon's keyboard layout. | `CHANGELOG.md` under `## [Unreleased]` -> **Changed** (the KS-36 entry) |
| 5.6 | **C6's commit message contains one wrong sentence**: it says "the plain scan-code mapping of the OS reads 0x4B as Numpad 4"; the developer's own probe shows the opposite. The correction is in `impl.md` section 6; no file in the tree repeats the sentence. | `git show -s --format=%B cf749c9` (the sentence is in the "Declared deviation" paragraph); `logs/c9-reverse-probe.log`; `probe-reverse.ps1`. See section 6.4 below - the probe's own mode legend is also wrong. |
| 5.7 | **The measured scan codes of C6** (layout `00000419`, hkl `0x04190419`, Windows 10.0.26300): no `0xE0` prefix on Insert, Home, PgUp, Delete, End, PgDn and the four arrows; `0x54` for Print Screen; `0xE11D` for Pause (low byte `0x1D`). The keys that keep the documented prefix: LWin `0xE05B`, RCtrl `0xE01D`, RAlt `0xE038`, RWin `0xE05C`, Apps `0xE05D`, Divide `0xE035` and the seven media keys. FU-I5 is opened. | `logs/c6-scan-probe.log` (39 keys, `VSC_EX` / `VSC` / `VSC_EX(hkl)`); `logs/c6-mask-probe.log` (vk `0xE8` -> 0 in both modes); `impl.md` section 6; the expectations in `src/platform/input.rs:697-825` |
| 5.8 | **The C9 permalink record.** 165 links at `f4c1fb6` on the ten edited pages; 148 at `8178926` after C9; 0 left at `f4c1fb6` on those pages; of the 148, **25 carry a range identical** to the one they had and **123 were re-derived** from the file at `8178926`; **13 became the plain path** `src/platform/input.rs`; 7 became 6 permalinks into the new module; **3 were dropped** in a rewritten sentence; **0 out-of-range** ranges. The 19 links on pages the lane does not edit are untouched. | `impl.md` sections 8.1-8.4; the scripts `count-permalinks.ps1`, `ranges-compare.ps1`, `verify-repin.ps1`, `reconcile-final2.ps1`, `plain-paths.ps1`, `label-check.ps1`; the TSV `logs/c9-repin-verify.tsv`. `impl.md` 8.4 says explicitly that the flag column of that TSV is a heuristic that says nothing about the links, and that the re-derived ranges were **not** read against the sentences that cite them (only the ones whose shape changed were) |

## 6. The question a reviewer must not skip

*The lane's claim is that every key record now carries its scan code and the right extended flag (KS-36). On this
machine the table gives the navigation block and the arrows no `0xE0` prefix, so those records carry**no**
`KEYEVENTF_EXTENDEDKEY` at all. The developer's corrected probe says the OS's own reverse mapping reads `0x4B` as
`VK_LEFT`. Below is the evidence a reviewer needs to judge what Windows does with an injected `KEYBDINPUT` that has
both `wVk` and `wScan` set, with and without `KEYEVENTF_EXTENDEDKEY` - and therefore whether the lane's claim to fix
the builder half of KS-36 holds, or whether only the owner's manual check M4 can settle it. **This pack does not
answer the question; it assembles the evidence.***

### 6.1 What the lane sends (code)

`src/platform/input.rs:165-198` (`input_of`), the only record writer:

```
Stroke::Key { vk, up }  => wVk = vk
                         wScan = (raw & 0xFF) as u16,   raw = table.lookup(vk)
                         dwFlags = KEYEVENTF_EXTENDEDKEY when ((raw >> 8) & 0xFF) == 0xE0
                                   | KEYEVENTF_KEYUP when up
                         time = 0, dwExtraInfo = injected_sentinel()
```

**`KEYEVENTF_SCANCODE` is never set anywhere in `src`** (grep over `src` returns no occurrence of the token).
Microsoft's `KEYBDINPUT` page says of that flag: *"If specified, `wScan` identifies the key and `wVk` is ignored."*
So the lane's records are **not** scan-code records in the documented sense: they name the key by virtual key and
carry a scan code as a second field.

### 6.2 What the OS gave on this machine

From `logs/c6-scan-probe.log` (read-only `MapVirtualKeyW`, mode 4 = `MAPVK_VK_TO_VSC_EX`; the log also records mode 0
and mode 4 through `MapVirtualKeyExW` with the same hkl, and the values are identical before and after a message
queue existed - so the missing prefix is not an artefact of a missing queue):

| Key | Microsoft's scan table | Measured here | Flag the lane sends |
|---|---|---|---|
| VK_INSERT / HOME / PRIOR / DELETE / END / NEXT | `0xE052` `0xE047` `0xE049` `0xE053` `0xE04F` `0xE051` | `0x0052` `0x0047` `0x0049` `0x0053` `0x004F` `0x0051` | none |
| VK_LEFT / RIGHT / UP / DOWN | `0xE04B` `0xE04D` `0xE048` `0xE050` | `0x004B` `0x004D` `0x0048` `0x0050` | none |
| VK_SNAPSHOT (Print Screen) | `0xE037 0x0054` | `0x0054` | none |
| VK_PAUSE | `0xE11D45 0xE046 0x0045` | `0xE11D` (low byte `0x1D`) | none |
| VK_LWIN / RWIN / RCONTROL / RMENU / APPS / DIVIDE | `0xE05B` `0xE05C` `0xE01D` `0xE038` `0xE05D` `0xE035` | same | **yes** |
| VK_NUMLOCK | `0x0045 0xE045` | `0x0045` | none |
| the seven media keys | `0xE022 0xE030 0xE02E 0xE020 0xE024 0xE010 0xE019` | same | **yes** |

**The scan code is not unique on this machine** (`logs/c9-reverse-probe.log`):

- `MapVirtualKeyW(VK_LEFT, 0)` = `0x004B` and `MapVirtualKeyW(VK_NUMPAD4, 0)` = `0x004B` - the *forward plain*
  mapping gives **the same code** for the left arrow and for numpad 4.
- `MapVirtualKeyW(0x004B, 1)` = `0x25` (`VK_LEFT`); `(0xE04B, 1)` = `0x25`; `(0x004B, 3)` = `0x25`; `(0x004B, 5)` = `0x00`.
- `MapVirtualKeyW(0x001D, 1)` = `0xA3` (`VK_RCONTROL`), `(0xE01D, 1)` = `0x11` (`VK_CONTROL`).
- `MapVirtualKeyW(VK_NUMPAD4, 2)` = `0x34` ('4') while `MapVirtualKeyW(VK_LEFT, 2)` = `0x4B` ('K').

**Caveat on the probe's own legend.** `probe-reverse.ps1` prints
`0=VK_TO_VSC 1=VSC_TO_VK 2=VK_TO_CHAR 3=VSC_TO_CHAR 4=VK_TO_VSC_EX 5=VSC_TO_VK_EX`. Microsoft's `MapVirtualKeyW`
page gives **0 `MAPVK_VK_TO_VSC`, 1 `MAPVK_VSC_TO_VK`, 2 `MAPVK_VK_TO_CHAR`, 3 `MAPVK_VSC_TO_VK_EX`,
4 `MAPVK_VK_TO_VSC_EX`** - there is no documented mode 5, and mode 5 is what returns `0x00` in the log. The legend
mislabels mode 3 and uses an undefined mode 5. The recorded values for modes 1 and 3 are equal everywhere, which is
what the two documented scan-code-to-key modes would produce. Re-derive the constants before quoting the probe.

### 6.3 What Microsoft documents (fetched for this pack)

- [`KEYBDINPUT`](https://learn.microsoft.com/en-us/windows/win32/api/winuser/ns-winuser-keybdinput):
  `wVk` - *"A virtual-key code. The code must be a value in the range 1 to 254."*; `wScan` - *"A hardware scan code
  for the key."*; `KEYEVENTF_EXTENDEDKEY` (0x0001) - *"If specified, the `wScan` scan code consists of a sequence of
  two bytes, where the first byte has a value of 0xE0."*; `KEYEVENTF_SCANCODE` (0x0008) - *"If specified, `wScan`
  identifies the key and `wVk` is ignored."*; Remarks - *"Set the `KEYEVENTF_SCANCODE` flag to define keyboard input in
  terms of the scan code... You can also pass the `KEYEVENTF_EXTENDEDKEY` flag if the scan code is an extended key. The
  virtual key value of a key can change depending on the current keyboard layout or what other keys were pressed, but
  the scan code will always be the same."*
- [`About Keyboard Input`](https://learn.microsoft.com/en-us/windows/win32/inputdev/about-keyboard-input):
  *"`BOOL isExtendedKey = (keyFlags & KF_EXTENDED) == KF_EXTENDED; // extended-key flag, 1 if scancode has 0xE0
  prefix`"*, `scanCode = MAKEWORD(scanCode, 0xE0)`; the scan-code table gives LeftArrow `0xE04B`, UpArrow `0xE048`,
  RightArrow `0xE04D`, DownArrow `0xE050`, Insert `0xE052`, Home `0xE047`, PageUp `0xE049`, Delete `0xE053`, End `0xE04F`,
  PageDown `0xE051`, PrintScreen `0xE037 0x0054`, Pause `0xE11D45 0xE046 0x0045`, NumLock `0x0045 0xE045`,
  Forward Slash `0xE035`, numpad ENTER `0xE01C`, RightControl `0xE01D`, RightAlt `0xE038`, Left GUI `0xE05B`,
  Right GUI `0xE05C`, Application `0xE05D`.
- [`MapVirtualKeyW`](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-mapvirtualkeyw): the mode
  table above and, for `MAPVK_VK_TO_VSC_EX`, *"If the scan code is an extended scan code, the high byte of the
  returned value will contain either 0xe0 or 0xe1... If there is no translation, the function returns 0."*

**What these pages do not say**: what a target application receives when a `KEYBDINPUT` carries **both** `wVk` and
`wScan` and **no** `KEYEVENTF_SCANCODE` - whether the application sees the scan code in the message's `lParam` scan-code
field and with which extended-key flag, and what it makes of a scan code of `0x4B` with no `0xE0` prefix. The pages
document each flag separately; they do not document the combination the lane uses.

### 6.4 The claim under review

- **KS-36's finding text** (`book/src/audit.md:678-683`): *"All three virtual-key `SendInput` builders send `wScan: 0`
  and never set `KEYEVENTF_EXTENDEDKEY`, including for arrows, Home, End, Page Up, Page Down, Insert, Delete, right
  Ctrl, right Alt, NumLock and media keys. Programs that read scan codes, such as RDP and VM clients or raw-input games,
  get no scan code or treat the key as its numpad or left-hand twin: `PressKey("Up")` sent into an RDP window can
  arrive as numpad 8 with NumLock on, and `PressKey("RAlt")` behaves as left Alt, not AltGr."*
- **The status line the lane wrote** (`book/src/audit.md:680`, and the same wording in
  `book/src/config/known-issues.md:82` - rule K1-M12 requires the two to agree): *"**Partly fixed** (roadmap item 3.1):
  every synthesized key press carries its scan code and the extended-key flag; the app-level half - RDP, VM, games,
  AltGr - is not verified."*
- **Known-issue row 38's title** (unchanged by the lane) still reads: *"Not verified: programs that read scan codes may
  take synthesized key presses for other keys (right Ctrl/Alt for left, arrows for numeric keypad keys) **where the OS
  gives the key no `0xE0` prefix**"* - the premise of row 38 is exactly what this machine does.
- **The CHANGELOG entry** adds the clause that the scan code and the flag come from `MapVirtualKeyW` on the daemon's
  keyboard layout.

**The facts a reviewer must weigh** (each with its anchor):

1. The lane now writes a scan code into every virtual-key record, and the sentinel on every record
   (`src/platform/input.rs:165-198`): that part of KS-36's finding text is addressed - the old builders wrote
   `wScan: 0` (`book/src/audit.md:681`).
2. The extended flag is set **only** for the keys whose table value carries a `0xE0` byte above the low byte
   (`src/platform/input.rs:170-172`). On this machine that excludes the navigation block and the four arrows.
3. The lane does **not** set `KEYEVENTF_SCANCODE`, so by Microsoft's own wording the record names the key by virtual
   key (`wVk`); `wScan` is a second field whose meaning without the flag is not documented.
4. The scan code the lane writes for the arrows (`0x4B`, `0x48`, `0x4D`, `0x50`) is the same code the OS's own forward
   plain mapping gives for the numpad digits (`MapVirtualKeyW(VK_NUMPAD4, 0) = 0x004B`), while the OS's own reverse
   mapping resolves `0x4B` to `VK_LEFT`. Nothing in the tree or in Microsoft's pages says which one a target
   application sees, and the lane's status wording ("carries its scan code and the extended-key flag") is stronger
   than what the measured table gives for the ten navigation keys.
5. **Only a live check settles the application-level half.** M4 (`impl.md` section 10): `PressKey("Up")` in an RDP
   or Hyper-V window with NumLock on must move the cursor up, and `PressKey("RAlt")` must act as AltGr on a
   `KLLF_ALTGR` layout. M7 covers Pause (expected `wScan = 0x1D` on this machine, not `0x45`), M8 the layout residual.
   None was run by any agent.

**What a reviewer may still do without injection**: read `KEYBDINPUT`'s documented semantics against the record the lane
builds; check that the flag the lane sets is the one Microsoft defines; check that both the measured and the documented
table are stated in the book (they are: `impl.md` section 6, `src/platform/input.rs:697-825`); and check that the
status wording matches what the lane sends for the ten navigation keys.

## 7. What is out of scope for this lane

### 7.1 The held-modifier half

`p3-3.1-held-modifiers` owns: the held set, the release and the restore, the restore guard, `PressKey("Ctrl+S")`,
known issues 30/35/66/68/75 and the per-press mask. The roadmap line it owns is
`book/src/roadmap.md:717` ("`(Left, [LAlt])` builds LAlt up, Left down (extended), Left up (extended), LAlt down, E8
down, E8 up"). This lane delivers the other half of that decision - `[E8 down, E8 up, Left down, Left up]` in one
batch (`src/hook/keyboard_hook_callback.rs:1070`) - and nothing about the held modifiers.

### 7.2 The declared follow-ups (not implemented here)

From `impl.md` section 11 (the cut's section 11 is the source; the lane asks the orchestrator to add them to
`phase-3/follow-ups.md`):

| Id | What | Owner |
|---|---|---|
| FU-I1 | repair a short hook-thread batch: after a count below the batch length, send the key-ups of the strokes that were not inserted | `p3-3.1-held-modifiers` if it touches the hook path's input, otherwise the next lane that does |
| FU-I2 | a per-layout scan table through `MapVirtualKeyEx` plus a layout-change signal | a later lane |
| FU-I3 | `PressKey("Pause")`: one `KEYBDINPUT` cannot carry the documented triple | the lane that adds the raw stroke (FU-I4), or the owner through M7 |
| FU-I4 | the raw stroke for feature 5 | the feature 5 lane |
| FU-I5 | **opened by this lane**: a measured scan code differs from Microsoft's table in a way that changes what the lane sends (no extended flag on ten navigation keys, `0x54` for Print Screen, `0xE11D` for Pause) | the lane that next touches the table, or the owner through M7 and M8 |
| FU-W1 | `src/logging/writer.rs:228-241` still describes the old warning rule | its own lane; the file was not touched |
| FU-B1 | the book pages this lane does not edit | the Phase 3 book sync |

### 7.3 The pages the lane does not edit (the Phase 3 book sync)

`impl.md` section 9 hands over:

- `book/src/overview.md:6`, `:14-16`, `:21`; `book/src/roadmap.md:709-719` (item 3.1's What, Files, Acceptance and
  Status - which part 1 does not finish), `:1002` (the Phase 1 follow-up the order test closes) and `:1003` (the mask
  follow-up, closed as by design).
- **The 12 permalinks at `f4c1fb6` whose lines this lane moves**: `book/src/overview.md` 7 (`windows_actions.rs` 2 at
  `:21`; `sequence.rs` at `:22`; `keyboard_hook_callback.rs` at `:16`; `main_thread.rs` at `:26`; `logging/mod.rs` at
  `:29`; `watchdog/mod.rs` at `:17`), `book/src/roadmap.md` 3 (`keyboard_hook_callback.rs` at `:1044` and `:1045`;
  `bench.rs` at `:610`), `book/src/config/README.md` 1 (`README.md` at `:5`), `book/src/config/triggers-conditions.md` 1
  (`README.md` at `:132`). The other 7 links on those pages point into `src/config/default_config.ron`, whose line
  numbers do not move; they need nothing.

### 7.4 The pre-existing stale permalinks

`book/src/audit.md` carries its own links at `7cb3521`, `20af28d` and `6d67816` - citations into immutable commits.
CLAUDE.md allows only the **status lines** of the audit to change, so the lane touched exactly one line of that page
(`book/src/audit.md:680`). The rest of the audit's links were left as they are, including any that point at lines the
lane moved: **pre-existing drift, not a defect of this lane**, and not in its hand-off list.

One C9 decision worth the reviewer's eye: `book/src/config/known-issues.md:10` (the **Open** bullet) was re-pinned
although D15 listed only `:6` and `:8` for that page (`impl.md` section 7, item 9).

## 8. Tester section

### 8.1 The gate commands

```powershell
cargo fmt --check
cargo check --all-targets --locked
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
mdbook build book -d <orch>/p3-3.1-input-module/book
```

The bench (counted apart, never a pass) uses the command of `src/bench.rs:10`:

```powershell
$env:KS_BENCH_OUT='<file>'; $env:KS_BENCH_LABEL='<label>'
cargo test --release --locked --lib bench::latency_bench -- --ignored --exact --test-threads=1
```

**Worktree rule** (`notes-from-lane-3.md` section 4): the tester works in git worktrees under the lane folder and
removes them; the shared checkout is read-only to the tester while the reviewer reads it.

### 8.2 The red-first replay

C3 is the **declared red commit**: the suite is red there by design (1 failed) and every other commit is green.
For the other commits, check out the commit's **parent**, bring the commit's test file(s) over, and expect the red below.

| Commit | Test to replay | Expected red |
|---|---|---|
| C2 | `scan::tests::fn_lines_and_production_lines_read_code_not_lines` | a compile error: `E0425` for `fn_lines` and `E0425` for `tests_start` |
| C4 | `platform::input::tests::the_input_module_is_the_only_injection_site` | the five-line report of today's counts (`impl.md` section 3) |
| C5 | `hook::keyboard_hook_callback::tests::carry_out_sends_the_mask_and_the_first_key_in_one_batch` | one batch of two strokes against the expected four (the cut predicted two batches of two) |
| C6 | `hook::main_thread::tests::every_key_record_carries_its_scan_code_and_the_extended_flag` | "the Left key-down's wScan is 0, expected 0x4B" |
| C7 | `data::sequence::tests::type_text_presses_enter_for_a_newline` | "stroke 2 is Unicode { unit: 10 }, expected Key { vk: VIRTUAL_KEY(13) }" |

C1 and C9 have no red (the bench is ignored; a docs commit has no test).

### 8.3 The mutation sweep for this lane's own rules

Method (the one lane 3 used, `p3-3.2-seq-chord-matching/mutate.ps1`): a worktree under the lane folder; each
mutation is a set of exact-text edits with a **unique** anchor (the script aborts when the anchor is not unique);
run `cargo test --locked --lib`; record the exit code and the failing test; `git checkout --` the touched files;
compare the SHA256 before and after; end with `git diff --exit-code` clean. Every mutation must be reverted and never
committed.

| # | Mutation to plant | Test that must fail |
|---|---|---|
| M1 | the sentinel missing on one record kind (drop `dwExtraInfo` in the Unicode arm, or in the mask arm, of `input_of`) | `every_record_of_every_batch_kind_carries_the_sentinel` (`:980`) and `a_unicode_stroke_is_the_unit_itself_with_no_extended_flag` (`:1006`) |
| M2 | the extended flag derived from the high byte on a Unicode stroke | `a_unicode_stroke_is_the_unit_itself_with_no_extended_flag` (`:1006`) and `text_strokes_keeps_a_private_use_unit_and_its_record_has_no_extended_flag` (`:931`). The developer proved this bite at HEAD (`impl.md` 4.3) |
| M3 | a press split across two batches when the batch is full (`push_press` adds only the key-down when one slot is left) | `a_full_batch_takes_no_press` (`:966`) and the overflow case of the callback tests (`keyboard_hook_callback.rs:1310-1355`) |
| M4 | the mask pushed after the first action in `carry_out` | `carry_out_sends_the_mask_and_the_first_key_in_one_batch` (`:1070`) and `carry_out_keeps_the_order_of_a_decision_with_a_posted_message` (`:1110`) |
| M5 | the batch not emptied, or the kind flags not cleared, on send | `a_short_batch_bumps_the_counter_of_each_kind_it_carried` (`:1318`, the two-batch case) |
| M6 | the short-count counter bumping twice | the same counter test (`:1318`) |
| M7 | the no-`log::` scan reads lines again (`src/logging/mod.rs:376-...`) | `scan::tests::fn_lines_and_production_lines_read_code_not_lines` - the shared `fn_lines` panics with "no complete function `fn first(` before the tests module" |
| M8 | the gesture-path scan reads lines again (`src/hook/keyboard_hook_callback.rs:1896`) | the same shared-helper panic |
| M9 | the `system_function` scan reads lines again | the same shared-helper panic |
| M10 | the watchdog's scans read lines again (`src/hook/watchdog/mod.rs:2821`, `:2882`, `:2918`) | the same shared-helper panic, or the range checks stop matching |

Plus, as a regression check, the **five item-1.1 leak forms** of `p3-3.2-seq-chord-matching/mutate.ps1` (L1 to L5),
with the expected tests the script names:

| Mutation | Expected failing test |
|---|---|
| L1 the repeat flag reaches the deferred Tap arm | `deferred_sequence_and_chord_bindings_never_fire_on_auto_repeat` |
| L2 the repeat flag reaches the deferred Hold arm | `held_hold_binding_with_repeating_action_fires_once_across_many_repeats` |
| L3 the repeat flag reaches the deferred DoubleTap arm | `deferred_sequence_and_chord_bindings_never_fire_on_auto_repeat` |
| L4 the repeat flag reaches the sequence arm | `a_repeat_of_a_sequence_step_does_not_count_as_the_next_step` |
| L5 the repeat flag reaches the chord arm | `repeats_of_both_chord_keys_do_not_complete_the_chord_again` |

### 8.4 The bench rules (cut D16)

| Item | Rule |
|---|---|
| P | `master` + C1 `1130882` (a worktree at that commit; the only product difference from `master` is `carry_out`'s visibility) |
| H | `d38260a` (the lane HEAD) |
| The gate | **`H R22 p50 <= P R22 p50 + H R21 p50`**, the median of three runs' p50s on each tree |
| R21 | evidence: the build half of `send_counted` for the masked `PressKey(Left)` batch, no `SendInput`. HEAD only - the parent has no builder |
| R21v | the probe: one `MapVirtualKeyW(VK_LEFT, MAPVK_VK_TO_VSC_EX)` call, the call the table replaces. **No gate** |
| R1-R18 | their own rules, unchanged: R1-R3 `p50 <= 1.25 x parent + 100 ns`; R4 `p50 <= 1.25 x parent + 0.5 us` and `p99 <= 1.5 x parent + 2 us` (`docs/ks-orch/p2-2.2-timers/cut.md:194`); R9-R13 (`docs/ks-orch/p2-2.3-control-window/cut.md:405-414`); R14 `p50 <= R14c p50 + 300 ns`, R15 and R16 evidence (`docs/ks-orch/p2-2.4-watchdog/cut.md`); R16-R18 (`docs/ks-orch/p2-2.5-latency-trim/cut.md:842-854`) |
| The R19 family | `p99 <= 100 us` on H (the median of three runs' p99); the p50 is compared with the lane's own parent by D10's R4 rule. R19e, R17f and R17p are evidence |
| R27, R27l | evidence |
| R28 | its own declared bound (`p50 <= R27 p50 + 1.0 us` and `p50 <= 20 us`, `src/bench.rs:126-128`) - gated by it |
| Counting | parent and HEAD, **three runs each**, counted apart and **never a pass** |
| The asymmetry to report | on the parent `carry_out` pushes the fast action into a thread-local `Vec` that the drain empties, so a parent sample holds one small allocation; on HEAD the ring write is a fixed-array store. The gate is therefore conservative in HEAD's favour. The tester reports both numbers with it |
| The saving that cannot be measured | one `SendInput` instead of two for a masked decision - the bench injects nothing, so it is stated as a saving without a number |

The developer's probe (not the official measurement) is in `bench-dev-probe.md`: P R22 p50 0.100 us, H R22 p50 0.000 us,
H R21 p50 0.000 us - the bound is met in the probe; the verdict is the tester's.

### 8.5 The 12 ignored tests - manual checks, never run

No agent runs any of these. They are listed here so that nobody counts them as passes.

| Test | Where |
|---|---|
| `platform::input::tests::the_menu_mask_key_is_inserted_into_the_input_stream` - **M1, moved by this lane**: run it by hand with `--ignored` while Notepad has focus (2 of 2 records, nothing typed, no menu opens) | `src/platform/input.rs:1168` |
| `platform::desktop::tests::input_is_on_this_desktop_while_a_human_uses_it` | `src/platform/desktop.rs:58` |
| `platform::focus::tests::a_save_as_dialog_reads_as_a_dialog_with_a_focused_control` | `src/platform/focus.rs:186` |
| `platform::foreground::tests::the_foreground_cache_names_the_focused_notepad` | `src/platform/foreground.rs:488` |
| `core::executor::tests::the_win32_runner_opens_a_url` and `..._types_a_text` | `src/core/executor/mod.rs:2124`, `:2139` |
| `hook::ipc_server::tests::hold_the_daemon_pipe_name_for_a_manual_start` | `src/hook/ipc_server.rs:410` |
| `system::registry::tests::live_registry_with_the_language_hotkey_not_assigned_has_no_combination` | `src/system/registry.rs:479` |
| the three `engine::scenarios::manual_checks` (ScrollLock+Ctrl+S, ScrollLock+x, ScrollLock+Ctrl+Shift+S) | `src/engine/scenarios.rs:6706`, `:6712`, `:6718` |
| `bench::latency_bench` | `src/bench.rs:1879` |

Plus the owner's manual checks M1-M8 of `impl.md` section 10, of which **M4 is the one that matters for KS-36**:
`PressKey("Up")` in an RDP or Hyper-V window with NumLock on must move the cursor up, and `PressKey("RAlt")` must
act as AltGr on a `KLLF_ALTGR` layout.

## 9. Reviewer focus list, ordered by risk

| # | What to look at | Anchor |
|---|---|---|
| 1 | **The three `unsafe` blocks.** The third builds a slice over a `MaybeUninit` prefix: check that `fill_records` is the only writer, `len <= BATCH_CAPACITY` always holds, `INPUT` has no drop glue, and nothing reads past the prefix. | `src/platform/input.rs:133`, `:215`, `:245` (SAFETY at `:130-132`, `:211-214`, `:241-244`) |
| 2 | **The 16-stroke capacity and the "no split press" rule.** `push_press` must return `false` and add nothing when the batch is full. `push_mask` writes two slots with **no capacity check of its own** - it relies on the caller using it on an empty batch, which the code does not enforce. | `src/platform/input.rs:76-85`, `:87-98`; `src/hook/keyboard_hook_callback.rs:332`, `:341-343`; overflow test `input.rs:966` |
| 3 | **The mask batching order and what ends a batch**: mask first, then the actions; a non-input fast action, a slow action, a full batch and the end of `fire` end a batch. | `src/hook/keyboard_hook_callback.rs:313-370`; pins `:1070`, `:1110`, `:1170` |
| 4 | **The recorder seam.** The ring holds 8 entries and counts the drops; `truncated` is always `false` for `send_counted` and `strokes.len() > BATCH_CAPACITY` for `send_strokes`; `len` is the true count. A long `Text` must be one entry with `len == 4000`. | `src/platform/input.rs:413-431`, `:433`, `:437-479`, `:481-490`, `:491-537` |
| 5 | **The counters**: a short count bumps each kind the batch held **once**; a send empties the batch and clears both flags. | `src/platform/input.rs:265-275`, `:100-104`; `src/logging/counters.rs:28-32`, `:137-138`; test `src/hook/keyboard_hook_callback.rs:1318` |
| 6 | **The scans and FU-S1's three migrations.** The shared `tests_start`/`fn_lines` read code, not lines and panic loudly on a rename; the no-`log::` scan takes the whole non-test part of the new module. | `src/scan.rs:261`, `:273`, `:296`, `:118`; `src/logging/mod.rs:383`; `src/hook/watchdog/mod.rs:2821`, `:2882`, `:2918`; gesture-path scan `src/hook/keyboard_hook_callback.rs:1896` |
| 7 | **The deleted pin and its replacement.** The old pin counted `SendInput(`, `KEYBDINPUT {` and `injected_sentinel()` per file; the replacement is the C3 scan plus the module's record tests. Confirm that no token can hide in a comment or a string. | the pin is gone from `src/data/sequence.rs`; `src/platform/input.rs:558-620`; the record tests `:980`, `:1006`, `:1025` |
| 8 | **The paste path.** `press_combo` and `release_unreleased` stay in `src/data/sequence.rs`; the `Desk` signatures must not change; `ComboSent` became `pub` because `Desk::press` is a pub trait method. | `src/data/sequence.rs:168`, `:187`, `:25`; `src/core/executor/paste.rs:39-43`, `:165-167`, `:169-171`, `:21`, `:87`; `src/core/executor/testing.rs:28`; `src/data/paste.rs:17`; `src/platform/input.rs:346` |
| 9 | **The `pub(crate)` widening of `carry_out` in C1**: one word on one line, so that `crate::bench` can time it. Check that it is C1's only product change. | `src/hook/keyboard_hook_callback.rs:313`; `git show 1130882 -- src/hook/keyboard_hook_callback.rs` |
| 10 | **The C9 permalink record and the prose edits**: the 165 -> 148 reconciliation, the 13 plain paths, the 3 dropped links, the 25 identical and 123 re-derived ranges, the 12 links handed to the book sync, the one status line of `audit.md`, rows 34 and 38 (row 34 links the **branch name**, which the merge step replaces). | `impl.md` sections 8-9; `book/src/config/known-issues.md:78`, `:82`, `:171`; `book/src/audit.md:680`; `book/src/config/errors.md:272`; `book/src/architecture.md:30` |
| 11 | **The deviations** of section 5. | `impl.md` sections 5-8 |
| 12 | **The question of section 6**: what Windows does with an injected `KEYBDINPUT` that has both `wVk` and `wScan`, with and without `KEYEVENTF_EXTENDEDKEY`. | section 6 |

**Three things this pack found that the lane's own record does not list** (all Minor, all for the reviewer to judge):

1. **An inverted assertion message.** `src/hook/main_thread.rs:1094-1097` asserts that the RCtrl record **carries** the
   extended flag (`!= 0`) but the failure message reads *"the RCtrl key-down carries no extended flag"*. RCtrl's
   measured value is `0xE01D`, so the assertion is right and the message is wrong. The same test asserts the Left
   arrow's flag against the table's rule (`:1063`, `:1078`), which on this machine is *no* flag.
2. **`push_mask` has no capacity guard** (item 2 above): its safety depends on a caller convention that the code does
   not enforce.
3. **The read-only table test now pins this machine's measured values** (`src/platform/input.rs:697-825`). A machine
   or CI image whose layout returns Microsoft's `0xE0`-prefixed values for the navigation block would fail the test.
   The cut's second-machine rule (`cut.md` D7, K3-M2) says such a difference is recorded and escalated to the
   orchestrator rather than corrected inside the lane - but no CI run of this branch exists yet, because only the
   merge step pushes.

## 10. File map of the delta (`git diff --stat master..HEAD`, 28 files)


Source (16 files): `src/platform/input.rs` (new, 1175 lines - the whole module), `src/platform/mod.rs`,
`src/core/windows_actions.rs`, `src/system/system_function.rs`, `src/data/sequence.rs`, `src/data/paste.rs`,
`src/core/executor/paste.rs`, `src/core/executor/testing.rs`, `src/hook/keyboard_hook_callback.rs`,
`src/hook/main_thread.rs`, `src/hook/watchdog/mod.rs`, `src/logging/mod.rs`, `src/logging/counters.rs`,
`src/engine/modifiers.rs`, `src/scan.rs`, `src/bench.rs`, `src/config/default_config.ron`.
Book and root (12 files): `CHANGELOG.md`, `README.md`, `book/src/{architecture,audit,build-and-run,gaps,glossary}.md`,
`book/src/config/{actions,errors,keys,known-issues}.md`. What each file changed is named in sections 2, 3, 4 and 9.

## Not covered by this pack

- **No cargo command was run.** The gate results (fmt 0, check 0, clippy 0, `cargo test --locked` 0 with 1097 passed /
  0 failed / 12 ignored plus 7 ipc tests, `mdbook build` 0) are the developer's record (`impl.md` section 13).
- **The bench numbers are the developer's probe** (`bench-dev-probe.md`), one run per bench commit; the official
  three-runs-on-P and three-runs-on-H measurement is the tester's.
- **The three critiques were read only in their headers** (Critical 0 / Important 6 / Minor 12; 0 / 2 / 4; 0 / 1 / 2;
  all CHANGES_REQUESTED) and through `rulings.md`; the full critique texts were not re-read.
- **The lane's logs were read only for the two probes** (`logs/c6-scan-probe.log`, `logs/c9-reverse-probe.log`, both
  UTF-16); the red-first and pin-bite logs are the developer's evidence and were not re-run here.
- **The book pages were read in part** (KS-36, known-issues rows 34/38/103, `errors.md:272`, `architecture.md:30`).
- **`phase-3/scope/3.1-input.md` and `phase-3/plan_draft.md` were not read**; the scope's A1-A10 are quoted through
  `cut.md` section 8.
- **What Windows does with the injected record is not settled here** - no injection was performed and none is
  allowed. Section 6 assembles the evidence and stops.
- The `windows` 0.62 item kinds of `KEYEVENTF_EXTENDEDKEY` and `MAPVK_VK_TO_VSC_EX` were not checked against the
  crate source; the tree compiles with them, which is the proof the cut asked for.
