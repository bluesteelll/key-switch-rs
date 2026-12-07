ACCEPT

# Results: lane p3-3.2-seq-chord-matching (roadmap item 3.2)

Verdict: **ACCEPT**. Merge candidate: branch `fix/sequence-chord-matching`, HEAD
`956c2c9881f045ac9e8828c0fa01a6bdc1488203`, base `master` = `origin/master` =
`ad578082cf0479dab67212c5b1b358ce0ed35e9f`.

Scope of this report: the lane as it stands on disk, judged against the approved
cut (`cut.md`, revision 3, D1-D10), the binding rulings (`rulings.md`), the accepted
critique findings (`critique_r3.md`), the roadmap item 3.2 and the two lines of item
3.5 the lane carries. Everything below is backed by a command I ran, a file:line I
read, or a test name in the lane's own reports (quoted as such).

## 1. The merge candidate, as I measured it

| Fact | Value | How I checked it |
|---|---|---|
| Repository | `C:\projects\switch-rs` | the checkout this brief names |
| Branch | `fix/sequence-chord-matching` | `git status --short --branch` -> `## fix/sequence-chord-matching` |
| HEAD | `956c2c9` | `git rev-parse HEAD` -> `956c2c9881f045ac9e8828c0fa01a6bdc1488203` |
| base `master` | `ad57808` | `git rev-parse master` -> `ad578082cf0479dab67212c5b1b358ce0ed35e9f` |
| `origin/master` | `ad57808` | `git rev-parse origin/master` -> the same sha |
| Commits over `master` | 23 | `git log --oneline master..HEAD` -> 23 lines: 16 implementation commits (C1-C16), 6 fix-round-1 commits, 1 fix-round-2 documentation commit |
| Working tree | clean | `git status --short` printed nothing but the branch line |
| Diff vs `master` | 24 files, +1766 / -400 | `git diff --stat master..HEAD` |
| Merged or pushed | no | `master` == `origin/master`, so the base has not moved and no merge exists |

Every fact the brief states about the candidate is confirmed. The commit map matches
the cut's C1-C16: `e2ddae7` (C1, bench), `1252626` (C3), `be347e2` (C5), `4a15fe6`
(C7), `49c0203` (C9), `548d6ef` (C11), `a8d370f` (C13), `f60319a` (C14), `00b68d9`
(C15), `9a75363` (C16), then `6fe2b90`, `5915470`, `da3ff0f`, `0518996` (fix round 1),
`425e3bf`, `21b4d63` (tester fix round 2) and `956c2c9` (documentation, R2-M1).

### 1.1 The gate, measured by me on 956c2c9

| Command | Exit | Result |
|---|---|---|
| `cargo fmt --check` | 0 | no output |
| `cargo clippy --all-targets --locked -- -D warnings` | 0 | `Finished dev profile ...`, no warning |
| `cargo test --locked` | 0 | lib `1069 passed; 0 failed; 12 ignored; 0 measured; 0 filtered out`; `tests/ipc_roundtrip.rs` `7 passed; 0 failed`; `swch` `0 passed`; doc tests `0 passed` |
| `mdbook build book -d C:\projects\tmp\ks-orch\p3-3.2-seq-chord-matching\book` | 0 | `HTML book written to ...`, with the known mdbook-mermaid version warning (0.5.0 preprocessor, 0.5.4 mdbook) |

The gate agrees with the developer's record (`impl.md:391`) and the tester's record
(`test_r1.md`, `test_r2.md`) to the test: both report fmt 0, clippy 0, lib 1069
passed / 0 failed / 12 ignored, ipc 7, swch 0, doc 0, mdbook 0. **There is no
disagreement to report.** The gate is clean on the merge candidate.

Counts against `master` (`git grep -h '#\[test\]'` and `git grep -h '#\[ignore\]'`
over `src`):

| Measure | `master` | HEAD |
|---|---|---|
| `#[test]` attributes | 1042 | 1073 (+31) |
| `#[ignore]` tests | 9 | 12 (+3: the C15 manual stubs M1-M3) |
| lib tests run | - | 1081 (1069 passed + 12 ignored) |

The test count is above `master`, so the "not below master" rule holds without a
reason being owed. The twelve ignored tests, listed with `cargo test --locked --
--list --ignored` (list only; none was run, by any agent):

```
bench::latency_bench
core::executor::tests::the_win32_runner_opens_a_url
core::executor::tests::the_win32_runner_types_a_text
engine::scenarios::manual_checks::m1_scrolllock_then_ctrl_s_switches_the_layout
engine::scenarios::manual_checks::m2_holding_scrolllock_and_typing_x_types_x
engine::scenarios::manual_checks::m3_scrolllock_then_ctrl_shift_s_opens_save_as
hook::ipc_server::tests::hold_the_daemon_pipe_name_for_a_manual_start
hook::keyboard_hook_callback::tests::the_menu_mask_key_is_inserted_into_the_input_stream
platform::desktop::tests::input_is_on_this_desktop_while_a_human_uses_it
platform::focus::tests::a_save_as_dialog_reads_as_a_dialog_with_a_focused_control
platform::foreground::tests::the_foreground_cache_names_the_focused_notepad
system::registry::tests::live_registry_with_the_language_hotkey_not_assigned_has_no_combination
```

Three of them are this lane's (M1-M3). The other nine are the earlier phases'.

### 1.2 Invariants I checked against the diff, not against the reports

