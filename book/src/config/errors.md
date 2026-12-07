# Error messages

A config that does not load produces one of four kinds of error: the file is missing, it cannot be read, it is not valid RON for the schema, or a binding in it is invalid. At startup each is fatal; on hot reload the previous bindings stay live. Facts describe commit `4f90245`, the merge of roadmap item 3.1 and the last change of the program's behaviour on `master` after the merge of roadmap item 3.2; the code links into the files this lane changed are permalinks to `6381f59`, where the production code is byte-identical to the merge, and every message on this page was produced by the validator, which runs the real loader ([How the audit was done](../methodology.md#validation-harness)), unless the row says otherwise.

<a id="s18"></a>
## 18. Error messages

<a id="s18-1"></a>
### 18.1 Four kinds of error and where they appear

| Kind | Format | When |
|---|---|---|
| File missing | `config file <path> does not exist` | the file, or a folder on its path, does not exist: a command-line path at startup, or any path at a reload ([src/config/loader.rs:184-197](https://github.com/bluesteelll/key-switch-rs/blob/f4c1fb6/src/config/loader.rs#L184-L197)) |
| File read error | `config I/O error (<path>): <OS message>` | the file cannot be read, or the template cannot be written |
| RON parse error | `config parse error (<path>): <line>:<column>: <message>` | RON syntax or the schema is violated, including an unknown field; parsing stops at the **first** error |
| Binding validation errors | `config has <K> invalid binding(s):` followed by one line `  - binding #<N> [<label>]: <message>` per error | the RON is valid, but bindings are semantically invalid; errors are collected across **all** bindings |

If a file has both a parse error and validation errors, only the parse error is printed. Any error rejects the whole file.

**At startup** the error is fatal ([src/main.rs:47-62](https://github.com/bluesteelll/key-switch-rs/blob/f4c1fb6/src/main.rs#L47-L62)):
```text
[FATAL] config has 3 invalid binding(s):
  - binding #1 [Ctrl+Foo]: unknown key "Foo" in combo "Ctrl+Foo"
  - binding #2 [<unset>]: binding has none of `keys` / `sequence` / `chord` set — must specify exactly one
  - binding #3 [F14]: PressKey: unknown key "Baz"

Press Enter to exit...
```
The log drops the line break at the end of the validation-error text, and one empty line is printed before `Press Enter to exit...`, so every kind of error has one blank line here. The `[FATAL]` record also goes into `daemon.log` ([Log file](../build-and-run.md#log-file)), where each of its lines starts with the timestamp and `[FATAL]`.

**On hot reload** the same text is logged below `[ERROR] config reload failed:`, followed by `[INFO] keeping previous bindings live` with no blank line between them, and the previous bindings keep working ([src/hook/config_watcher.rs:193-197](https://github.com/bluesteelll/key-switch-rs/blob/f4c1fb6/src/hook/config_watcher.rs#L193-L197)). In `daemon.log` every line of the error starts with the timestamp and `[ERROR]`:
```text
2026-10-16T09:52:30.518Z [ERROR] config reload failed:
2026-10-16T09:52:30.518Z [ERROR] config has 1 invalid binding(s):
2026-10-16T09:52:30.518Z [ERROR]   - binding #0 [F13]: PressKey: unknown key "Foo"
2026-10-16T09:52:30.518Z [INFO] keeping previous bindings live
```

<a id="s18-2"></a>
### 18.2 File missing and file read errors

| Cause | Message |
|---|---|
| A path given on the command line does not exist, or a folder on it does not | `config file <path> does not exist`; nothing is created ([§2.2](structure.md#s2-2)) |
| `config.ron` was deleted or renamed while the daemon runs | `config file <path> does not exist` after `[ERROR] config reload failed:`; the previous bindings stay live |

`config I/O error (<path>): <message>`. The message text comes from Windows and may depend on the system language; the English wordings are shown below.

| Cause | Message |
|---|---|
| The file is not UTF-8: UTF-16, or cp1251 with non-ASCII bytes | `stream did not contain valid UTF-8` |
| The path points to a folder, or access is denied | `Access is denied. (os error 5)` |
| The file is locked by another process (on reload) | `… (os error 32)`; there is no retry ([§2.3](structure.md#s2-3)) |
| `<exe folder>\config.ron` does not exist and its folder could not be created | `config I/O error (<folder>): …` |
| `<exe folder>\config.ron` does not exist and the template could not be written | `config I/O error (<path>): …` |
| Default path: the path to the exe could not be determined | `config I/O error (<current_exe>): …` |
| Default path: the path to the exe has no parent folder | `config error: executable path … has no parent directory` |
| A command-line path that cannot be made absolute | `config error: config path … cannot be used: …` ([src/config/loader.rs:127-136](https://github.com/bluesteelll/key-switch-rs/blob/f4c1fb6/src/config/loader.rs#L127-L136)) |

The rows about locks, folders, the exe path and paths that cannot be made absolute come from reading the code; the validator cannot produce them.

<a id="s18-3"></a>
### 18.3 RON parse errors

Lines and columns are numbered from 1, and the column is counted in characters (a Cyrillic letter is 1 character). The position marks the place where parsing stopped: for a missing field, the closing `)` of the struct; for an unknown field, the character right after its name; for an invalid escape, the position right after it; for an unclosed quote, the start of the string (the first character after the opening `"`).

| Cause | Message |
|---|---|
| An unknown or misspelled field, at any level | `` Unexpected field named `tigger` in `RawBinding`, expected one of `keys`, … `` (likewise `RawConfig`, `SequenceSpec`, `ChordSpec`, `Launch`, `PostMessage`); the message lists the valid names ([§5.3](structure.md#s5-3)) |
| A missing comma between elements or fields; `;` instead of `,`; parentheses on a variant without data (`DoNothing()`); `Immediate(0)` | `Expected comma` |
| An unclosed bracket (usually) | `Expected comma` or `` Expected opening `(` for struct `RawBinding` `` ([§3.3](ron-syntax.md#s3-3)) |
| The file ends right after `(` or after a dangling comma in a list of steps | `Unexpected end of RON` |
| An extra comma in the bindings list (`[ , ]`, `),,`) | `` Expected opening `(` for struct `RawBinding` `` |
| Text after the root `)`, an extra `)`, an `#![…]` attribute at the end of the file | `Non-whitespace trailing characters` |
| An unclosed quote (with no further `"` in the file) | `Expected end of string` |
| An unclosed block comment | `Unclosed block comment` |
| `#` at the start of the file | ``Expected an `#![enable(...)]` attribute`` |
| An unknown extension in `#![enable(…)]` | `` No RON extension named `foo` `` |
| `#![enable(explicit_struct_names)]` without the struct name | ``Expected the explicit struct name `RawConfig`, but none was found`` |
| A no-break space U+00A0 between tokens | `Expected identifier` (or another message, depending on where it is) |
| An empty file, a file with only comments, `{…}` instead of `(…)` | `` Expected opening `(` for struct `RawConfig` `` |
| No outer parentheses | `` Expected struct `RawConfig` but found `bindings` `` |
| A foreign struct name | `` Expected struct `RawConfig` but found `Config` `` (likewise `RawBinding`, `SequenceSpec`, `ChordSpec`) |
| `sequence`/`chord` written as a list | `` Expected opening `(` for struct `SequenceSpec` `` |
| A required field is missing | `` Unexpected missing field named `action` in `RawBinding` `` (likewise `bindings` in `RawConfig`, `steps` in `SequenceSpec`, `keys` in `ChordSpec`, `exe` in `Launch`, `msg` in `PostMessage`) |
| A field is repeated | `` Unexpected duplicate field named `keys` in `RawBinding` `` |
| `Paste` with an unknown, missing or repeated field ([§13.11](actions.md#s13-11)) | ``Unexpected field named `delay` in `Paste`, expected one of `text`, `keys`, or `restore_delay` instead``; ``Unexpected missing field named `text` in `Paste` ``; ``Unexpected duplicate field named `keys` in `Paste` `` (the same in a macro step) |
| `Paste` with neither a string nor named fields: `Paste()`, `Paste(42)`, `Paste("a", "b")`, an identifier | `Expected a string, or (text: "...", keys: "...", restore_delay: ...) but found a unit value instead` (``... the unsigned integer `42` instead``, `... a sequence instead`); the message never quotes a string |
| `Some(…)` or `None` in a `Paste` field (`keys: Some("Shift+Insert")`), a number in `text` or `keys` | `Expected string` (`restore_delay: "800"`: `Expected integer`) |
| `Some(…)` around the struct of `sequence` or `chord` (`sequence: Some((steps: ["F15", "F15"]))`) | `Expected identifier`, since branch `feat/clipboard-paste` ([§3.6](ron-syntax.md#s3-6)); write `sequence: (steps: […])` |
| An unknown variant, or a case mistake | `` Unexpected variant named `SwitchLang` in enum `RawAction`, expected one of `SwitchLanguage`, … `` (likewise `RawTrigger`, `RawCondition`, `RawStep`, `MediaKeyRef`, `RawWindowKind`) |
| `Some(…)`/`None` in a field that is not an `Option` | `Expected boolean`, `Expected integer`, `` Expected opening `[` ``, ``Unexpected variant named `None` …``, ``Unexpected variant named `Some` …`` ([§3.6](ron-syntax.md#s3-6)) |
| A `block_original_combo` value other than `true`, `false` or `MaskOnly` (`Maskonly`, `yes`, `Some(true)`) | ``Unexpected variant named `Maskonly` in enum `RawBlockOriginalCombo`, expected one of `true`, `false`, or `MaskOnly` instead`` ([§15](matching.md#s15)) |
| A variant that takes an argument written without parentheses; `Launch { … }` | `` Expected opening `(` `` |
| An extra argument (`PressKey("A", "B")`, `Not(a, b)`) | `` Expected closing `)` `` |
| A list instead of a single value, or the reverse (`And(x)`, `args: "x"`, `Sequence(Text("x"))`, `bindings: (…)`) | `` Expected opening `[` `` |
| A string instead of an identifier (`action: "SwitchLanguage"`, `Media("PlayPause")`, `when: "x"`); a positional argument to a variant with fields (`Launch("x")`); `Media()`, `Window()`, `Not([…])` | `Expected identifier` |
| Not a string where a string is required (`Text(123)`, `'a'`, `b"…"`, `keys: [F13]`, `PressKey()`) | `Expected string` |
| Not a number where a number is required (`"500"`, `Tap()`, `Tap(.5)`, `Tap(NaN)`, `Tap(0x)`) | `Expected integer` |
| Not `true`/`false` in a `true`/`false` field | `Expected boolean` |
| A negative number in an unsigned field (except `-0`); a value outside the type's range; a value that does not fit the suffix type (`Tap(300u8)`, `msg: 300u8`) | `Integer is out of bounds` |
| A fractional number as a positional argument (`Tap(50.0)`, `Tap(5.)`); `Tap(200usize)`, `Tap(1_000u128)`; `Tap(0X10)` | `` Expected closing `)` `` |
| A fractional number in a named field (`window_ms: 50.0`); `window_ms: 0X10`; `msg: 16usize` | `Expected comma` |
| Exponential notation (`Hold(1e3)`, `window_ms: 1e3`) | `Invalid digit 'e' for base 10 integers` |
| An `f32`/`f64` suffix | `Invalid digit 'f' for base 10 integers` |
| A suffix that does not match the field type (`Tap(200u16)`, `Tap(200i32)`, `lparam: -5i8`) | `Expected an 64-bit unsigned integer but found 200u16 instead` / `Expected an 64-bit signed integer but found -5i8 instead` (the message quotes the literal as written) |
| A leading underscore (`_200`, `0x_10`) | `Unexpected leading underscore in a number` |
| An invalid `msg` in `PostMessage` (negative, fractional, larger than `u32`, a name without quotes, `'W'`, `true`, `Some(16)`, `(16)`, `[16]`) | `data did not match any variant of untagged enum MessageRef` |
| An invalid `\` escape | `Unknown escape character` |
| `\u0041` without braces | `Missing { in Unicode escape` |
| `\u{}` / `\u{1234567}` | `Expected 1-6 digits, got 0 digits in Unicode escape` / `No } at the end of Unicode escape` |
| `\u{D83D}`, `\u{110000}` | `Not a valid Unicode-escaped character` |
| `\x80`, `\xFF` (the bytes do not form UTF-8) | `Not a valid byte-escaped Unicode character` |
| `\x4` (one digit) | `Non-hex digit found` |
| Nesting too deep (61 `Not(`, 31 `And([`) | ``Exceeded recursion limit, try increasing `ron::Options::recursion_limit` and using `serde_stacker` to protect against a stack overflow`` |

A UTF-8 byte-order mark at the start of the file is no longer an error ([KS-24](../audit.md#ks-24), fixed in `1dfd80a`). Most rows of this table were produced by the audit's validator at `7cb3521`. The parser has not changed since (`ron` 0.10.1, the same `Cargo.lock` entry), and the rows about unknown, missing and repeated fields were checked again at `1dfd80a`.

<a id="s18-4"></a>
### 18.4 Internal type names in messages

| Name in the message | What it is in the file |
|---|---|
| `RawConfig` | the root struct |
| `RawBinding` | an element of the `bindings` list |
| `SequenceSpec` | the value of `sequence: (…)` |
| `ChordSpec` | the value of `chord: (…)` |
| `RawAction` | the value of `action` |
| `RawTrigger` | the value of `trigger` |
| `RawCondition` | the value of `when` |
| `RawBlockOriginalCombo` | the value of `block_original_combo` |
| `RawStep` | a step inside `Sequence([…])` |
| `MediaKeyRef` | the argument of `Media(…)` |
| `RawWindowKind` | the argument of `Window(…)` |
| `MessageRef` | the value of `msg` in `PostMessage` |
| `Launch`, `PostMessage` | the fields of these actions |
| `Paste` | the fields of `Paste(text: …, keys: …, restore_delay: …)`, the action or the step |

<a id="s18-5"></a>
### 18.5 Binding validation errors

Code: [src/config/loader.rs:272-284](https://github.com/bluesteelll/key-switch-rs/blob/f4c1fb6/src/config/loader.rs#L272-L284), [src/config/loader.rs:466-649](https://github.com/bluesteelll/key-switch-rs/blob/f4c1fb6/src/config/loader.rs#L466-L649), [src/config/loader.rs:667-774](https://github.com/bluesteelll/key-switch-rs/blob/f4c1fb6/src/config/loader.rs#L667-L774).

```text
config has <K> invalid binding(s):
  - binding #<N> [<label>]: <message>
```
- **All** bindings are checked, and the errors are collected into one list. For each binding only the **first** error is printed, in this order: the kind (`keys`/`sequence`/`chord`, including the step count, the chord keys and the `max_gap_ms` or `window_ms` range), the action, the trigger and its range, a deferred trigger on `sequence`/`chord`, `allow_extra_modifiers` on `chord`, and `repeat: true` outside `keys` + `Immediate` ([src/config/loader.rs:466-526](https://github.com/bluesteelll/key-switch-rs/blob/f4c1fb6/src/config/loader.rs#L466-L526)). Within a kind, a combo or a macro, checking stops at the first bad segment or step. For example, `( keys: "Foo", action: PressKey("Bar") )` gives only `unknown key "Foo" in combo "Foo"`.
- `N` is the index in the `bindings` list, **counting from 0**, in file order. Commented-out bindings and auto-blockers are not counted. The numbers in `step #M`, `Sequence step #M` and `Chord key #M` also count from 0.
- `<label>` is the value of `keys` as written (spaces included), `Sequence[F13 → F14]` for a sequence, `Chord[F15+F16]` for a chord, or `<unset>`. If several kind fields are set, the first of `keys`, `sequence`, `chord` is used. A chord label is built by simply joining the original strings with `+` ([src/config/loader.rs:604-615](https://github.com/bluesteelll/key-switch-rs/blob/f4c1fb6/src/config/loader.rs#L604-L615)), so with empty or `+` names it is confusing: `["", "k"]` → `[Chord[+k]]`, `["+", "k"]` → `[Chord[++k]]`, `keys: []` → `[Chord[]]`.
- Strings after the colon are printed in Rust's Debug format: in quotes, with `\` as `\\`, `"` as `\"`, a tab as `\t` and U+00A0 as `\u{a0}`. For example, `keys: "Ctrl+\\+Foo"` gives `binding #0 [Ctrl+\+Foo]: unknown key "Foo" in combo "Ctrl+\\+Foo"`.

| # | Rule | Message after `binding #N [...]: ` |
|---|---|---|
| 1 | Exactly one of `keys`/`sequence`/`chord` is set | ``binding has none of `keys` / `sequence` / `chord` set — must specify exactly one`` / ``binding has multiple of `keys` / `sequence` / `chord` set — must be exactly one`` |
| 2 | `keys` is not an empty string and not whitespace only | `combo is empty` |
| 3 | No empty segments (`Ctrl++A`, `+A`, `A+`, `+`, `Ctrl+ +A`) | `empty segment in combo "Ctrl++A" (stray '+'?)` |
| 4 | Every key name in `keys` is known | `unknown key "Foo" in combo "Ctrl+Foo"` |
| 5 | `sequence` has at least 2 steps | `` Sequence must have at least 2 steps; for a single combo use plain `keys: "..."` `` |
| 6 | Every `sequence` step is a valid combo | `Sequence step #1: unknown key "Foo" in combo "Ctrl+Foo"`, `Sequence step #0: combo is empty`, `Sequence step #1: empty segment in combo "Ctrl++S" (stray '+'?)` |
| 7 | `max_gap_ms` and `window_ms` are 1 to 10000 | `max_gap_ms: 0 is out of range: timings are 1 to 10000 ms`, `window_ms: 20000 is out of range: timings are 1 to 10000 ms` |
| 8 | `chord` has at least 2 keys | `Chord must have at least 2 keys; a single key is not a chord` |
| 9 | Every chord key is a known single name (`"Ctrl+A"`, `""`, `"+"` are errors) | `Chord key #1: unknown key name "Foo"` |
| 10 | No two chord keys overlap (repeats, synonyms, and a sided key with the unsided one of its family: `"F13"`/`"f13"`, `"Ctrl"`/`"Control"`, `"Shift"`/`"LShift"`, `"Win"`/`"LWin"`) | `Chord key #1: duplicate "LShift" (overlaps key #0)` |
| 11 | `PressKey`: the key is known | `PressKey: unknown key "Foo"` |
| 12 | `PostMessage`: the `WM_*` name is known | `PostMessage: unknown WM_* name "WM_FOO" (use a numeric code if it is not in the built-in table)` |
| 13 | `Sequence([...])`: the key in a `Key` step is known | `step #2: Key: unknown key "Foo"` |
| 14 | `Sequence([...])`: a `Combo` step is a valid combo | `step #0: Combo "": combo is empty`, `step #0: Combo "Ctrl+": empty segment in combo "Ctrl+" (stray '+'?)`, `step #2: Combo "Ctrl+Foo": unknown key "Foo" in combo "Ctrl+Foo"` |
| 15 | A `Tap`, `Hold` or `DoubleTap` term is 1 to 10000 | `Tap(0) is out of range: timings are 1 to 10000 ms` |
| 16 | A deferred trigger only together with `keys` | ``Sequence/Chord cannot use a deferred trigger (Tap(200)); only `Immediate` (the default) is valid for these kinds`` |
| 17 | `allow_extra_modifiers: true` not together with `chord` | `` `allow_extra_modifiers` applies only to `keys` and `sequence` bindings `` |
| 18 | `repeat: true` only together with `keys` and `Immediate` | `` `repeat: true` applies only to `keys` bindings with the `Immediate` trigger `` |
| 19 | `Text("...")` as an action has a non-empty text (the macro step `Text("")` loads and does nothing) | `Text: empty` |
| 20 | `Paste(...)`, the action and the step, has a non-empty text | `Paste: empty`, `step #1: Paste: empty` |
| 21 | The text of a `Paste` has no U+0000 (`\0`, `\u{0}`) | `Paste: the text contains the character U+0000, which ends a text on the clipboard` |
| 22 | The `keys` of a `Paste` is a valid combination | `Paste: keys "Ctrl+Foo": unknown key "Foo" in combo "Ctrl+Foo"`, `Paste: keys "": combo is empty` |
| 23 | The `keys` of a `Paste` has a key that is not a modifier | `Paste: keys "Ctrl+Shift" has no key besides modifiers` |
| 24 | The `restore_delay` of a `Paste` is 50 to 5000 | `Paste: restore_delay: 10000 is out of range: 50 to 5000 ms` |

No message of rules 20 to 24 quotes the text of the `Paste`; for a `Paste` step the message starts with `step #M: `.

> [!NOTE]
> The code also has a `Combo {:?}: empty` branch ([src/config/loader.rs:752-754](https://github.com/bluesteelll/key-switch-rs/blob/f4c1fb6/src/config/loader.rs#L752-L754)), but it is unreachable: the combo parser never returns an empty list without an error, so a user never sees this message.

<a id="s18-6"></a>
### 18.6 Messages at load time and at run time

These messages do not reject the file. The loader logs its messages to the daemon console and to `daemon.log` ([Log file](../build-and-run.md#log-file)); the others appear there when actions are executed or the log file fails.

| Message | Cause |
|---|---|
| `[INFO] generated default config at <path>` | `<exe folder>\config.ron` did not exist at startup, so the template was written ([§2.2](structure.md#s2-2)) |
| `[INFO] loading config from <path>` | the file was read (at startup and on every reload) |
| `[WARN] config contains no bindings` | `bindings: []` ([§4](structure.md#s4)) |
| `[WARN] binding #2 [capslock] duplicates binding #0 [CapsLock]; remove one of them` | the later binding repeats an earlier one: the same kind and keys (in any order for `keys` and `chord`, in order for `sequence` steps), the same trigger whatever its term, the same `when` as written and the same `allow_extra_modifiers` (only `keys` and `sequence` bindings can set it); the action does not count ([src/config/loader.rs:298-320](https://github.com/bluesteelll/key-switch-rs/blob/f4c1fb6/src/config/loader.rs#L298-L320)). Of two such `keys` bindings only the first acts ([§11.7](triggers-conditions.md#s11-7), [§16.3](matching.md#s16-3)). If the one you remove sets `block_original_combo: true`, move the flag to the one you keep, or its auto-blocker goes ([§15](matching.md#s15)). Printed at startup and on every reload |
| `[INFO] SwitchLanguage: registry combination Alt+Shift` / `[INFO] SwitchLanguage: using default combination` / `[INFO] SwitchLanguage: hotkey not assigned in Windows, no auto-blocker` | a `block_original_combo` binding asked for its hotkey ([§15.2](matching.md#s15-2)). The last one: the Windows hotkey is set to Not assigned (`"3"`), so no blocker is added |
| `[INFO] no auto-blocker for Alt+Shift: binding #1 uses the same keys` | a binding of the file uses the hotkey's keys, so no blocker was added ([§15.3](matching.md#s15-3)) |
| ``[WARN] binding #0: block_original_combo: MaskOnly needs a Windows hotkey made only of modifiers; the ` hotkey is blocked as with true`` | `MaskOnly` on a binding whose Windows hotkey is not made only of modifiers (the `` ` `` hotkey, registry value `"4"`): the blocker swallows the hotkey as with `true` ([src/config/loader.rs:349-363](https://github.com/bluesteelll/key-switch-rs/blob/f4c1fb6/src/config/loader.rs#L349-L363), [§15.5](matching.md#s15-5)). Not printed when a `keys` binding of the file takes the hotkey over (KS-18): then there is no blocker and no warning. Printed at startup and on every reload |
| `[WARN] registry value "Hotkey" has type …, expected REG_SZ/REG_EXPAND_SZ` | the registry value is not of a string type |
| `[INFO] config reloaded (N bindings live)` | a reload was applied: the daemon's main thread swapped the list and dropped the gestures still pending ([§2.3](structure.md#s2-3)) |
| `[WARN] config reload: the daemon's main thread did not answer within 2 s; the new bindings go live when it does` | the main thread was busy for 2 s; the reload stays queued ([§2.3](structure.md#s2-3)) |
| `[INFO] config reload carried out late: N bindings live` | the main thread reached a reload that the watcher had stopped waiting for (the line above) |
| `[INFO] config reload skipped: the daemon is shutting down` | a save came while the daemon exits; the next start loads the file |
| `[ERROR] config reload failed: the daemon is busy; try again` + `[INFO] keeping previous bindings live` | 8 requests already waited for the main thread; save again to retry |
| `[ERROR] config reload failed:` + `[INFO] keeping previous bindings live` | a reload was rejected ([§18.1](#s18-1)) |
| `[WARN] could not start config file watcher for <path>: …` + `[INFO] continuing without hot-reload` | the watcher did not start ([§2.3](structure.md#s2-3)) |
| `[ERROR] Language switch error: …` / `[ERROR] Language switch backward error: …` / `[ERROR] Post message error 0x10: …` | no longer printed since `feat/action-executor` (roadmap item 2.1): a `SwitchLanguage`, `SwitchLanguageBackward` or `PostMessage` whose `PostMessageW` failed (for example, UIPI in a debug build) is counted in `post_message_failed` (below), without the error text |
| `[ERROR] Launch "…": program not found` | the program was not found ([§13.6](actions.md#s13-6)) |
| `[ERROR] Launch "": program path has no file name` | `Launch(exe: "")` |
| `[ERROR] Launch "…": batch file arguments are invalid` | arguments to a `.bat`/`.cmd` file that cannot be passed to cmd safely |
| `[ERROR] OpenUrl "…": ShellExecuteW returned error code N` | `ShellExecuteW` returned a code ≤ 32 |
| `[FATAL] could not start the action executor: …` | at startup the daemon could not start its `action-executor` thread, or that thread could not create its `Delay` timer (`… could not create the Delay timer: …`) ([§13.1](actions.md#s13-1)); it exits before it installs any hook |
| `[FATAL] could not create the gesture timer: …` | at startup Windows refused the main thread's waitable timer, which fires every `Hold` ([§11.4](triggers-conditions.md#s11-4)); the daemon exits before it installs any hook |
| `[WARN] gesture timers wake on the 15.6 ms system tick: no high-resolution timer before Windows 10 version 1803` | at startup Windows has no high-resolution waitable timer, so a `Hold` fires up to about 16 ms after its term instead of within about 1 ms |
| `[ERROR] could not set the gesture timer (…); N pending Holds dropped` | Windows refused to set the main thread's gesture timer (`SetWaitableTimer`), so the N `Hold`s waiting for it were dropped: they do not fire, and their keys arm afresh on the next press. A `Tap` that waits for its DoubleTap window is kept and fires at the next key event, and a chord or sequence still expires by its deadline; neither counts in N |
| `[WARN] could not raise the main thread's priority (…); it runs at normal priority` | at startup Windows refused `THREAD_PRIORITY_HIGHEST` for the main thread, which runs the keyboard hook; the daemon runs on at normal priority, and a busy machine can delay key events more |
| `[FATAL] the main message loop failed: …` | the main thread's wait for its messages and its gesture timer (`MsgWaitForMultipleObjectsEx`) failed; the daemon removes its hooks and exits |
| `[FATAL] could not create the control window: …` | at startup Windows refused the class or the hidden window that receives the session notifications and the session end (roadmap item 2.3); the daemon exits before it installs any hook |
| `[FATAL] SetWinEventHook failed for EVENT_SYSTEM_DESKTOPSWITCH` | at startup Windows refused the hook that reports a switch of the input desktop; the daemon removes the hooks it installed and exits |
| `[WARN] could not register for session notifications (…); a lock is answered only by the switch to the lock screen's desktop` | at startup `WTSRegisterSessionNotification` failed, for example before Remote Desktop Services have started; the daemon runs on, and answers a lock through the desktop switch alone ([§19](known-issues.md#s19) row 79) |
| `[INFO] session locked` / `[INFO] session unlocked` / `[INFO] keyboard input switched to another desktop` / `[INFO] keyboard input switched back to this desktop` | the main loop took a session notification or a desktop switch, while remapping is on; signals taken in one pass of the loop share a time and come in this order |
| `[INFO] state reset: keyboard input left this desktop` | after a lock or a switch to another desktop the daemon dropped the pending gestures, stopped the running macros and released every key held, so the next press of each key is a press ([§11.3](triggers-conditions.md#s11-3)); a return signal resets nothing |
| `[WARN] the keyboard hook got no key event for N ms while keys were typed; reinstalled it (the old hook was still installed; longest_callback_us=N)` | the hook watchdog (roadmap item 2.4, KS-08) saw keys arrive for N ms while the keyboard hook was not called, and the main thread replaced the hook with a new one; remapping works again. Windows removes a hook whose callback runs past `LowLevelHooksTimeout` without telling the daemon. `longest_callback_us` is the longest callback since the last counters report, the likely cause. `(Windows had removed the old hook: …; …)` instead says that removing the old hook failed because Windows had removed it already |
| `[INFO] state reset: the keyboard hook was reinstalled` | after a reinstall the daemon dropped the pending gestures, chords and sequences and read the held keys from Windows, as `swch on` does, so a key released while the hook was gone is up again; running macros go on |
| `[INFO] the keyboard hook answered before its reinstall; it was kept` | the watchdog asked for a reinstall while the daemon's main thread was busy, and the hook answered once the thread was free: nothing changed |
| `[ERROR] could not reinstall the keyboard hook (…); the old one is kept` | Windows refused the new hook; the old one stays installed, and the watchdog asks again after a longer silence. `swch status` says `hook reinstall failed` until the hook answers again or a later reinstall succeeds |
| `[INFO] hook watchdog: raw keyboard input arrives` | once per run, at the first key event the hook watchdog counts (roadmap item 2.4): Windows delivers raw keyboard input to the daemon, so the watchdog can tell a keyboard hook that Windows removed |
| `[INFO] hook watchdog stopped after N wakes for M raw key events` | once per run, when the hook watchdog stops at exit (roadmap item 2.4): how often its thread woke up and how many raw key events it read, counted or not. Idle, it does not wake up. The first key after 2 s without keys wakes it once, and from then on it reads the keys in batches four times a second until 2 s after the last key: about 10 wakes for an isolated shortcut, whatever its keys, and about 4 a second for longer typing. So N above M is normal in a run of isolated shortcuts (100 presses of Ctrl+C, each more than 2 s after the last, give M = 400 and N of about 1000), and N stays far below M only in sustained typing: holding a key for 20 s adds about 600 to M at Windows' default repeat rate and about 90 to N. Sustained typing that adds about as much to N as to M says that Windows wakes the watchdog for every key event, which is worth reporting |
| `[WARN] the keyboard hook still gets no key events after its reinstall; asking again after N s of silence` | a reinstall did not bring the hook's calls back, for example because another program's hook swallows every key or, in a daemon that is not elevated, an elevated window has the focus; the watchdog asks again after a silence that doubles each time, up to 64 s |
| `[WARN] debug build: the keyboard callback holds 1.5 s at each <key> key-down (KS_DEBUG_HOOK_HOLD)` / `[WARN] KS_DEBUG_HOOK_HOLD names no key ("…"); no hold` | debug builds only, for the watchdog's manual check: `KS_DEBUG_HOOK_HOLD` was set at startup. Each key-down of that key holds the keyboard hook for 1.5 s, so that Windows removes the hook and the watchdog has it reinstalled; a release build has no such code |
| `[WARN] the hook watchdog is off (…): a keyboard hook that Windows removes is not reinstalled until the daemon restarts` | at startup the watchdog thread could not start, or could not create its message-only window, its raw keyboard input registration or its timer; the daemon runs on without it, as before roadmap item 2.4 |
| `[ERROR] the hook watchdog's message loop failed (…) and stopped; a keyboard hook that Windows removes is not reinstalled until the daemon restarts` | the watchdog's wait for its messages and its timer (`MsgWaitForMultipleObjectsEx`) failed; restart the daemon (`swch exit`, `swch open`) |
| `[WARN] the hook watchdog did not stop within 1 s; exiting without it` / `[WARN] could not destroy the hook watchdog's window: …` / `[WARN] could not remove the hook watchdog's raw input registration: …` | at exit; the daemon exits anyway |
| `[WARN] keyboard input switched desktops, but the daemon could not tell where it went (…); nothing was reset` | Windows did not say whether the daemon's desktop has input after a desktop switch (`GetUserObjectInformationW`) |
| `[INFO] the session is ending; removing the keyboard hook and exiting` | at sign-out or shutdown (`WM_ENDSESSION`): the daemon removes its hooks, writes the log and exits |
| `[WARN] could not unregister the session notifications: …` / `[WARN] could not destroy the control window: …` / `[WARN] could not unregister the control window class: …` / `[WARN] could not remove the desktop-switch hook: …` | at exit Windows refused to undo one of these; the daemon exits anyway |
| `[WARN] could not initialise COM on the action executor (0x…); OpenUrl runs without it` | `CoInitializeEx` failed on the action executor at startup; `OpenUrl` still runs, as before the executor, but a shell extension that needs a single-threaded apartment can fail |
| `[ERROR] the action executor received WM_QUIT and stopped; Launch, OpenUrl, Text, Paste and Sequence do nothing until the daemon restarts` | foreign code on the executor thread, such as a shell extension that `OpenUrl` loaded, asked it to end its message loop. From then on every `Launch`, `OpenUrl`, `Text`, `Paste` and `Sequence` counts in `executor_unavailable`; restart the daemon (`swch exit`, `swch open`) |
| `[ERROR] the action executor's message loop failed (…) and stopped; Launch, OpenUrl, Text, Paste and Sequence do nothing until the daemon restarts` | the executor's wait for its messages and its `Delay` timer (`MsgWaitForMultipleObjectsEx`) failed; as above |
| `[ERROR] the action executor panicked and stopped; Launch, OpenUrl, Text, Paste and Sequence do nothing until the daemon restarts` | a defect in the executor's own loop; as above |
| `[ERROR] an action panicked on the action executor; it keeps running` | a `Launch`, an `OpenUrl`, a `Text`, a `Paste` or a macro step panicked; that action, or that macro, stopped, and the next ones run; a clipboard a `Paste` already changed is still put back |
| `[ERROR] the action executor's paste session panicked as the executor ended` | a defect: the last try to put a pending clipboard back panicked after the executor had stopped |
| `[ERROR] could not start the Delay timer (…); N macros waiting in a Delay stop` | Windows refused to set the executor's `Delay` timer (`SetWaitableTimer`), so the macros waiting in a `Delay` with a deadline were stopped ([§14.3](actions.md#s14-3)) |
| `[WARN] the action executor did not stop within 2 s; exiting without it` | at exit a `Launch`, an `OpenUrl` or a dialog that `ShellExecuteW` showed still ran after 2 s; the daemon exits anyway |
| `[ERROR] paste: could not create the clipboard window (…); the paste was skipped` | Windows refused the message-only window that owns the clipboard during a paste; the next `Paste` tries again ([§13.11](actions.md#s13-11)) |
| `[WARN] paste: no foreground window; the paste was skipped` | a `Paste` started with no foreground window (a lock, the desktop switching) |
| `[INFO] paste: a paste went ahead after waiting 1 s for the previous one's restore` | a second `Paste` waited 1 s for the restore of the one before and then took the clipboard over ([§19](known-issues.md#s19) row 99) |
| `[WARN] paste: a modifier key was still held after 3 s; the paste was skipped` | a Shift, Ctrl, Alt or Win key stayed down for 3 s after the `Paste` fired ([§19](known-issues.md#s19) row 98) |
| `[WARN] paste: the foreground window changed before the paste; the paste was skipped` | another window came to the front between the firing and the save |
| `[WARN] paste: the program that owns the clipboard did not answer within 100 ms; the paste was skipped` | the window that owns the clipboard did not answer `WM_NULL` ([§19](known-issues.md#s19) row 106); the clipboard is untouched |
| `[WARN] paste: another program kept the clipboard open for N ms; the paste was skipped` | another program had the clipboard open through all five tries (155 ms); the clipboard is untouched |
| `[WARN] paste: N of M clipboard formats will not be restored (too large, too slow or unreadable)` | the save left out formats: over 64 MiB, after the 50 ms budget, or unreadable ([§19](known-issues.md#s19) row 94); the paste goes on |
| `[INFO] paste: the clipboard held private content; it will be cleared, not put back` | the previous content was marked private ([§19](known-issues.md#s19) row 100) |
| `[WARN] paste: could not empty the clipboard (…); the paste was skipped` | `EmptyClipboard` failed before anything was changed |
| `[WARN] paste: could not put the text on the clipboard (…); the clipboard was put back and the paste skipped` | `SetClipboardData` or the memory for the phrase failed; the previous content went back at once and no keystroke was sent |
| `[WARN] paste: could not mark the text as private (…); it may appear in the clipboard history` | a marker could not be written; the paste goes on |
| `[WARN] paste: could not register the clipboard format <name>; the text may appear in the clipboard history` | once per run: Windows refused one of the five marker formats, which is then left out |
| `[WARN] paste: could not close the clipboard (…)` | `CloseClipboard` failed after a save or a restore |
| `[INFO] paste: the foreground window, the modifiers or the remapping switch changed after the clipboard was set; it was put back and the paste skipped` | one of them changed between the save and the keystroke; the previous content went back at once |
| `[WARN] paste: the paste keystroke was not sent; the clipboard is put back` | Windows inserted none of the keystroke (`SendInput` returned 0); a block by UIPI may not show here ([§19](known-issues.md#s19) row 103) |
| `[WARN] paste: the paste keystroke was cut short (N of M events); the missing key releases were sent` | Windows inserted part of the keystroke; the key-ups that did not go out were sent, so no key stays down |
| `[WARN] paste: the target window did not answer for 5 s; the clipboard was put back anyway` | the target window's thread did not answer `WM_NULL` until 5 s after the keystroke |
| `[INFO] paste: the clipboard changed after the paste; the previous content was not put back` | another program copied, or added a format, between the paste and the restore; its content is kept |
| `[WARN] paste: another program kept the clipboard open for 1 s; the previous content was not put back` | the restore found the clipboard open for 1 s of tries every 25 ms; the phrase stays ([§19](known-issues.md#s19) row 93) |
| `[WARN] paste: could not empty the clipboard (…); the previous content was not put back` | `EmptyClipboard` failed at the restore; the phrase stays |
| `[WARN] paste: N of M clipboard formats could not be put back` | some writes of the restore failed (`GlobalAlloc` or `SetClipboardData`) |
| `[WARN] paste: could not put the clipboard back at exit` | at `swch exit`, sign-out or an executor that stopped, the restore did not succeed within 250 ms ([§19](known-issues.md#s19) row 93) |
| `[WARN] paste: the executor's timer failed; the clipboard was put back at once` | Windows refused the executor's timer while a restore was pending; the waiting pastes were dropped |
| `[WARN] paste: the executor's timer failed while another program held the clipboard open; the previous content was not put back` | the same, with the clipboard busy at that moment |
| `[WARN] paste: could not destroy the clipboard window (…)` | after a paste session or at exit; nothing else is affected |
| `[DEBUG] paste: the clipboard sequence number moved by N while the daemon owned it` | debug level, which the daemon does not write (it logs from `[INFO]` up); kept for a developer's build: the clipboard changed number while the daemon's window owned it, for example when a program read a synthesized format |
| `[WARN] counters since the last report: menu_mask_short=N key_press_short=N hold_timer_not_started=N log_lines_dropped=N executor_jobs_dropped=N executor_unavailable=N post_message_failed=N main_state_refused=N raw_input_unread=N watchdog_timer_not_set=N watchdog_desktop_check_failed=N hook_late=N paste_dropped=N callback_over_budget=N callback_over_budget_with_action=N longest_callback_us=N`, or `[INFO]` when only counts that do not warn are not 0 (`hook_late`, `callback_over_budget` and `callback_over_budget_with_action`) and no callback took 5 ms or more | every 60 s and at exit, while a count is not 0 or the longest keyboard callback since the last report took 5 ms or more ([src/logging/counters.rs](https://github.com/bluesteelll/key-switch-rs/blob/6381f59/src/logging/counters.rs)). The keyboard hook counts these instead of logging them per event: `menu_mask_short`, a batch that carried the menu mask key ([§13.1](actions.md#s13-1)) was not inserted whole, for example because another thread blocked input (a mask that UIPI keeps from an elevated window is lost without being counted); `key_press_short`, a batch that carried a `PressKey`, `Media` or `ToggleCapsLock` press was not inserted whole; each of the two counts once per batch, and since roadmap item 3.1 the mask key shares its `SendInput` with the first key press of the same decision, so one short batch can bump both; `hold_timer_not_started`, the main thread could not set the gesture timer of a `Hold`, so that Hold did not fire ([§11.4](triggers-conditions.md#s11-4)); the name dates from the `hold-timer` threads before roadmap item 2.2; `log_lines_dropped`, log lines were lost to a full queue; `executor_jobs_dropped`, a `Launch`, `OpenUrl`, `Text`, `Paste` or `Sequence` was dropped because 32 were already waiting for the action executor ([§13.1](actions.md#s13-1)); `executor_unavailable`, one fired after the action executor had stopped on its own, so it did nothing (see its `[ERROR]` line above); `post_message_failed`, the `PostMessageW` of a `SwitchLanguage`, `SwitchLanguageBackward` or `PostMessage` failed ([§13.2](actions.md#s13-2), [§13.4](actions.md#s13-4)); `main_state_refused`, a hook callback found the daemon's decision state in use and passed its event without deciding it, which nothing does today, so a count is a defect worth reporting (roadmap item 2.4); `raw_input_unread`, the hook watchdog could not read raw keyboard input and did not count it (a failed read, a record it could not read, or a queue that reports raw input no read returns, after which the watchdog leaves raw input out of its wait for a quarter of a second); `watchdog_timer_not_set`, the watchdog could not set its timer and ticked by its wait's timeout instead; `watchdog_desktop_check_failed`, the watchdog could not tell whether keyboard input was on the daemon's desktop, and so did not ask for a reinstall it had decided on; `hook_late`, a keyboard callback ended 17 ms or more after its key event, or the daemon's main thread spent 17 ms or more away from its messages, so Windows may have applied a key event without the daemon, and the main thread reads the modifiers again (roadmap item 2.5). That read is all a count costs, so a line whose only non-zero count is `hook_late` is written at `[INFO]`, not `[WARN]`, unless a callback also took 5 ms or more, as every callback that ran 17 ms or more did; a count in normal typing on the release daemon is worth reporting, one while this machine is used through Remote Desktop is expected, and so can one right after a very long `Text` be ([§13.10](actions.md#s13-10)); `paste_dropped`, a `Paste` action was dropped because another one waited ([§13.11](actions.md#s13-11)), a lost press, as when a held `repeat: true` key fires it again and again; `callback_over_budget`, a keyboard callback that ran 100 us or more, the budget of the hot path (roadmap item 3.5), and ran no action on the hook thread; `callback_over_budget_with_action`, one that ran the menu mask key or a fast action, whose own cost is inside the measured time. Neither of the two warns: a count is evidence and not a verdict, and a callback the OS preempted counts in the first one too. The daemon runs the owner's own config, not the fifty-binding config of the acceptance line, so these counts are not a measurement of that budget: only the bench measures it. A minute with one over-budget callback now writes a line, so on the owner's machine the line appears on roughly a third of the minutes. `longest_callback_us` is the longest keyboard-hook callback since the last report, in microseconds; normal ones take a few, and one of 5000 or more means the hook held up typing (roadmap item 2.1) |
| `[ERROR] thread '<name>' panicked at <file>:<line>:<column>: <message>` | a defect: a thread of the daemon panicked (roadmap item 2.4). The line goes through the log writer, so it reaches `daemon.log`, and the panicking thread waits at most 250 ms for it; it replaces Rust's own panic message on the console. A panic in the keyboard hook's callback then ends the daemon; one on the action executor is logged by the executor too (above). Please report it with the lines before it |
| `[WARN] type_text: SendInput sent N of M inputs` / `[WARN] press_key: …` / `[WARN] press_combo: …` | the `Text` action, and the `Text`, `Key`, `Combo` steps: some events were not sent; `press_combo` also for the keystroke of a `Paste` |
| `[WARN] window step skipped: no foreground HWND captured` | a `Window(…)` step ran with no foreground window |
| `[WARN] window close PostMessage failed: …` | a `Window(Close)` step could not post `WM_CLOSE` |
| `[WARN] window step failed: ShowWindowAsync did not start Minimize` (or `Maximize`, `Restore`) | Windows did not accept the change of a `Window(…)` step, for example because the window was closed meanwhile ([§14.2](actions.md#s14-2)) |
| `[WARN] no log file: the LocalAppData folder is unknown: …` | at startup the shell did not return `%LOCALAPPDATA%`; the daemon logs to the console only |
| `[WARN] log file <path>: could not write: …` / `[WARN] log file <path>: could not rotate, so daemon.log grows past its limit: …` | on the console only, once per run of failures: `daemon.log` or its folder cannot be written, or another program holds a log file open without delete sharing. Every later line tries again |
| `[INFO] log file <path> works again` | the first line written after such a run of failures |

The run-time messages come from reading the code; the validator shows only the load-time ones.

<a id="s18-7"></a>
### 18.7 What is not validated

The following load without errors or warnings, although they are often mistakes in intent:
- `Delay(0)` and any `Delay` up to `u64::MAX` (the 1 to 10000 ms range covers triggers, `max_gap_ms` and `window_ms` only);
- the numeric `msg` code in `PostMessage` (any `u32` is accepted);
- `Launch(exe: "")`, `OpenUrl("")`, `Sequence([])`, `Text("")`, `And([])`, `Or([])`, `TitleContains("")`;
- an `Immediate` binding and a `Tap`, `Hold` or `DoubleTap` binding on the same keys and `when`, of which only the higher one ever acts ([§19](known-issues.md#s19) row 69); exact duplicates are warned about since `feat/one-winner` ([§18.6](#s18-6));
- `block_original_combo` on actions that have no system combo, and on `sequence`/`chord` (the blocker is added);
- `block_default` where it is ignored (`sequence`, `chord`);
- two `sequence` bindings with the same steps and different `when` conditions, or two `chord` bindings with the same keys and different `when` conditions: one key-down feeds that shape once, and the action that runs is the one of the binding that started the pending entry or attempt, whatever binding advances or completes it, so a binding whose `when` is false at the starting key-down and true at a later one can complete the shape and still see the other binding's action run ([§8.3](kinds.md#s8-3), [§9.2](kinds.md#s9-2) item 8);
- two `sequence` bindings with the same steps and different `allow_extra_modifiers`: the duplicate rule compares the flag for every kind, so they are not duplicates and load without a warning, and they still share one pending entry keyed by steps ([§8.3](kinds.md#s8-3)). The second binding is consulted only for a key-down the first one did not feed; when the first binding's abort removes the shared entry, the second is not consulted for a key-down that is not a trigger key of step 0, so its action does not run for that sequence;
- strings with accidentally valid escapes such as `"C:\temp"`.

Unknown fields and timing values out of range used to load silently; since `1dfd80a` they are errors ([KS-22](../audit.md#ks-22), [KS-27](../audit.md#ks-27)).
