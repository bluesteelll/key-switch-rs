# Implementation: p3-3.2-seq-chord-matching, round 1

Branch `fix/sequence-chord-matching`, cut from `master` `ad578082cf0479dab67212c5b1b358ce0ed35e9f`.
Toolchain: cargo/rustc 1.100.1. Every commit below passes `cargo fmt --check`,
`cargo check --all-targets --locked` and `cargo clippy --all-targets --locked -- -D warnings`
except the declared red commits, which fail `cargo test` on the tests the cut names and on nothing else.

## Items

- **KS-15 / roadmap 3.2 (D1)** - `src/engine/sequences.rs:78-137` (the step predicate at the pending step and at step 0), `src/engine/chords.rs:75-119` and `src/engine/mod.rs:382-388`, `:789-793`, `:884-905`, `:916-934` (the `KeyDown` context, the per-arm token and `set_token`) - red-first `sequence_completes_on_rollover_of_unrelated_key`, `an_unrelated_key_does_not_rearm_a_pending_entry`, `a_rollover_key_does_not_complete_a_sequence`, `a_rollover_key_does_not_rearm_a_sequence`, `a_modifier_pressed_after_a_step_does_not_start_the_sequence` (C2 red, C3 green).
- **D10 / the bench gate** - `src/bench.rs` (`Row::key_down`, `key_down_samples`, `r19_row`, `r19w_row`, the writer's second line, `r20_sequence`, the R20 row and the row doc) - no red: the commit measures and changes no behaviour (C1).
- **The per-entry timer token (round-2 finding I1)** - `src/engine/sequences.rs:145-149`, `src/engine/chords.rs:121-125` (`set_token`), the `entry` index of `SequenceOutcome::Advanced` and `ChordOutcome::Started` - two **pins**, proved red once with the scratch edit below (C3).

## Red-first ledger

| Test | Tree the mutation ran on | Red | Green |
|---|---|---|---|
| `engine::sequences::tests::sequence_completes_on_rollover_of_unrelated_key` | C1 (`e2ddae7`) | `assertion `left == right` failed` / `left: Completed { action: SwitchLanguage, last_step_keys: [124] }` / `right: NotMatching` | C3 (`1252626`) |
| `engine::sequences::tests::an_unrelated_key_does_not_rearm_a_pending_entry` | C1 (`e2ddae7`) | `assertion `left == right` failed` / `left: Advanced { due: Instant { t: 4611884873.144692803s } }` / `right: NotMatching` | C3 (`1252626`) |
| `engine::scenarios::a_rollover_key_does_not_complete_a_sequence` | C1 (`e2ddae7`) | `scenario: down A at +0 ms: expected the event to be passed, it was suppressed`, transcript `down A at +0 ms: suppressed, fired [SwitchLanguage]` | C3 (`1252626`) |
| `engine::scenarios::a_rollover_key_does_not_rearm_a_sequence` | C1 (`e2ddae7`) | `scenario: down A at +0 ms: expected the event to be passed, it was suppressed` | C3 (`1252626`) |
| `engine::scenarios::a_modifier_pressed_after_a_step_does_not_start_the_sequence` | C1 (`e2ddae7`) | `scenario: down LCtrl at +0 ms: expected the event to be passed, it was suppressed` | C3 (`1252626`) |
| `engine::scenarios::two_chords_with_different_windows_keep_their_own_deadline` | **pin**, green on `master`, on C1, on C3 and on every later tree | red only under the scratch edit below | - |
| `engine::scenarios::two_sequences_with_different_gaps_keep_their_own_deadline` | **pin**, green on `master`, on C1, on C3 and on every later tree | red only under the scratch edit below | - |

Every red above is the predicted one. C2's gate: `cargo test --locked --lib engine:: -- --skip properties`
reported `test result: FAILED. 342 passed; 5 failed; 0 ignored; 0 measured; 708 filtered out`, and the five
failures are exactly the five tests of the commit. C3's gate: the same command reported
`test result: ok. 349 passed; 0 failed; 0 ignored; 0 measured; 708 filtered out`.

## C3's scratch-edit proof (round-2 finding I1, recorded before C4)

`master` already allocates the timer token per arm, so the two deadline tests cannot be red on any tree of
this plan. The red was produced once with a scratch edit that is **never committed**: it adds a `seq` field
to `KeyDown` and lets both arms read that one number, which is the shape revision 2 of the cut would have
built. The scratch diff, against C3 (`1252626`):

```diff
diff --git a/src/engine/chords.rs b/src/engine/chords.rs
@@ -169,7 +169,7 @@ mod tests {
     /// The key-down of `vk` at `now`.
     fn down(vk: VIRTUAL_KEY, now: Instant) -> KeyDown {
-        KeyDown { vk, now }
+        KeyDown { vk, now, seq: 0 }
     }
diff --git a/src/engine/mod.rs b/src/engine/mod.rs
@@ -382,6 +382,7 @@ impl Ids {
 struct KeyDown {
     vk: VIRTUAL_KEY,
     now: Instant,
+    seq: u64,
 }
@@ -789,7 +790,7 @@ impl Engine {
         let foreground = EnvForeground(env);
-        let key_down = KeyDown { vk, now };
+        let key_down = KeyDown { vk, now, seq: self.ids.next_seq() };
@@ -884,10 +885,7 @@ impl Engine {
-                    // One number per consulted arm, as before: the shape
-                    // module reports which entry it armed and the engine
-                    // stores the number there.
-                    let seq = self.ids.next_seq();
+                    let seq = key_down.seq;
@@ -919,7 +917,7 @@ impl Engine {
-                    let seq = self.ids.next_seq();
+                    let seq = key_down.seq;
diff --git a/src/engine/sequences.rs b/src/engine/sequences.rs
@@ -210,7 +210,7 @@ mod tests {
     /// The key-down of `vk` at `now`.
     fn down(vk: VIRTUAL_KEY, now: Instant) -> KeyDown {
-        KeyDown { vk, now }
+        KeyDown { vk, now, seq: 0 }
     }
```

Both tests fail on that tree, and both failures are the predicted ones - `down L` and `down F15` fire
nothing, because `expire(seq)` removed both entries at the earlier of the two deadlines. Verbatim:

```text
---- engine::scenarios::two_chords_with_different_windows_keep_their_own_deadline stdout ----

thread 'engine::scenarios::two_chords_with_different_windows_keep_their_own_deadline' (10844) panicked at src\engine\scenarios.rs:1548:6:
scenario: down L at +60 ms: expected to fire [ToggleCapsLock], fired []
transcript:
  down J at +0 ms: suppressed, fired []
  advance 60 ms to +60 ms, timers stalled: -, fired []
  advance 0 ms to +60 ms: -, fired []
  down L at +60 ms: suppressed, fired []

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1056 filtered out; finished in 0.00s
```

```text
---- engine::scenarios::two_sequences_with_different_gaps_keep_their_own_deadline stdout ----

thread 'engine::scenarios::two_sequences_with_different_gaps_keep_their_own_deadline' (27220) panicked at src\engine\scenarios.rs:1573:6:
scenario: down F15 at +300 ms: expected the event to be suppressed, it was passed
transcript:
  down F13 at +0 ms: suppressed, fired []
  up F13 at +0 ms: suppressed, fired []
  advance 300 ms to +300 ms, timers stalled: -, fired []
  advance 0 ms to +300 ms: -, fired []
  down F15 at +300 ms: passed, fired []

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1056 filtered out; finished in 0.00s
```

The scratch edit was then reverted with `git checkout -- src/engine/mod.rs src/engine/chords.rs
src/engine/sequences.rs`; `git status --short` printed nothing and `git diff --stat` printed nothing, so the
working tree is clean after the revert, and both tests are green again (`1 passed; 0 failed` each).
The two tests are entered in the ledger above as **pins**, not as reds.

## Commits

| # | sha | subject |
|---|---|---|
| C1 | `e2ddae7` | `Bench: split the key-down samples of R19 and R19w, and add R20` |
| C2 | `e58e4bc` | `Tests: a sequence step ignores a key that is not its own (KS-15)` |
| C3 | `1252626` | `Engine: a sequence step counts only on its own trigger key` |
| C4 | `ad1b262` | `Tests: a modifier pressed on a later step waits (KS-16)` |
| C5 | `be347e2` | `Engine: a modifier the next step names waits` |
| C6 | `f9b975a` | `Tests: a sequence step matches modifiers exactly` |
| C7 | `4a15fe6` | `Engine: steps match modifiers exactly; allow_extra_modifiers on sequence` |
| C8 | `33502cb` | `Tests: a completed chord does not swallow the repeat of a key with no record (F1)` |
| C9 | `49c0203` | `Engine: delete the completion mark and the outcome key lists` |
| C10 | `6b079c8` | `Tests: one key-down feeds one shape once (known issue 19)` |
| C11 | `548d6ef` | `Engine: one key-down feeds one shape once` |
| C12 | `fd01e9a` | `Tests: a sequence and a chord ask their when: only for a key-down that can change them` |
| C13 | `a8d370f` | `Engine: ask the when: of a sequence or a chord after its shape can change` |

## Items, C4 to C13

- **KS-16 / roadmap 3.2 (D2)** - `src/engine/sequences.rs` (the `Waiting` outcome and the wait branch) - red-first `sequence_modifier_press_aborts_pending`, `a_key_of_a_modifier_only_step_waits`, `a_modifier_press_on_a_later_step_waits`, `ctrl_released_and_pressed_again_between_steps_completes` (C4 red, C5 green). The wait is sided and narrower than the match, and the deadline does not move.
- **Exact modifiers on steps, `allow_extra_modifiers` on `sequence` (D3, Breaking)** - `src/engine/sequences.rs` (`combo_matches` with the flag), `src/engine/mod.rs` (the flag passed), `src/config/loader.rs` (the check), `src/config/schema.rs`, `src/data/binding.rs` - red-first `a_step_does_not_match_with_an_unnamed_modifier_held`, `config::loader::tests::allow_extra_modifiers_is_only_for_keys_and_sequence_bindings`, `an_unnamed_modifier_held_before_step_0_stops_the_sequence`, `allow_extra_modifiers_lets_a_later_step_match` (C6 red, C7 green); coverage `an_unnamed_modifier_breaks_a_later_step`.
- **F1 of item 2.3 (D5)** - `src/engine/keys.rs` (`mark_completed` and its test deleted), `src/engine/sequences.rs`, `src/engine/chords.rs`, `src/engine/mod.rs` (the two marking loops and the outcome key lists deleted) - red-first `a_completed_chord_leaves_a_key_with_no_record_alone`, `a_completed_chord_does_not_swallow_the_repeat_of_a_swallowed_repeat` (C8 red, C9 green).
- **Known issue 19 (D7)** - `src/engine/mod.rs:353`, `:364-367` (`Ids::last_event`, `next_event`), `:385-392` (`KeyDown::event`), `:805-806` (`begin_key_down` on both tables), `src/engine/sequences.rs:39-58`, `:87-99`, `:118-203`, `src/engine/chords.rs:32-58`, `:82-84`, `:87-158` - red-first the six tests of C10 (C10 red, C11 green).
- **`when:` after the match (D6)** - `src/engine/matching.rs:73-75` (`chord_contains`), `src/engine/sequences.rs:93-116` (`already_fed`, `would_consult`), `src/engine/chords.rs:94` (the same helper as the table's first guard), `src/engine/mod.rs:899-905`, `:935-941` (the two reordered arms), `src/engine/mod.rs:202-205` (rule 4) - red-first `a_sequence_and_a_chord_ask_nothing_of_the_foreground_for_an_unrelated_key` (C12 red, C13 green) and the pin `a_false_when_neither_advances_nor_aborts_a_pending_sequence`.

## Red-first ledger, C4 to C13

| Test | Tree the red ran on | Red | Green |
|---|---|---|---|
| `engine::sequences::tests::sequence_modifier_press_aborts_pending` | C3 (`1252626`) | `the entry waits for the modifier the next step names` (`is_live(7)` is false after the Ctrl press) | C5 (`be347e2`) |
| `engine::sequences::tests::a_key_of_a_modifier_only_step_waits` | C3 (`1252626`) | `the entry waits for the other key of the step` | C5 (`be347e2`) |
| `engine::scenarios::a_modifier_press_on_a_later_step_waits` | C3 (`1252626`) | `scenario: down S at +0 ms: expected the event to be suppressed, it was passed` | C5 (`be347e2`) |
| `engine::scenarios::ctrl_released_and_pressed_again_between_steps_completes` | C3 (`1252626`) | `scenario: down S at +0 ms: expected the event to be suppressed, it was passed` | C5 (`be347e2`) |
| `engine::sequences::tests::a_step_does_not_match_with_an_unnamed_modifier_held` | C5 (`be347e2`) | `left: Advanced { due: Instant { t: ... }, entry: 0 }, right: NotMatching` | C7 (`4a15fe6`) |
| `config::loader::tests::allow_extra_modifiers_is_only_for_keys_and_sequence_bindings` | C5 (`be347e2`) | `allow_extra_modifiers must load on sequence: (steps: [F13, F14]): ... allow_extra_modifiers applies only to keys bindings` | C7 (`4a15fe6`) |
| `engine::scenarios::an_unnamed_modifier_held_before_step_0_stops_the_sequence` | C5 (`be347e2`) | `scenario: down F13 at +0 ms: expected the event to be passed, it was suppressed` | C7 (`4a15fe6`) |
| `engine::scenarios::allow_extra_modifiers_lets_a_later_step_match` | C5 (`be347e2`) | `scenario: config does not load: ... allow_extra_modifiers applies only to keys bindings` | C7 (`4a15fe6`) |
| `engine::scenarios::an_unnamed_modifier_breaks_a_later_step` | **coverage**, green on `master`, on C5 and on C7 | - | - |
| `engine::scenarios::a_completed_chord_leaves_a_key_with_no_record_alone` | C7 (`4a15fe6`) | `scenario: repeat LShift at +0 ms: expected the event to be passed, it was suppressed` | C9 (`49c0203`) |
| `engine::scenarios::a_completed_chord_does_not_swallow_the_repeat_of_a_swallowed_repeat` | C7 (`4a15fe6`) | `scenario: down Space at +0 ms: expected the menu mask, got none`; with the mask assertion removed in a scratch edit that is not committed: `scenario: repeat LAlt at +0 ms: expected the event to be passed, it was suppressed` | C9 (`49c0203`) |
| `engine::sequences::tests::two_bindings_with_the_same_steps_complete_once` | C9 (`49c0203`) | `left: Completed { action: SwitchLanguage }, right: NotMatching` | C11 (`548d6ef`) |
| `engine::scenarios::two_sequence_bindings_with_the_same_steps_fire_the_first_once` | C9 (`49c0203`) | `scenario: down F13 at +0 ms: expected to fire [], fired [SwitchLanguage]` | C11 (`548d6ef`) |
| `engine::scenarios::two_sequence_bindings_with_the_same_steps_fire_the_first_binding` | C9 (`49c0203`) | `scenario: down F14 at +0 ms: expected to fire [SwitchLanguage], fired [ToggleCapsLock]` | C11 (`548d6ef`) |
| `engine::scenarios::a_chord_bound_twice_fires_once` | C9 (`49c0203`) | `scenario: down J at +0 ms: expected to fire [], fired [ToggleCapsLock]` | C11 (`548d6ef`) |
| `engine::scenarios::three_chord_bindings_fire_once_when_two_shapes_complete_in_one_key_down` | C9 (`49c0203`) | `scenario: down J at +0 ms: expected to fire [], fired [PressKey(VIRTUAL_KEY(126))]` | C11 (`548d6ef`) |
| `engine::scenarios::three_sequence_bindings_fire_once_when_two_shapes_complete_in_one_key_down` | C9 (`49c0203`) | `scenario: down F13 at +0 ms: expected to fire [], fired [SwitchLanguage]` | C11 (`548d6ef`) |
| `engine::tests::a_sequence_and_a_chord_ask_nothing_of_the_foreground_for_an_unrelated_key` | C11 (`548d6ef`) | `panicked at src\engine\mod.rs:1103:13: the foreground was asked for although no binding with a when: matches this key` | C13 (`a8d370f`) |
| `engine::scenarios::a_false_when_neither_advances_nor_aborts_a_pending_sequence` | **pin**, green on C12 (`fd01e9a`) and on C13 (`a8d370f`) | red only under the scratch edit of the C13 proof | - |

## Gate results per commit

| Commit | Command | Result |
|---|---|---|
| C4 | `cargo test --locked --lib engine:: -- --skip properties` | `FAILED. 349 passed; 4 failed` |
| C6 | `cargo test --locked --lib -- --skip properties` | `FAILED. 1039 passed; 4 failed` |
| C7 | same | `ok. 1043 passed; 0 failed; 9 ignored; 14 filtered out` |
| C8 | same | `FAILED. 1043 passed; 2 failed; 9 ignored; 14 filtered out` |
| C9 | same | `ok. 1043 passed; 0 failed` |
| C10 | same | `FAILED. 1043 passed; 6 failed; 9 ignored; 14 filtered out` |
| C11 | `cargo test --locked` | `ok. 1063 passed; 0 failed; 9 ignored` (lib), `7 passed` (ipc), `0` doc tests |
| C12 | `cargo test --locked --lib -- --skip properties` | `FAILED. 1049 passed; 1 failed; 9 ignored; 14 filtered out` |
| C13 | `cargo test --locked` | `ok. 1065 passed; 0 failed; 9 ignored` (lib), `7 passed` (ipc), `0` doc tests |

## C13's pin proof (scratch edit, never committed)

The pin `a_false_when_neither_advances_nor_aborts_a_pending_sequence` has to be green on the tree before the
reorder as well. A scratch edit restored the pre-C13 arms in `src/engine/mod.rs` (the condition asked before
the shape); on that tree the two commands reported:

```text
cargo test --locked --lib a_false_when_neither_advances
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1073 filtered out

cargo test --locked --lib a_sequence_and_a_chord_ask_nothing
test engine::tests::a_sequence_and_a_chord_ask_nothing_of_the_foreground_for_an_unrelated_key ... FAILED
panicked at src\engine\mod.rs:1104:13: the foreground was asked for although no binding with a when: matches this key
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1073 filtered out
```

The scratch edit was reverted in the same step: the SHA-256 of `src/engine/mod.rs` is
`10265767C52211212AE75C4D0A55AE6086FD9B6AF4B405862B516BAFBED3A720` before the edit and after the revert, and
`git status --short` then listed only the five files C13 touches.

## Deviations from the cut, C1 to C13

- **C7** also updated `book/src/config/kinds.md` §7 (the flag bullet) and §8.2 item 2 (the sentence that extra modifiers still do not matter), `README.md:743-744` (the duplicate rule now counts the flag for `sequence` too), the module docs of `src/engine/sequences.rs` and `src/engine/matching.rs`, and the kinds header and the commented sequence example of `src/config/default_config.ron`. Each stated something the change made false; none goes beyond the semantics the cut assigns to C7.
- **C9** also updated the suppression paragraph of the `src/engine/chords.rs` module doc, which named the deleted completion mark.
- **C11** left the degenerate length-1 sequence completion as it was: it has no entry to move into `done`, and the loader requires at least two steps, so it is unreachable in production. The cut does not mention it.
- **C11** rewrote the `book/src/config/kinds.md` §8.3 warning into a note that states the new rule and kept its permalink, which C16 re-pins with the others.
- **C13** added one sentence to the candidates bullet of `book/src/config/matching.md` §16.2 (`:174`), a line the cut lists as touched without saying what to write there.

## Observations outside the cut (not fixed)

- Two `sequence` bindings with identical steps and different `allow_extra_modifiers` load without a duplicate warning and still share one pending entry keyed by steps; the entry does not record the flag, so on each key-down the first binding in check order whose step matches under its own flag feeds it and its action fires. The loader's duplicate rule compares the flag for every kind (`Binding::duplicates`, `src/data/binding.rs:207-214`): with equal flags it warns, with different flags it does not, both checked through `cfgcheck` in C16. The cut does not cover the shared entry.
- `src/engine/chords.rs` had LF endings in the working copy while the rest of the tree is CRLF; the committed blob is the same either way (`core.autocrlf=true`). The working copy was converted back to CRLF and the index restaged, after which `git status --short` printed nothing.

## Commits, C14 to C16

| # | sha | subject |
|---|---|---|
| C14 | `f60319a` | `Tests: one synthetic config for the KS-25 claim-by-key rule (FU-O1)` |
| C15 | `00b68d9` | `Tests: the manual checks of item 3.2 as ignored stubs` |
| C16 | `9a75363` | `Docs: re-pin the moved permalinks and the facts lines` |

`git rev-list --count ad57808..HEAD` is 16, `master` and `origin/master` are both `ad57808`, and the working tree is clean.

## Items, C14 to C16

- **FU-O1 / D8 (coverage, no red)** - `src/engine/properties.rs`: the tenth config `shared_key_groups`, appended last so the other configs keep their seeds, the scripted test `a_due_hold_and_a_waiting_tap_of_one_key_fire_in_one_step_with_their_own_tokens`, and one module-doc sentence. The pre-declared branch resolved in favour of keeping the config: on the parent tree with the new config all 15 property tests pass, so **FU-O2 is not filed**.
- **Manual checks M1-M3 (C15)** - `src/engine/scenarios.rs:6611-6648`: a `#[cfg(test)] mod manual_checks` at the end of the file with `m1_scrolllock_then_ctrl_s_switches_the_layout`, `m2_holding_scrolllock_and_typing_x_types_x` and `m3_scrolllock_then_ctrl_shift_s_opens_save_as`, each `#[ignore = "manual: ..."]` and each body only loading its config through `config::from_ron_str`. They were never run, by any command in this lane, and are reported as manual checks, never as passes.
- **The re-pin (C16)** - the six config pages, and `src/config/schema.rs:123` and `:134` for the two rustdoc examples of D9.

## Red-first ledger, C14 to C16

| Test | Tree | Red | Green |
|---|---|---|---|
| `engine::properties::tests::a_due_hold_and_a_waiting_tap_of_one_key_fire_in_one_step_with_their_own_tokens` | coverage: green on the parent, on C13 and on C14 | the pairing assertion is load-bearing: with a never-committed swapped expectation it reports `FAILED`, `left: [(20, 2), (20, 6)]`, `right: [(20, 6), (20, 2)]` | C14 (`f60319a`) |
| the three manual stubs of C15 | none: they never run | - | - |
| C16 | none: docs only | - | - |

## Gate results, C14 to C16

| Commit | Command | Result |
|---|---|---|
| C14 | `cargo test --locked` | `ok. 1066 passed; 0 failed; 9 ignored` (lib), `7 passed` (ipc) |
| C15 | `cargo test --locked` | `ok. 1066 passed; 0 failed; 12 ignored` (lib), `7 passed` (ipc) |
| C16 | `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo test --locked` | all green: `ok. 1066 passed; 0 failed; 12 ignored` (lib), `7 passed` (ipc), `0` doc tests |

The property net on C16: `cargo test --locked --lib properties` reports `ok. 15 passed; 0 failed; 0 ignored; 1063 filtered out; finished in 8.95s`. The press-symmetry net runs `2 * 10 * 556 = 11120` scripts against `2 * 9 * 556 = 10008` on `master`; its assertion is `>= 10_000`, so it stays green. No separate timing of the property tests on the parent was taken: the cut asks only for the pass/fail check of the pre-declared branch, which was run.

## C14's pairing proof (scratch edit, never committed)

The pairing assertion `consumed == [(CapsLock, s1), (CapsLock, s2)]` is the part of D8 the oracle cannot see, because the oracle re-pairs by the smallest press number. It was proved load-bearing with a scratch edit that swapped the expectation to `[(CapsLock, s2), (CapsLock, s1)]` and was never committed:

```text
FAILED
left: [(20, 2), (20, 6)]
right: [(20, 6), (20, 2)]
```

The SHA-256 of `src/engine/properties.rs` is `345FE7316689B25218991C2FE6ADB87C3521D7689311CCB14A08F9CDC48061F6` before the edit and after the revert.

## C16: how the re-pin was computed, and the two defects it had

**Method.** For every file a permalink points at, the hunks of `git diff -U0 f4c1fb6 ad57808 -- <file>` and `git diff -U0 ad57808 00b68d9 -- <file>` were read, and a line of the `f4c1fb6` numbering was mapped hunk by hunk; a line inside a changed hunk maps to "changed", which is what forced the hand-set ranges. Two mapper bugs were found and fixed before any range was trusted:

1. computing the cumulative shift as `(c + d) - (a + b)` per hunk is off by one for an insertion hunk (`-a,0`), which silently mis-mapped ranges: `matching.rs#L80-L82` came out as 99-101 instead of 98-100;
2. testing an optional regex group with `$Matches[2] -ne ''` reads an omitted hunk count as 0, because a non-participating group is `$null`, not `''`.

The mapper behind the final table accumulates `delta = delta + (d - b)` and tests `$null -ne $Matches[2]`. Every mechanical range was checked at both endpoints against the content at `00b68d9`. Eight ranges whose old lines lie inside a changed hunk were set by hand and read at `00b68d9`: `kinds.md` `sequences.rs#L145-L150` (the advance and its new deadline), `sequences.rs#L138-L140` (the expiry `retain`), `sequences.rs#L23-L27` (the suppression paragraph of the module doc), `chords.rs#L146-L158` (the fresh attempt and its window), `chords.rs#L113-L115` (the expiry `retain`), `chords.rs#L94-L96` (`chord_contains`), `known-issues.md` `sequences.rs#L1-L27` (the whole module doc) and `triggers-conditions.md` `mod.rs#L895-L960` (both arms, widened on purpose).

**Two defects in the re-pin, both fixed in C16 before it was committed.**

1. The visible `file:line` label of each re-pinned link still carried the `f4c1fb6` numbers. A scan of `book/src` and `README.md` at `ad57808` finds no link whose label disagrees with its anchor, so the 42 labels were set to their anchors. The scan after the fix reports, over the 137 anchored links of the six pages: 0 stale labels, 0 anchors beyond the end of their file, 0 inverted anchors, 42 links at `00b68d9`, 94 at `f4c1fb6` and one at `1dfd80a`, a historical citation of `kinds.md:173` that is pinned to that commit on purpose.
2. `matching.md` §15.1 pointed `src/data/binding.rs` at `#L153-L168`, a range a mechanical mapping had produced. The region never moved: the lane's only hunk in that file is a three-line replacement at line 115, and lines 156-171 are identical at `f4c1fb6` and at `00b68d9`. The anchor is `#L156-L171`.

## cfgcheck (the verification C16 carries)

The harness of `book/src/methodology.md` - the `cfgcheck` crate with its `src/main.rs` verbatim and `key-switch-rs = { path = "C:/projects/switch-rs" }` - was built at `<orch>/p3-3.2-seq-chord-matching/cfgcheck` with `--target-dir <orch>/p3-3.2-seq-chord-matching/cfgcheck-target`. It calls `logging::init()`, `config::reload` and `logging::flush()`, so it writes nothing and installs nothing. Output read with `2>&1`.

| File | What it is | Result |
|---|---|---|
| `src/config/default_config.ron` | the shipped template, whose comments C7 changed | `OK: 3 bindings`, the three lines the methodology documents |
| `ex/readme_examples.ron` | `README.md:407-420`, the only fenced `ron` block the lane changed, wrapped in `bindings: [ ... ]` | `OK: 4 bindings` |
| `ex/chord_allow_extra.ron` | `allow_extra_modifiers: true` on a chord | exit 1, ``binding #0 [Chord[F13+F14]]: `allow_extra_modifiers` applies only to `keys` and `sequence` bindings`` - the text `kinds.md` §7 and `errors.md` row 17 quote |
| `ex/sequence_allow_extra.ron` | the flag on a sequence | `OK: 1 bindings` |
| `ex/two_sequences_diff_when.ron` | the shape of the new `errors.md` §18.7 bullet | `OK: 2 bindings`, no `[WARN]` |
| `ex/two_chords_diff_when.ron` | the chord half of that bullet | `OK: 2 bindings`, no `[WARN]` |
| `ex/m1_m3.ron` | the config of M1 and M3 | `OK: 1 bindings` |
| `ex/m2.ron` | the config of M2 | `OK: 1 bindings` |
| `ex/two_sequences_same_steps_diff_flag.ron` | two sequences, same steps, different flags | `OK: 2 bindings`, no `[WARN]` |
| `ex/two_sequences_same_steps_same_flag.ron` | the same with equal flags | `OK: 2 bindings` and `[WARN] binding #1 [Sequence[F13 → F14]] duplicates binding #0 [Sequence[F13 → F14]]; remove one of them` |

The two manual-check configs load through the real loader here; the ignored stubs that load the same RON were never run. `mdbook build book -d <orch>/p3-3.2-seq-chord-matching/book` succeeds (`MDBOOK_EXIT=0`), with the preprocessor's known version warning.

## Book sync: the non-config pages, with file:line

All line numbers are at `9a75363`, the head of the lane. These pages are out of this lane's scope; the list is for the phase book sync.

- `book/src/architecture.md:247` - "**Chord.** The `when:` is checked first, and repeats are skipped." The condition is now asked only for a key-down of one of the chord's keys (C13).
- `book/src/architecture.md:248` - "A completed chord or sequence also records the keys whose key-ups it swallows ..." The completion mark is gone (C9).
- `book/src/architecture.md:381` - the fields of a pending entry; `fed_event` was added (C11).
- `book/src/architecture.md:462-468` - the Chord section; `:466` still says the seen keys "are recorded for a swallowed key-up".
- `book/src/architecture.md:473-479` - the Sequence section; `:476` still says `Completed` returns the last step's keys, `:477` that any other key-down removes the entry, `:479` that rollover completes a step and that a modifier aborts it, "both open until roadmap item 3.2".
- `book/src/architecture.md:490` - "`sequence` and `chord` bindings still evaluate theirs first, on every key-down that is not a repeat".
- `book/src/architecture.md:657` - "Sequence steps still use a subset test".
- The anchors the spec names, unchanged and still valid: `book/src/architecture.md:244-245`, `:416`, `:423-429`, `:440`, `:603`.
- `book/src/roadmap.md` - item 3.2 at `:721` (What `:723`, Why `:725`, Files `:727`, Acceptance `:729`, Status after Phase 0 `:731`); item 3.5 at `:762` (What `:764`, Status after Phase 1 `:772`); the F1 row at `:1029`. The spec's `:894-895` and `:991` do not point at 3.2/3.5 content at this head: `:894` is a code-signing row and `:991` is question 13 about the main thread's priority.
- `book/src/audit.md` - the summary rows of KS-15 at `:38` and KS-16 at `:39` ("Open: item 3.2"), and the status lines at `:424` (KS-15) and `:439` (KS-16). The page is pinned to `7cb3521`, so only the status lines change.
- `book/src/gaps.md:165` - the row "No longest match for overlapping gestures": it says the first binding's action does not reliably fire, which known issue 19 fixed, and it cites `src/hook/sequence_state.rs`, a file that no longer exists.

## The bench, for the tester

The command is the one documented at `src/bench.rs:10`:

```text
KS_BENCH_OUT=<file> KS_BENCH_LABEL=<label> cargo test --release --locked --lib bench::latency_bench -- --ignored --exact --test-threads=1
```

P is the branch at C1 (`e2ddae7`), H is `9a75363`. D10: the diagnostic probe on P first (R19w's key-down mean must exceed R19's), then H R19w key-down mean <= H R19 key-down mean + 0.1 us, each row the median of three run means, a difference inside the larger spread is a rerun or `NOT MEASURED` and never a pass; the R19 family's p99 <= 100 us; R1 may move down; R2-R18 within the CLAUDE.md rules; R20 is evidence only. The row is counted apart and never as a pass. The bench was not run in this lane: it is the tester's, and it needs a release build.

## Deviations from the cut, C14 to C16

- **C14** added one module-doc sentence to `src/engine/properties.rs` naming the tenth config; the cut lists the file as touched without saying what to write there.
- **C16** also set the visible `file:line` label of each of the 42 re-pinned links to its anchor. The cut says only that every permalink the lane moved is re-pinned; without the labels the pages would have shown `f4c1fb6` line numbers next to `00b68d9` links, which no page of `master` does.
- **C16** corrected one anchor (`matching.md`, `src/data/binding.rs`) that a mechanical mapping had moved although the region did not move.
- **C16** left the 94 anchored links the lane did not move at `f4c1fb6`, twelve of which point at a region that changed between `f4c1fb6` and `ad57808` and were therefore already stale on `master`: `errors.md` `loader.rs:466-649`, `:667-774`, `:466-526`; `known-issues.md` `keyboard_hook_callback.rs:425-430` (twice), `:322-334`, `:438-449`, `data/sequence.rs:200-202`, `:163-227`, `engine/gestures.rs:268-287`, `:291-349`; `structure.md` `schema.rs:30-85`. The cut scopes the re-pin to what the lane moved.
- **C16** widened the header link of `triggers-conditions.md` §12.4 to `mod.rs#L895-L960`, both arms, instead of one arm.

## Observations outside the cut, C14 to C16 (not fixed)

- The twelve already-stale permalinks listed above. They are not this lane's, and the lane leaves them as `master` has them.
- The `cfgcheck` harness, its examples and its target directory live under `<orch>/p3-3.2-seq-chord-matching/`; nothing of it is in the repository.

## Fix round 1

The reviewer's six findings (`review_r1.md`, CHANGES REQUESTED: Critical 0 / Important 2 / Minor 4) are answered in four follow-up commits on top of `9a75363`. Nothing was amended; `master` and `origin/master` are still `ad57808`. Line numbers are at `21b4d63`.

| Finding | Commit | What changed, and where |
|---|---|---|
| R1-I1 (Important) | `6fe2b90` | `book/src/config/errors.md:148` listed the loader's check as "`allow_extra_modifiers` on `sequence`/`chord`"; `src/config/loader.rs:499` rejects the flag for `BindingKind::Chord` only, so the clause now says `chord`. `book/src/config/errors.md:195`, the row of the duplicate warning, said the flag is compared "for `keys`"; `Binding::duplicates` (`src/data/binding.rs:207-214`) compares it for every binding whatever its kind, and only `keys` and `sequence` bindings can set it, so the row now says that. Both lines were replaced one line for one line, so nothing below them moved. |
| R1-I2 (Important) | `6fe2b90` | `book/src/config/README.md:43` said the flag is "`keys` only"; it now says `keys` and `sequence`, with a load error on `chord`. The orchestrator widened the lane's touch set to that one line. |
| R1-M1 (Minor) | `da3ff0f` | `src/bench.rs:850` still called this lane's gate "R19w's p50 against R19's"; it now says "R19w's key-down mean against R19's", which is what D10 replaced it with and what the paragraph at `src/bench.rs:146-150` already said. Comment only: no bench logic, no row and no threshold changed, and the file keeps its 2154 lines. |
| R1-M2 (Minor) | `0518996` | Documentation only, the reviewer's second option. One bullet at `book/src/config/errors.md:295`, next to the different-`when` bullet of section 18.7, and one bullet at `book/src/config/kinds.md:90`, in section 8.3: two `sequence` bindings with the same steps and different `allow_extra_modifiers` are not duplicates (the rule compares the flag for every kind), they load without a warning and still share the one pending entry, and the second binding is consulted only for a key-down the first one did not feed, so an abort of the first can leave the second's action unrun for that sequence. No loader warning and no engine change: whether the owner wants the warning is open question 2 of the review, which is the orchestrator's to route. |
| R1-M3 (Minor) | none | Not this lane's: rows 17-19 of `book/src/config/known-issues.md` keep the branch name until the merge step, which replaces it with the merge commit's link. The finding itself says so. |
| R1-M4 (Minor) | `5915470` | `book/src/glossary.md:55`, `book/src/overview.md:24` and `book/src/roadmap.md:1029`, one line each and nothing else on those pages: the flag is `keys` and `sequence` with a load error on `chord`, and the roadmap's F1 row is Closed, says the mark is deleted and reads "done in 3.2". |

Gate before each of the four commits: `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings` and `cargo test --locked` all exit 0, with 1066 passed / 0 failed / 12 ignored in the lib, 7 passed in `tests/ipc_roundtrip.rs`, 0 in `swch` and no doc tests.

## Fix round 1, tester findings

`test_r1.md` is RED on two counts. Both are closed with `Tests:` commits: test-only, no engine, gesture or executor change. The test bodies are the tester's probes (`probes.rs.txt`), under the names below.

**1. `engine::scenarios::a_later_step_does_not_match_with_a_modifier_only_step_0_names`** (`src/engine/scenarios.rs:1762`, commit `425e3bf`, tester finding F1, mutation O2)

- What it pins: the exact-modifier rule at the next step of a pending entry, which the lane's red-first pins cover only at step 0. The steps `Ctrl+F13` then `S` do not complete while Ctrl, which only step 0 names, is still held: the entry is reset and `S` passes.
- Mutation that makes it red, applied temporarily and never committed: `src/engine/sequences.rs:146`, the next-step call `combo_matches(&steps[next_step], key_down.vk, held, allow_extra_modifiers)` passes `true` instead.
- Red output: `test result: FAILED. 1066 passed; 1 failed; 12 ignored`, the only failure being the new test, with `scenario: down S at +0 ms: expected the event to be passed, it was suppressed`.
- Restore: `git checkout -- src/engine/sequences.rs`; the SHA-256 is back to `005D81CCE251D2B3059AF4B0107F36BF077514419222784C5B9848423F550FFF`, `git diff --exit-code` returns 0 and the whole suite is green.

**2. `engine::scenarios::held_hold_binding_with_repeating_action_fires_once_when_one_repeat_is_followed_by_quiet`** (`src/engine/scenarios.rs:3585`, commit `21b4d63`, tester finding F2, mutation L2)

- What it pins: the Hold arm of the item-1.1 leak form. The tree's Hold pin sends ten repeats 33 ms apart, so a re-armed term is always replaced before it can fire; one repeat and then quiet leaves it free, which is what a slow auto-repeat rate does.
- Mutation that makes it red, applied temporarily and never committed: the group guard `if !was_repeat {` in `src/engine/mod.rs:815` becomes `if !was_repeat || winner.as_ref().is_some_and(|w| w.repeats() && matches!(w.trigger(), Trigger::Hold(_))) {`, with the tester's scratch accessors `Winner::repeats` and `Winner::trigger` added to `src/engine/winner.rs`.
- Red output: `test result: FAILED. 1068 passed; 1 failed; 12 ignored`, the only failure being the new test, with `scenario: expected the scenario to fire [PressKey(VIRTUAL_KEY(8))] in total, it fired [PressKey(VIRTUAL_KEY(8)), PressKey(VIRTUAL_KEY(8))]`.
- Restore: both files reverted with `git checkout`; their SHA-256 values are back to `392C295320B304DEF28D94563A59CFD9CB7BDC59798B7E39E6D9B70DA5D76C85` and `10265767C52211212AE75C4D0A55AE6086FD9B6AF4B405862B516BAFBED3A720`, `git diff --exit-code` returns 0 and the whole suite is green.

**3. `engine::scenarios::a_repeat_inside_the_double_tap_window_does_not_restart_it`** (`src/engine/scenarios.rs:3608`, commit `21b4d63`, tester finding F2, mutation L3)

- What it pins: the DoubleTap arm of the same leak form. A repeat inside the term is not a second press, so the window the key-down opened still closes at +600 ms and a press at +700 ms fires nothing.
- Mutation that makes it red, applied temporarily and never committed: the same guard with `Trigger::DoubleTap(_)` and the same two scratch accessors.
- Red output: `test result: FAILED. 1068 passed; 1 failed; 12 ignored`, the only failure being the new test, with `scenario: down F13 at +700 ms: expected to fire [], fired [PressKey(VIRTUAL_KEY(8))]`.
- Restore: as for the Hold pin.

Each proof was run twice, once on the content as first written and once again after two cosmetic fixes (a missing blank line before a section header, and a stray blank line inside the neighbouring test that `cargo fmt --check` caught), so the red output above is the output of the committed tree. No mutated file was ever staged or committed; the raw log is `<orch>/p3-3.2-seq-chord-matching/logs-dev-fix-r1-mutations.txt`.

F2's two pins are on this branch although the finding is about the tree: the guard they pin is the one the lane's item-1.1 carry-over relies on, and the tester asked for a `Tests:` commit. The engine was not touched, so no behaviour changed.

### The checks after the last commit

- Gate at `21b4d63`: `cargo fmt --check` exit 0, `cargo clippy --all-targets --locked -- -D warnings` exit 0, `cargo test --locked` exit 0 - lib 1069 passed / 0 failed / 12 ignored, `tests/ipc_roundtrip.rs` 7 passed, `swch` 0, doc tests 0.
- Permalinks: over the 21 pages of `book/src` there are 1346 `blob/<sha>/<path>#L..` links, 1268 of them with a `file:line` label, and 0 labels disagree with their anchor. The files this round changed are `book/src/config/README.md`, `book/src/config/errors.md`, `book/src/config/kinds.md`, `book/src/glossary.md`, `book/src/overview.md`, `book/src/roadmap.md`, `src/bench.rs` and `src/engine/scenarios.rs`. Only two permalinks point into any of them: `book/src/glossary.md:339` (`src/bench.rs#L1-L30`) and `book/src/roadmap.md:610` (`src/bench.rs#L82-L90`), both at `f4c1fb6`, and both ranges lie above the two comment lines `src/bench.rs:850-851` that were reworded in place, so they map to the same lines in the current tree. No permalink anywhere in the book points into `src/engine/scenarios.rs`, no page cites a line of that file, and no permalink is pinned at a sha of this round: the book cites `00b68d9`, `1dfd80a`, `20af28d`, `6d67816`, `7cb3521`, `bf549c0` and `f4c1fb6`.
- `mdbook build book -d <orch>/p3-3.2-seq-chord-matching/book`: exit 0, with the known mdbook-mermaid version warning.
- `cfgcheck`: not run, because no published RON example changed; the round's diff has no `.ron` file and no fenced `ron` block.
- The bench was not rerun: the tester's D10 gate passed on `9a75363` and this round changes no bench logic, row or threshold.

## Fix round 2

`review_r2.md` is APPROVED (Critical 0 / Important 0 / Minor 1) and the tester's round 2 is GREEN at `21b4d63`, so this round is documentation only: one commit `956c2c9`, "Docs: who owns a shared entry's action, and the flagged wait (R2-M1)", 2 files, 4 insertions, 4 deletions. Nothing was amended and no engine file changed.

**R2-M1, who owns the action of a shared entry.** Traced in `Sequences::on_key_down`: the action is stored only when the entry is created (`src/engine/sequences.rs:196`, `action: action.clone()`), the advance path never replaces it, and the completion takes the stored one (`src/engine/sequences.rs:157-158`, `std::mem::replace(&mut done.action, ...)`), which the engine pushes at `src/engine/mod.rs:926-928`. With two `sequence` bindings on the same steps that differ only in `allow_extra_modifiers`, Shift+F13 starts the entry under the flagged binding - the unflagged one fails its exact-modifier rule at step 0 and changes nothing - and a plain `S` is completed by the unflagged one, so the flagged binding's action runs. `Chords::on_key_down` does the same: `action: action.clone()` at the fresh start, `done.action` on completion.

- `book/src/config/kinds.md:93`, the note of section 8.3: "starts or advances it, and its action is the one that runs" is gone. The note now says that the action that runs is the one of the binding that **started** the entry, whatever binding advances or completes it, because the entry keeps the action it was created with, and that two bindings with the same steps and different `when` conditions, or with different `allow_extra_modifiers`, run one action per completed sequence, the starter's: a binding that fails step 0 under its own `when` or its own flag can still be the one that completes the entry, and then the other binding's action is what runs.
- `book/src/config/errors.md:294`, the different-`when` bullet of section 18.7: "only the first binding whose `when` holds runs its action" is replaced by the same rule for a pending entry or a chord attempt, and the case of a `when` that turns true only at a later key-down is named.
- `book/src/config/kinds.md:148`, section 9.2 item 8, the chord twin: it carried the same wrong owner ("starts, continues or completes it, and its action is the one that runs") and is cited by the `errors.md` bullet above, so it now names the starter's action. This is the one sentence outside the two the brief named; without it the rewritten bullet would contradict the page it cites.

**The flagged wait, section 8.2 item 6.** The wait branch at `src/engine/sequences.rs:169-175` waits for any modifier key-down when the binding sets `allow_extra_modifiers` (`names_modifier(...) || allow_extra_modifiers`), and `matching::combo_matches` skips the exact-modifier test for a flagged binding; that is the rule `cut.md` question 4 states, and the code was not changed. `book/src/config/kinds.md:79` now ends with the flagged case: with `allow_extra_modifiers: true` the wait is wider and the reset narrower, any modifier key-down that does not match the next step waits even when the next step does not name it, such a modifier still does not count as the step, and in the sided example RShift waits as well. The review's open question 6 is closed by this clause.

**The checks after the commit.** `cargo fmt --check` exit 0, `cargo clippy --all-targets --locked -- -D warnings` exit 0, `cargo test --locked` exit 0: lib 1069 passed / 0 failed / 12 ignored, `tests/ipc_roundtrip.rs` 7 passed, `swch` 0, doc tests 0. The delta `21b4d63..956c2c9` touches only `book/src/config/kinds.md` and `book/src/config/errors.md`: no source file, no `.ron` file and no fenced `ron` block, so `cfgcheck` was not run. Over the 21 pages of `book/src` the 1346 `blob/<sha>/<path>#L..` links still show 0 labels disagreeing with their anchors, no link points into a file this round changed and none is pinned at a sha of this round; both pages keep their line count, so no anchor moved. `mdbook build book -d <orch>/p3-3.2-seq-chord-matching/book`: exit 0, with the known mdbook-mermaid version warning. The twelve permalinks already stale on `master`, the other non-config pages and the engine were not touched, and the bench was not rerun.

DONE