| Invariant | Verdict | Evidence |
|---|---|---|
| Hook callback untouched | yes | `git diff --stat master..HEAD` lists no file under `src/hook/`, `src/core/`, `src/platform/`, `src/logging/`, `src/ipc.rs` or `src/system/` |
| No new `unsafe` | yes | the single `unsafe` match in the whole source diff is the `#![forbid(unsafe_code)]` attribute being re-emitted in `src/engine/mod.rs`; no `unsafe` block was added |
| No new dependency | yes | no `Cargo.toml` and no `Cargo.lock` in the diff |
| Sentinel untouched | yes | no `src/core/constants.rs` in the diff; the lane synthesises no input |
| No new shared state or atomics | yes | the new fields (`fed_event`, `done`, `last_event`) are engine-local plain data inside `Engine`; no `static mut`, no `RefCell`, no `Mutex`, no new atomic ordering to argue |
| Engine purity | yes | `src/engine` keeps `#![forbid(unsafe_code)]`; the lane adds no Win32 call, no clock and no thread |
| Hot path | see section 4 | no allocation, lock, blocking call, timer or wake-up added |

## 2. The requirements D1-D10, judged on the delivered tree

Each row states the requirement, my verdict (met / partly met / not met) and the
evidence. Where a requirement is load-bearing I looked at the code or the test, not
at a report.

### D1 - one step predicate, the `keys` rule applied to steps (KS-15): **met**

- `src/engine/sequences.rs` calls `combo_matches(&steps[next_step], key_down.vk,
  held, allow_extra_modifiers)` in both the pending branch and the fresh-start
  branch; `combo_matches` (`src/engine/matching.rs`) is
  `is_trigger_key(combo, pressed) && keys_down(combo, held) && (allow_extra_modifiers
  || held.modifiers() == combo.modifiers())`. The rule is written once and shared
  with `keys` bindings, as D1 demands.
- The signature is the cut's: `Sequences::on_key_down` takes `self`, `key_down`,
  `held`, `action`, `steps`, `max_gap`, `allow_extra_modifiers` - seven parameters
  including `self`, clippy's default threshold, margin zero, and no
  `#[allow(clippy::too_many_arguments)]` anywhere under `src` (clippy exit 0 with
  `-D warnings` confirms the count is legal).
- The timer token is per arm, as the round-2 ruling required: the shape modules
  report `Advanced { due, entry }` / `Started { due, entry }` and the engine stores
  the number with `set_token(entry, seq)` (`src/engine/sequences.rs`,
  `src/engine/chords.rs`, called at `src/engine/mod.rs:920` and `:949`), while
  `Ids::next_seq()` is taken inside each arm, where `master` takes it.
- The regression tests exist and are named in the code: `engine::sequences::tests::
  sequence_completes_on_rollover_of_unrelated_key`,
  `an_unrelated_key_does_not_rearm_a_pending_entry`,
  `a_step_does_not_match_with_an_unnamed_modifier_held`,
  `engine::scenarios::a_rollover_key_does_not_complete_a_sequence`,
  `a_rollover_key_does_not_rearm_a_sequence`,
  `an_unnamed_modifier_held_before_step_0_stops_the_sequence`,
  `a_later_step_does_not_match_with_a_modifier_only_step_0_names`.

### D2 - the modifier wait (KS-16): **met**

- `src/engine/sequences.rs` has the `Waiting` outcome and reaches it only when
  `ModifierSet::ALL.contains(key_down.vk) && (names_modifier(&steps[next_step],
  key_down.vk) || allow_extra_modifiers)`. `names_modifier` (`src/engine/matching.rs`)
  is `key.modifier().is_some() && key.accepts(vk)`, so it is sided.
- The wait moves nothing: the branch writes only `fed_event`, never `expires_at`,
  and the `Waiting` arm in `src/engine/mod.rs` asks for no timer, so the entry's own
  timer still drops it and a modifier held for ever cannot keep it alive.
- The asymmetry the ruling demanded is stated in the book (`book/src/config/kinds.md`
  section 8.2 item 6): the wait is sided and narrower than the match, and with
  `allow_extra_modifiers` the wait is wider and the reset narrower.
- Pins: `engine::scenarios::a_sided_wait_does_not_survive_the_other_side_of_the_family`
  (reads `LShift` then `RShift` for `["F13","LShift+F14"]`, asserts F14 passes and
  nothing fires), `engine::sequences::tests::a_key_of_a_modifier_only_step_waits`,
  `engine::scenarios::a_modifier_press_on_a_later_step_waits`,
  `ctrl_released_and_pressed_again_between_steps_completes`.

### D3 - `allow_extra_modifiers` loads on `sequence`, stays an error on `chord` (Breaking): **met**

- `src/config/loader.rs` rejects the flag only for `BindingKind::Chord` and its
  message is `` `allow_extra_modifiers` applies only to `keys` and `sequence` bindings ``.
- The loader test is renamed and asserts the three cases: `config::loader::tests::
  allow_extra_modifiers_is_only_for_keys_and_sequence_bindings` (loads on `keys`,
  loads on `sequence`, error on `chord`).
- The rustdoc of the field was updated in `src/config/schema.rs` and
  `src/data/binding.rs`, as D3's table required.

### D4 - chords keep matching whatever modifiers are held: **met**

- `Chords::on_key_down` guards only with `chord_contains(keys, key_down.vk)`, no
  modifier rule, no flag, no wait; the flag stays a load error on `chord`.
- `engine::scenarios::unsided_shift_in_a_chord_fires_for_either_side` and
  `engine::chords::tests::unsided_shift_chord_completes_with_either_shift` stay green
  in the suite I ran.

### D5 - F1 of item 2.3, delete the completion mark and the two key lists: **met**

- `git grep mark_completed` finds nothing under `src` at HEAD (the reviewer's round-2
  check found two hits on `master`); `src/engine/keys.rs` lost 41 lines; the two
  marking loops are gone from `src/engine/mod.rs`; `last_step_keys` and the chord
  `keys` list are gone with the outcomes.
- The consequence the ruling required is stated, not assumed: `book/src/config/kinds.md`
  section 8.2 item 5 and section 9.2 item 4 say a key with no record keeps what the
  bindings ask, and `src/engine/sequences.rs`'s module doc says a completed
  sequence no longer marks any key-up as swallowed.
- Pins: `engine::scenarios::a_completed_chord_leaves_a_key_with_no_record_alone` and
  `a_completed_chord_does_not_swallow_the_repeat_of_a_swallowed_repeat` (the latter
  added in fix round 1, `21b4d63`).

### D6 - `when:` asked after the match, for `sequence` and `chord`: **met**

- `src/engine/mod.rs`: the sequence arm reads `was_repeat ||
  !self.sequences.would_consult(&key_down, steps)` and only then
  `binding.condition.evaluate(&foreground)`; the chord arm reads `was_repeat ||
  !matching::chord_contains(keys, key_down.vk)` and only then the condition.
- `Sequences::would_consult` is pure and short-circuits: `!steps.is_empty()`, then
  `is_trigger_key(&steps[0], key_down.vk)` or a pending entry for `steps`, then the
  fed-once rules.
- The red is real and was caught by the mutation: the tester's mutation O4 (the
  `when:` asked before the shape can change) is caught by
  `engine::tests::a_sequence_and_a_chord_ask_nothing_of_the_foreground_for_an_unrelated_key`
  and by nothing else (`test_r2.md`).

### D7 - one key-down feeds one shape once (known issue 19): **met**

- `Sequences` and `Chords` each carry a `done: Vec<...>` cleared by `begin_key_down()`
  at the top of every key-down (`src/engine/mod.rs:805-806`), and the entries are
  moved into `done` on completion, so no allocation and no shape lost.
- `Ids::next_event()` gives the per-key-down number (`src/engine/mod.rs:801`),
  `fed_event` is stored on start, advance and wait, and `already_fed` refuses a
  second binding with the same shape.
- The three-binding reds exist and are load-bearing: `engine::scenarios::
  three_chord_bindings_fire_once_when_two_shapes_complete_in_one_key_down` and
  `three_sequence_bindings_fire_once_when_two_shapes_complete_in_one_key_down`,
  plus `two_bindings_with_the_same_steps_complete_once`,
  `two_sequence_bindings_with_the_same_steps_fire_the_first_once` and
  `a_chord_bound_twice_fires_once`.

### D8 - FU-O1, the oracle needs no binding identity in its claim: **met**

- The tenth config `shared_key_groups` is appended last in `CONFIGS`
  (`src/engine/properties.rs`), as the cut required, so the other configs keep their
  seeds.
- The scripted test `a_due_hold_and_a_waiting_tap_of_one_key_fire_in_one_step_with_their_own_tokens`
  asserts the three things D8 names: the oracle's invariant (no identity consumed
  twice, `consumed.len()` equals the marker fires per step), that the shape was
  reached (one step with two marker fires, two identities naming `VK_CAPITAL` with
  different `seq`), and the pairing (`consumed == [(VK_CAPITAL, s1), (VK_CAPITAL,
  s2)]`), which fails on a swap.
- The pre-declared branch resolved in favour of keeping the config: all 15 property
  tests are green on the parent with the new config, so FU-O2 was not filed
  (`impl.md:221`).

### D9 - bookkeeping and documentation: **met, with one exception**

- `CHANGELOG.md` carries the `### Changed` entry under `## [Unreleased]` for the
  `when:` reorder and the `**Breaking:**` entry for the exact modifiers and the flag
  on `sequence`, with the loader's new message quoted; the `### Fixed` section
  carries KS-15, KS-16, F1 of item 2.3 and known issue 19, each with its test names.
- `README.md` agrees with the code at the flag row, the two kind rows, the
  restrictions list and the feature list.
- `src/config/default_config.ron` agrees at the kinds header, the flag note and the
  commented sequence examples.
- The book agrees: `book/src/config/kinds.md` section 8.1 (the loader error), section
  8.2 items 2 and 6, section 8.3, section 9.2 items 4 and 8; `known-issues.md` rows
  17-19; `errors.md`; `structure.md`; `matching.md` section 16.2;
  `triggers-conditions.md` section 12.4.
- **Exception, finding 1 below:** the older `### Added` bullet of the same file
  (`CHANGELOG.md:40-42`) still says the flag "is a load error on `sequence` and
  `chord` bindings", which the lane made false.

### D10 - the bench gate this lane carries, and R20: **met as reported**

- The inherited vacuous gate was replaced as D10 prescribes: `src/bench.rs` splits
  the key-down samples of R19 and R19w by parity and writes one extra line per row;
  the gate is now the key-down mean against the key-down mean.
- The numbers are the tester's (`test_r1.md`, section 4.2), quoted, not re-measured
  by me: the diagnostic probe on P shows R19w key-down 2.518 us against R19 0.358 us,
  outside the larger spread, so the row shows the cost it must show; on H the gate
  holds (0.318 us against 0.331 us + 0.1 us), the difference sits inside the spread,
  the whole session was rerun, and the rerun gives the same picture (0.320 us against
  0.327 us). The R19 family p99 is at most 0.8 us against the 100 us budget.
- R20 is evidence only and gates nothing.

## 3. The red-first discipline and the pins

### 3.1 What I could confirm myself

| Question | Answer | Evidence |
|---|---|---|
| Are the named tests present in the tree? | yes | every test name I checked exists at the line I cite below |
| Are the pins green on the clean tree? | yes | they are in the suite I ran: lib `1069 passed; 0 failed`; the tester ran each new pin alone on the clean tree with `--exact` (`test_r2.md`, section 3) |
| Do the pins assert what their names say? | yes, I read the bodies | see 3.2 |
| Does any test encode a bug as expected behaviour? | no test I read does | see 3.3 |
| Are the reds real? | yes, per the tester's red-first runs and the mutation sweep | the sweep is the tester's, not mine - I did not re-run it, because it needs edits under `C:\projects\switch-rs`, which this role forbids |

### 3.2 The pins I read in the source

`engine::scenarios::a_sided_wait_does_not_survive_the_other_side_of_the_family`
(`src/engine/scenarios.rs`): config `steps: ["F13", "LShift+F14"]`; F13 down
suppressed, LShift down passed, RShift down passed, F14 down passed, nothing fired.
It fails if the wait is widened to the other side of the family, because then the
entry survives RShift and F14 completes the step. Its own comment says it is a pin,
not a red, and the cut says the same - correct bookkeeping.

`engine::scenarios::a_later_step_does_not_match_with_a_modifier_only_step_0_names`
(added by the tester in `425e3bf`): config `steps: ["Ctrl+F13", "S"]`; Ctrl down
passed, F13 down **suppressed** (so the entry exists), F13 up suppressed, S down
**passed** and nothing fired. The two opposite assertions close the two ways the
test could pass for the wrong reason: the F13 key-down proves the entry was started,
and the S key-down proves the step did not match. The tester recorded it red under
mutation O2 (`src/engine/sequences.rs:146` passing `true` for the next step):
`scenario: down S at +0 ms: expected the event to be passed, it was suppressed`
(`test_r2.md`, section 3.1). This is the pin the tester asked for in round 1 (O2),
and it closes the gap that made the round-1 verdict RED.

`engine::scenarios::an_unnamed_modifier_held_before_step_0_stops_the_sequence`:
config `steps: ["F13", "Ctrl+S"]`; Ctrl down, F13 down, S down all pass and
nothing fires. It pins the exact-modifier rule at step 0 and is the red that
replaced the green-on-`master` test the round-1 ruling rejected.

`engine::scenarios::an_unnamed_modifier_breaks_a_later_step`: config `steps:
["F13", "Ctrl+S"]`; after F13, LShift down, S down passes and nothing fires.
This asserts the owner decision (exact modifier families), not a defect: the step
names Ctrl only, LShift is held, so the step does not match and the entry is reset.
The file and the cut both declare it coverage, not a red, and it is green on
`master` as the cut states.

`engine::scenarios::a_later_step_does_not_match_with_a_modifier_only_step_0_names`,
`a_sided_wait_does_not_survive_the_other_side_of_the_family`,
`a_completed_chord_leaves_a_key_with_no_record_alone`,
`a_completed_chord_does_not_swallow_the_repeat_of_a_swallowed_repeat`,
`a_sequence_and_a_chord_ask_nothing_of_the_foreground_for_an_unrelated_key` and
`a_false_when_neither_advances_nor_aborts_a_pending_sequence` all exist at the lines
I cite in section 2; the three-binding tests are at `src/engine/scenarios.rs` in the
known-issue-19 block, and the D8 scripted test is at `src/engine/properties.rs`.

### 3.3 The one deviation, and its proof

The round-2 ruling I1 asked for a red that fails on `master` for a behaviour
`master` already has (the per-arm timer token). The critic owned the unsatisfiable
wording (`critique_r3.md`, "Recommendation on the I1 deviation") and the orchestrator
ruled that the two deadline tests are **pins**, proved red once with a never-committed
scratch edit (`rulings.md`, "Rulings on the round-3 critique").

The proof is on disk, as R3-I1 demanded: `impl.md` has the section "C3's scratch-edit
proof", the scratch diff against C3, the two failure messages, the note that the edit
was reverted with `git checkout --` and that the working tree is clean afterwards, and
the two tests are entered in the ledger as **pins**, not as reds. The same discipline
was applied twice more: the C13 pin proof and the C14 pairing proof (a swap of the
two identities fails the pairing assertion). So the lane has one fix that lands
without a committed red, and that fix has a written, reproducible proof. I accept the
deviation.

### 3.4 The mutation sweep (the tester's evidence, quoted)

`test_r2.md`, section 2: nine mutations applied one at a time, the touched files
restored with `git checkout --`, the SHA-256 of every touched file compared with its
value before the mutation and `git diff --exit-code` run after each. The result
reported is `RESTORED_HASH_EQUAL=True GIT_DIFF_EXIT=0` after each of the nine, with
an empty `git status --short`.

| # | Mutation | Caught by |
|---|---|---|
| L1 | the group guard leaks the repeat flag (Tap arm) | `deferred_sequence_and_chord_bindings_never_fire_on_auto_repeat` and `tap_held_past_its_term_with_auto_repeat_fires_nothing_on_release` |
| L2 | the same leak, Hold arm | `held_hold_binding_with_repeating_action_fires_once_when_one_repeat_is_followed_by_quiet` (new pin) |
| L3 | the same leak, DoubleTap arm | `a_repeat_inside_the_double_tap_window_does_not_restart_it` (new pin) |
| L4 | the sequence arm's repeat guard | `a_repeat_of_a_sequence_step_does_not_count_as_the_next_step` |
| L5 | the chord arm's repeat guard | `repeats_of_both_chord_keys_do_not_complete_the_chord_again` |
| O1 | the modifier wait never happens | `sequence_modifier_press_aborts_pending` and five more |
| O2 | a later step drops the exact-modifier rule | `a_later_step_does_not_match_with_a_modifier_only_step_0_names` (new pin) |
| O3 | the fed-once rule 2 is dropped | `two_bindings_with_the_same_steps_complete_once` and 22 more |
| O4 | the `when:` of a sequence is asked before the shape can change | `a_sequence_and_a_chord_ask_nothing_of_the_foreground_for_an_unrelated_key` |

Nine of nine caught, each by the test named for it; the three that escaped in round 1
(L2, L3, O2) are now caught by exactly the new pin written for each and by nothing
else in the suite. Every claimed KS id has a test that fails on the old code: KS-15
(L4, O2, the rollover tests), KS-16 (O1), F1 of item 2.3 (the chord tests), known
issue 19 (O3). **No claimed KS id lacks a regression test.**

## 4. The hot path and the bench

The owner's binding rule: the key-to-action path is the top non-functional priority;
every cut states its effect on that path, and added delay there is a defect unless
the cut justifies it and the orchestrator accepts it.

### 4.1 What the lane adds per key-down

| Per key-down | Cost | Allocation / lock / Win32 / timer |
|---|---|---|
| `Ids::next_event()` | one `wrapping_add` | none |
| `Sequences::begin_key_down()` and `Chords::begin_key_down()` | two `Vec::clear()` calls: two length stores, capacity retained | no allocation |
| per `sequence` binding, unrelated key-down | one `is_trigger_key` scan plus one pending lookup; the `done` scan is not reached | none |
| per `sequence` binding, consulted key-down | the fed-once rules run twice, once in `would_consult` and once in `on_key_down`: two pending lookups, two `done` scans, two `fed_event` compares, one `is_trigger_key` scan | none |
| per `chord` binding | one `chord_contains` scan; the fed-once rules run once | none |
| on an arming outcome | one `set_token` indexed store, replacing `entry.seq = seq` | none |
| on a completion | the entry is **moved** into `done` (a pointer move) | no allocation after the first completion of a run |

### 4.2 What the lane removes

- The `when:` of a `sequence` or `chord` is no longer asked for a key-down that
  cannot change the shape. For a title condition that is the live `GetWindowTextW`
  read of the foreground window plus the two `String`s the comparison allocates -
  work that ran on the hook thread for every unrelated key-down.
- One `Vec` allocation per completion (`last_step_keys`, the chord `keys`) and the
  two `mark_completed` loops leave the key path.

Net: **no allocation, no lock, no blocking call, no new Win32 call, no new timer, no
wake-up and no extra pass over the OS state is added.** The unrelated-key path gets
cheaper; the consulted path pays one extra fed-once lookup per consulted `sequence`
binding. That one cost is the cut's stated trade (D6, M3): carrying the verdict into
`on_key_down` would need an eighth parameter and an `#[allow]`, and dropping the
check from `would_consult` would cost a live title read per consulted binding. The
cut and the ruling accepted it; R20 measures it as evidence.

### 4.3 The bench

Counted apart, never as a pass, and I did not re-run it (the release profile is out
of bounds for this role). The tester's numbers (`test_r1.md`, section 4.2):

| Row | P median | H median | H p99 max | Verdict |
|---|---|---|---|---|
| R19 | 0.252 | 0.236 | 0.5 | the R19 family p99 <= 100 us |
| R19b | 0.462 | 0.432 | 0.7 | the same |
| R19c | 0.368 | 0.349 | 0.8 | the same |
| R19w | 1.330 | 0.231 | 0.4 | the same |
| R19w (key-down samples) | 2.518 | 0.318 | 0.4 | the D10 gate statistic |

- The diagnostic probe on P passes: R19w's key-down mean exceeds R19's by 2.160 us,
  far outside the larger spread of 0.074 us, so the row shows the cost it must show.
- The gate on H holds: 0.318 us <= 0.331 us + 0.1 us. The difference is inside the
  spread, so the whole session was rerun, and the rerun gives the same picture
  (0.320 us against 0.327 us). The rule was applied as D10 states: a difference
  inside the larger spread is a rerun, not a breach.
- The 50-binding budget of item 3.5 (`the callback stays under 100 us with 50
  bindings`) is met by a wide margin: the worst p99 of the R19 family is 0.8 us,
  more than two orders of magnitude under the bound.
- R20 is evidence only.

**The bench does not make the lane green and is not counted as a pass.** The lane's
green comes from the three gates in section 1.1.

## 5. The Breaking change (C7) and the consistency of the documentation

The change: sequence steps now match modifiers exactly, and `allow_extra_modifiers`
is accepted on `sequence` while it stays a load error on `chord`. This is the owner
decision of 2026-10-25 (exact matching with a per-binding relaxation), applied to
sequence steps, as the lane spec and `answers.md` Q5 record.

| Surface | Agrees with the code? | Evidence |
|---|---|---|
| `CHANGELOG.md`, `## [Unreleased]` -> `### Changed` | yes | the entry starts with `**Breaking:**`, as the file's own header requires, names the owner decision and roadmap item 3.2, states the behaviour change for a config that relied on the old matching, and quotes the loader's new message |
| `CHANGELOG.md`, `## [Unreleased]` -> `### Fixed` | yes | KS-15, KS-16, F1 of item 2.3 and known issue 19, each with its test names |
| `README.md` | yes | the flag row (`keys` and `sequence` bindings; a load error on `chord`), the two kind rows, the restrictions list, the feature list |
| `src/config/default_config.ron` | yes | the kinds header, the flag note, the commented sequence examples |
| `book/src/config/kinds.md` | yes | section 8.1 (the loader error and its message), section 8.2 items 2 and 6, section 8.3, section 9.2 items 4 and 8 |
| `book/src/config/known-issues.md`, `errors.md`, `structure.md`, `matching.md`, `triggers-conditions.md` | yes | rows 17-19, the duplicate-rule bullets, the per-kind table, section 16.2, section 12.4 |
| `CHANGELOG.md`, `### Added` (the older bullet) | **no** | `CHANGELOG.md:40-42` still says the flag "is a load error on `sequence` and `chord` bindings". The lane made that false and did not correct it. Finding 1 below. |

The contradiction is inside one file and one release section: the `### Added` bullet
describes the flag as it was when it was introduced (an earlier, still unreleased
lane), and the `### Changed` entry of the same section says the opposite, with the
exact loader message. A reader of the release notes sees both. The change is one
line and belongs with the documentation edit the merge step already has to make.

## 6. Roadmap item 3.2: closed, or only partly?

| Roadmap line (`book/src/roadmap.md`, item 3.2) | Status | Owner of what is left |
|---|---|---|
| "A sequence step counts only if the key just pressed belongs to it." | **closed** (KS-15) | - |
| "A strict subset of the next step, usually its modifier, does not abort the wait." | **partly**: the narrow rule the lane spec states (a modifier the next step names, or any modifier with `allow_extra_modifiers`) is implemented; the wider "strict subset" is not - for `["F13","F14+F15"]`, pressing F14 then F15 still resets the entry, because F14 is not a modifier | **FU-O3**: a later lane, and only after an owner decision on the wide rule. The phase book sync must also reconcile the roadmap wording, which still promises the wider rule |
| "On completion, only keys whose key-down was suppressed are blocked." | **closed** (F1 of item 2.3; the mark is deleted) | - |
| "A chord does not mark keys that were already released." | **closed** (already true on `master`, vacuous now; the existing scenarios stay green) | - |
| Acceptance: the three repro tests ported, inverted, and pass | **closed** (two ported and inverted as unit tests; the third was already ported) | - |
| Acceptance: `["F13","Ctrl+S"]` fires, and Ctrl's key-up reaches the OS | **closed by test**, and by manual check M1 for the live daemon | the owner runs M1 |
| Item 3.5: "`when:` is evaluated after the keys match" for `sequence` and `chord` | **closed** | - |
| Item 3.5: "the callback stays under 100 us with 50 bindings" | **measured** (worst p99 0.8 us), evidence, not a pass | - |
| Known issue 19 | **closed** | - |

So: **roadmap item 3.2 is closed in substance, with one part left** - the wider
waiting rule (FU-O3), which the lane spec deliberately narrowed and the ruling
filed. Two book surfaces still describe the item as open and belong to the phase
book sync, not to this lane: `book/src/roadmap.md`'s item 3.2 status paragraph still
says "the trigger-key rule and the modifier handling for sequence steps (KS-15,
KS-16) remain", and the audit's status lines are the phase book's business (the lane
did update the roadmap's F1 row to "done in 3.2").

## 7. What the merge step must do (not done here)

I did not merge, push, tag or release, and I did not edit anything under
`C:\projects\switch-rs`. The merge step is a separate stage; here is what it owes.

### 7.1 The merge itself

```
cd C:\projects\switch-rs
git status --short            # must be empty before the merge
git checkout master
git merge --no-ff fix/sequence-chord-matching
```

- `--no-ff` is required by the project's git flow (one branch per feature, merged
  into `master` with a merge commit, no pull requests). The 23 branch commits stay
  exactly as they are: no squash, no rebase, no amend, no `--force`, no
  `--no-verify`, no `reset --hard`, no `stash`, no `clean`.
- The merge commit message follows the house style: a subject in the form
  `<Area>: <what>`, a blank line, then
  `Co-Authored-By: Claude <model> 5.5 <noreply@anthropic.com>` naming the model
  that wrote it.
- The merge must happen on a clean tree, with `master` still at `ad57808`.

### 7.2 The follow-up commit on `master` (the open R1-M3 and the two findings)

One commit after the merge, touching three files:

1. **R1-M3, `book/src/config/known-issues.md` rows 17, 18 and 19 (lines 49-51).**
   The three rows are marked **Fixed** and their Where cell still says
   `fix/sequence-chord-matching`, a plain branch name, while the legend at line 11
   promises "**Fixed**: the problem is gone; **Where** links the merge commit that
   fixed it". Replace the Where cell of each of the three rows with the merge
   commit link, in the format the other fixed rows use:
   `[`<merge-sha>`](https://github.com/bluesteelll/key-switch-rs/commit/<merge-sha>)`.
   Three cells, one link each.
2. **Finding 1, `CHANGELOG.md:40-42`.** The `### Added` bullet must no longer say
   that `allow_extra_modifiers` "is a load error on `sequence` and `chord`
   bindings"; it is accepted on `sequence`. The `### Changed` entry of the same
   section already says so.
3. **Finding 2, the six "Facts describe commit" lines** (`book/src/config/kinds.md`,
   `known-issues.md`, `triggers-conditions.md`, `matching.md`, `structure.md`,
   `errors.md`, line 3 of each). They read "Facts describe commit `00b68d9`, the
   head of the lane `fix/sequence-chord-matching` ...". `00b68d9` is not the head of
   the lane at HEAD (`956c2c9` is), and after the merge the lane is no longer a
   head at all. Name the merge commit and drop the "head of the lane" claim.
   **Keep the code permalinks at `00b68d9`:** the engine code is byte-identical at
   `00b68d9` and at HEAD - the three commits after it touched only
   `src/engine/scenarios.rs`, two comment lines of `src/bench.rs` and two book
   pages - so those links keep resolving and keep describing the current
   behaviour.

### 7.3 After the merge

- Re-run the three gates on the **merge commit** (`cargo fmt --check`,
  `cargo clippy --all-targets --locked -- -D warnings`, `cargo test --locked`) and
  `mdbook build book -d <orch>/<lane>/book` outside the repository. The merge
  commit is a new tree; the gate on the branch does not cover it.
- `git push master`. Only the merge step pushes.
- **No tag and no release.** v0.3.0 comes after Checkpoint 3's manual checks and
  the owner's go.
- Do not run the daemon, `swch`, a hook installer, `SendInput` or a registry write
  in the merge step either.
- Leave the twelve ignored tests unrun and report them as manual checks.

## 8. The manual checks and the follow-ups

### 8.1 What the owner has to run by hand after the merge

None of these was run by any agent, with or without `--ignored`. They are reported as
manual checks and are **not** counted as passes.

| # | Setup | Steps | Expected | The ignored test that names it |
|---|---|---|---|---|
| M1 | Notepad with an unsaved document; `( sequence: (steps: ["ScrollLock", "Ctrl+S"]), action: SwitchLanguage )` | press and release ScrollLock, then Ctrl+S within 500 ms; then type `a` | the layout switches, no Save dialog opens, and `a` is typed as `a` | `engine::scenarios::manual_checks::m1_scrolllock_then_ctrl_s_switches_the_layout` |
| M2 | the same, with `( sequence: (steps: ["ScrollLock", "ScrollLock"]), action: SwitchLanguage )` | hold ScrollLock and type `x` | `x` is typed and nothing fires | `engine::scenarios::manual_checks::m2_holding_scrolllock_and_typing_x_types_x` |
| M3 | the config of M1 | press and release ScrollLock, then Ctrl+Shift+S within 500 ms | Notepad's Save As dialog opens: the step `Ctrl+S` does not match with Shift held, and the shortcut reaches the application | `engine::scenarios::manual_checks::m3_scrolllock_then_ctrl_shift_s_opens_save_as` |

The default `max_gap_ms` is 500, so the second step must follow the first within
that time. The three stubs load their own RON through the real loader, so the
config of each check is validated by the loader even though the check itself is
never run.

The other nine ignored tests are the earlier phases' manual checks and are part of
Checkpoint 3: the bench (`bench::latency_bench`), the two Win32 executor checks
(`the_win32_runner_opens_a_url`, `the_win32_runner_types_a_text`), the pipe-name
check, the menu-mask check, the desktop check, the focus-dialog check, the
foreground-cache check and the live registry check. They were not run either.

### 8.2 The open follow-ups (`<orch>/phase-3/follow-ups.md`)

| ID | What | Owner |
|---|---|---|
| FU-W1 | `src/logging/writer.rs:228-230` still describes when `counters::summary` warns; lane 1 changed the rule | the next lane that touches `src/logging/writer.rs`, otherwise a one-line follow-up commit |
| FU-S1 | three source scans still use a line-based helper with the lexical holes lane 2 closed (`src/hook/keyboard_hook_callback.rs:1656`, `src/system/system_function.rs:362`, `src/hook/watchdog/mod.rs:2816`) | lane 4 `p3-3.1-input-module`, together with its `SendInput(` scan |
| FU-B1 | `book/src/architecture.md:370` says "twelve counts"; lane 1 brought the counters to fifteen | the book sync (doc-writer) |
| FU-B2 | the 100 000-binding test depends on CPU speed (margin measured 26-30x in the dev profile); direction: a pure counter-selection helper | a later test-hygiene commit; not a flake risk |
| FU-O3 | the roadmap's wider waiting rule (a step waits for any key its next step needs) is not implemented for an unflagged `sequence`; the lane implements the narrower rule, a modifier the next step names | a later lane, and only after an owner decision on the wide rule; the phase book sync reconciles the roadmap wording |
| FU-O4 | two `sequence` bindings with identical steps and different `allow_extra_modifiers` load without a duplicate warning and share one pending entry; the lane documents the case and changes no behaviour | an owner decision: is a loader warning wanted? If yes, a later lane adds it |

**FU-O1 and FU-G1 are closed in this lane.** FU-O1 (the KS-25 claim-by-key rule
could mis-assign) by C14 `f60319a`, the tenth synthetic config `shared_key_groups`
and the scripted test of D8, with all 15 property tests green on HEAD. FU-G1 (the
bench gate "R19w p50 <= R19 p50 + 0.1 us" was vacuous) by C1 `e2ddae7`, which
replaced the gate with key-down means plus the R20 row, and by the tester's
measurement of it.

## 9. What is not verified

Stated plainly, so that nothing above is read as more than it is.

- **The bench is not a pass.** It is counted apart, and I did not re-run it: the
  release profile (`cargo test --release`) is out of bounds for this role. Every
  bench number in section 4.3 is the tester's, quoted from `test_r1.md`.
- **The ignored tests were not run** - not by me, not by any agent, with or
  without `--ignored`. They are listed, not passed.
- **The mutation sweep was not re-run by me.** It needs edits under
  `C:\projects\switch-rs`, which this role forbids. The nine-of-nine result, the
  per-mutation failure reasons and the restored hashes are the tester's, quoted
  from `test_r2.md` and `logs-mutations-r2.txt`.
- **The `cfgcheck` harness was not re-run by me.** The lane reports it for the
  published RON examples in C16; the round-2 delta touched no `.ron` file and no
  fenced `ron` block, so it was not run again then either.
- **The hook-side surfaces are as reported, not as tested.** No hook, no
  `SendInput`, no registry, no installer and no timer path changed; the hook
  callback file is not in the diff. The suppression invariant, the witness, the
  injected-event sentinel and the auto-blocker are untouched by this lane. Nothing
  in this report asserts live-daemon behaviour.
- **The R19w `NOT MEASURED` branch** (a foreground window without a title) did not
  trigger in the tester's runs, so the gate was measured, not skipped.
- **The book's link labels and anchors** were checked by the lane (0 stale labels of
  1346 `blob/<sha>` links over 21 pages, 0 anchors beyond the end of their file); I
  did not repeat that sweep. I did run `mdbook build`, which passed.

## 10. The findings

| # | Severity | Finding | Owner | Where |
|---|---|---|---|---|
| F1 | Minor | the `### Added` bullet of the same `## [Unreleased]` section still says `allow_extra_modifiers` "is a load error on `sequence` and `chord` bindings", which the lane made false; it contradicts the `### Changed` entry of the same file | the merge step, one line | `CHANGELOG.md:40-42` |
| F2 | Minor | the six "Facts describe commit" lines name `00b68d9` as "the head of the lane `fix/sequence-chord-matching`"; that is not the head at HEAD and is wrong after the merge. The sha pin itself is sound - the engine code is identical at `00b68d9` and at HEAD | the merge step, one sentence per page | `book/src/config/{kinds,known-issues,triggers-conditions,matching,structure,errors}.md`, line 3 of each |
| F3 | Minor, open by design | `known-issues.md` rows 17-19 name the branch where the page's own legend promises the merge commit (reviewer R1-M3) | the merge step | `book/src/config/known-issues.md:49-51` |
| F4 | Scope, not a defect | the roadmap's wider waiting rule ("a strict subset of the next step ... does not abort the wait") is not implemented; the lane implements the narrower rule the spec states | FU-O3: a later lane, after an owner decision; the phase book sync reconciles the wording | `cut.md` question 4, `follow-ups.md` |

None of F1-F3 is a code defect, and none of them is covered by a requirement the
lane failed: F1 and F2 are sentences the lane's own change invalidated in files the
lane touched, and F3 was ruled open by design and owned by the merge step. They are
one-line edits in a step that already edits the book, so they are listed in section
7.2 rather than sent back to the developer. F4 is the declared scope boundary of
the lane, with an owner and a filed follow-up.

## 11. The verdict, and why

**ACCEPT.** The merge candidate is what it claims to be: a clean tree at
`956c2c9`, 23 commits over `master`, 24 files, +1766/-400, nothing merged and
nothing pushed. The gate is green as I measured it, and agrees with the developer's
and the tester's numbers to the test. Every requirement D1-D10 is met on the
delivered tree, each judged on the code or on a named test, not on a report; D9
carries one exception (F1), which is a stale sentence in the file the lane's own
change invalidated. Every claimed KS id has a regression test that fails on the
old code, and the nine-mutation sweep caught all nine, each by the test named for
it; the one fix that lands without a committed red has its proof on disk. The lane
adds no allocation, no lock, no Win32 call, no timer and no wake-up to the key
path, and removes a live title read from unrelated key-downs; the bench supports
the claim, within the counted-apart rule. The Breaking change sits under
`## [Unreleased]` -> `### Changed` with the word **Breaking**, and the README, the
default config and the book agree with the code. Roadmap item 3.2 is closed in
substance; what remains of it is the wider waiting rule (FU-O3), the phase book
sync's status text, the three manual checks for the owner, and the three one-line
edits the merge step owes.

Roadmap item 3.2, sequence and chord matching, is therefore **closed** for the
merge, with FU-O3 and the phase book sync's wording as the named remainder.

RESULTS DONE