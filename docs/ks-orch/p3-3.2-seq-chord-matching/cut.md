# Cut: p3-3.2-seq-chord-matching — roadmap item 3.2 (Sequence and Chord matching), KS-15, KS-16, F1 of item 2.3, known issue 19

## Verdict

CUT READY

Examined tree: `ad578082cf0479dab67212c5b1b358ce0ed35e9f` (`master`, the merge of `refactor/core-groundwork`; `git status --short` empty). Branch to cut: `fix/sequence-chord-matching` from `master`. Toolchain on this machine: cargo/rustc 1.100.1 (`<orch>/OWNER-DECISIONS.md`), newer than the 1.99.1 of the hand-off, so gate 2 may surface clippy lints that are not this lane's.

Lane inputs read: `<orch>/p3-3.2-seq-chord-matching/spec.md`, `<orch>/phase-3/scope/3.2-seq-chord.md`, `<orch>/phase-3/plan_draft.md` (sections 2, 4, 5, 6), `<orch>/phase-3/uiaccess/plan_revision.md` (this lane "Unchanged"), `<orch>/phase-3/follow-ups.md` (FU-O1, FU-G1), `<orch>/p3-3.2-seq-chord-matching/notes-from-lane-1.md`, `notes-from-lane-2.md`.

## Revision 2

Revision 1 was reviewed by `ks-architecture-critic` (`<orch>/p3-3.2-seq-chord-matching/critique.md`: Critical 0, Important 5, Minor 6) and the orchestrator ruled every finding binding (`<orch>/p3-3.2-seq-chord-matching/rulings.md`). This revision implements all eleven. **The sixteen-commit map keeps its shape**: no commit is added, removed or reordered. Three placements changed inside it, each forced by a finding: I1's two new red-first tests join C10 (they are reds on the C9 tree, like the four that were there); I2's signature restructuring lands in C3, and the event number joins the context struct as a field in C11; I5's documentation items are spread over the commits that change the meaning (C3, C5, C7, C9, C11, C13) instead of one docs commit, and C16 keeps the permalink re-pinning plus the two rustdoc examples.

| Finding | What changed | Where |
|---|---|---|
| **I1** — the fed-once record | The single `completed: Option<(u64, Vec<..>)>` slot per table is replaced by a per-table `done: Vec<PendingX>` cleared once per key-down (`begin_key_down`), so two shapes of one table completing in one key-down are both remembered; the removed entry is **moved** into `done`; `would_consult` returns false for a shape in `done`; two three-binding reds (one chord, one sequence) are added | D7, C10, C11, "Latency on the key path", risks |
| **I2** — the signature | `Sequences::on_key_down` and `Chords::on_key_down` take one `&KeyDown` context struct instead of loose arguments, and the event number joins it as a field at C11; no `#[allow(clippy::too_many_arguments)]` appears anywhere | D1, D7, C3, C11, touch set |
| **I3** — a red that can fail | `an_unnamed_modifier_breaks_a_later_step` is green on the C5 tree and on `master`, so it stops being a red and becomes coverage; the new red is `an_unnamed_modifier_held_before_step_0_stops_the_sequence`, and the unit test presses step 0 | C6, C7, acceptance mapping |
| **I4** — the oracle's invariant | The scripted test asserts the oracle's real invariant — every gesture fire consumes exactly one identity and no `(key, press number)` pair is consumed twice — instead of "one key per step", which `advance_ms` legitimately breaks; FU-O2 is reserved for a red **property** | D8, C14 |
| **I5** — documentation placement | Every item of D9 names the commit that carries it (the table in D9); `triggers-conditions.md` §12.4 and `matching.md` §16.2 join C13, `errors.md` row 17 and `structure.md` join C7, and the two `schema.rs` rustdoc examples join C16 as doc hygiene | D9, C3, C5, C7, C9, C11, C13, C16 |
| **M1** — `RepeatSuppressed` | The premise "changes nothing observable" is withdrawn: after this lane the later repeats of such a key follow the bindings (they pass where `master` swallowed them) and the key keeps counting for the menu mask; a new C8 scenario pins both | D5, C8, acceptance mapping |
| **M2** — monotonicity | The lane-wide monotone claim is withdrawn: D1 only removes matches, D2 **adds** suppressions; the safety argument is the per-key record plus press symmetry, and C7's invariant is scoped to D1 | D1, D2, C7, risks |
| **M3** — the sided wait | The asymmetry is stated (the wait is sided, the match is not) and the wait is **not** widened; the sentence goes into D2 and into `kinds.md` §8.2 at C5 | D2, C5 |
| **M4** — bench aggregation | Each row's value is the median of its three run means, a row's spread is `max − min` of those three, and a difference inside the larger spread is a rerun or `NOT MEASURED`, never a pass | D10, C1 |
| **M5** — the wider rule | FU-O3 is filed in the follow-ups table, with the `["F13","F14+F15"]` example | Follow-ups, question 4 |
| **M6** — anchors | `mod.rs:940-941` → `:955-956`, `roadmap.md:727` → `:729`, `roadmap.md:766` → `:764`, `properties.rs:136-214` → `:136-229`, `properties.rs:486` → `:492`, `properties.rs:174-184` → `:174-182`, the `#![forbid(unsafe_code)]` attribute → `mod.rs:251`, and the `AppEquals` clause of D6 is corrected | re-location tables, D6, D8, C8, acceptance mapping |

## Revision 3

Revision 2 was reviewed by `ks-architecture-critic` (`<orch>/p3-3.2-seq-chord-matching/critique_r2.md`: Critical 0, Important 2, Minor 3) and the orchestrator ruled all five findings binding (`<orch>/p3-3.2-seq-chord-matching/rulings.md`, "Rulings on the round-2 critique (2026-12-06)"). This revision is **delta-scoped**: it moves D1 and the `KeyDown` context, D8 and its scripted test, the two commit bodies that claimed the token was untouched, the latency table, the parameter count, the sided-wait coverage and this table. Nothing else moves, and **the sixteen-commit map keeps its shape**: no commit is added, removed or reordered.

| Finding | What changed | Where |
|---|---|---|
| **I1** — one token per key-down breaks `expire` | `KeyDown` loses its `seq` field. The timer token is allocated **per arm**, exactly where `master` allocates it (`src/engine/mod.rs:878`, `:910`), and stored by the engine through a new three-parameter `set_token(entry, seq)`; `SequenceOutcome::Advanced` and `ChordOutcome::Started` carry the `entry` index. Two new C3 pins cover two shapes of one table with different deadlines, and C3 and C5 no longer claim the token is untouched | D1, D2, D6, C3, C4, C5, C11, "Latency on the key path", touch set |
| **I2** — D8's ruling did not match the code | The ruling now says what the code does: one `on_timer` call resolves at most one record of a key, but one **step** runs every due timer, so a `DueHold` and an `AwaitSecond` of one key do fire in one step, with two identities in `Step.consumed`. The scripted test asserts that the shape was reached **and** the pairing, and the pairing assertion fails on a swap; the pre-declared branch no longer calls a red scripted test a finding about lane 2's oracle | D8, C14 |
| **M1** — the parameter count | D1 states the real count, **seven parameters including `self`**, clippy's default `too-many-arguments-threshold` of 7, and that the margin is zero | D1, C3 |
| **M2** — the sided wait lost its pin | C5 gains `a_sided_wait_does_not_survive_the_other_side_of_the_family`, which fails when the wait is widened; C6's coverage note is corrected to name what still pins the sided wait after C7 | C5, C6, touch set |
| **M3** — the latency table under-counted | The three rows count what the arm does: the pending lookup on an unrelated key, the fed-once rules twice for a consulted `sequence` (once in `would_consult`, once in `on_key_down`) and once for a `chord`, and the per-arm token plus `set_token`; the justification for the double lookup is stated | D6, "Latency on the key path" |

**One ruling is met in substance and not in letter.** The orchestrator asked for a red for two shapes of one table with different deadlines. `master` is already correct for that shape — `next_seq` is per arm there (`src/engine/mod.rs:878`, `:910`) — so the two new tests are green on `master`, green on every tree of this plan, and red **only** on revision 2's shape of C3, which this revision does not build. Landing the defective shape in C3 to earn a genuine red-first pair would put a known config-breaking defect on the branch between two commits and would give C5 two meanings, which D1 forbids. The two tests are therefore **pins**, declared as such, and the developer proves the red once with a scratch edit that is never committed (C3).

## Spec re-located

"Spec" is the line the lane documents gave, anchored at `252daef`; "Now" is `ad57808`. Nothing the lane needs is gone.

### Engine

| Spec | Now | Status | Note |
|---|---|---|---|
| `src/engine/sequences.rs:71-136` (`on_key_down`) | `src/engine/sequences.rs:71-136` | unchanged | signature `:71-79`; expired `retain` `:86`; next-step test `:91`; abort `:108-110`; fresh start `:114`; length-1 branch `:115-121`; push `:125-131` |
| the two `keys_down` call sites `:91`, `:114` | `src/engine/sequences.rs:91`, `:114` | unchanged | the subset test that KS-15 replaces; import `:27` |
| `SequenceOutcome::Completed` key list `sequences.rs:57-60`, `last_step_keys` `:156-170` | `src/engine/sequences.rs:55-61` (`Completed { action, last_step_keys }` at `:57-60`), fn `:156-170`, its doc `:150-155` | moved (-2) | F1 deletes both |
| module-doc claim `sequences.rs:8-10` | `src/engine/sequences.rs:8-10` | unchanged | "the action of the binding that started it fires" — known issue 19 |
| `src/engine/matching.rs:74-83` (`combo_matches`) | `src/engine/matching.rs:74-83` | unchanged | already `is_trigger_key && keys_down && (allow_extra_modifiers \|\| modifiers equal)`; `is_trigger_key` `:62-67`, `keys_down` `:53-55`, `HeldKeys` `:35-51` |
| `src/engine/chords.rs:62`, `:107-110` (`Completed { keys }`) | `src/engine/chords.rs:62`, completion `:101-110` | unchanged | F1 deletes the `keys` field |
| chord membership `chords.rs:81-83` | `src/engine/chords.rs:81-83` | unchanged | the expression D6 moves to `matching::chord_contains` |
| `chords.rs:91-125` (pending entry) | `src/engine/chords.rs:86-124` | moved (-5) | `same_keys` `:141-143` |
| `chords.rs:309-335` (`unsided_shift_chord_completes_with_either_shift`) | `src/engine/chords.rs:310-336` | moved (+1) | already ported; item 7 names it |
| `src/engine/keys.rs:249-261` (`mark_completed`) | `src/engine/keys.rs:254-261` | moved (+5) | `mark_blocked` `:235-241`, `mark_repeat_suppressed` `:244-249`, `mark_passed` `:264-268`, `is_blocked` `:272-275` (through `key_down_swallowed`, which is true for `Suppressed` only), `take_blocked` `:283-291` |
| `src/engine/keys.rs:609-635` (its unit test) | `src/engine/keys.rs:610-635` (`completion_marks_only_held_keys_whose_key_down_did_not_pass`) | moved (+1) | deleted with the function |
| `src/engine/mod.rs:857-890` (sequence arm) | `src/engine/mod.rs:872-905` | moved (+15) | condition `:875`, `next_seq` `:878`, feed `:879-885`, `mark_completed` loop `:900-902` |
| `src/engine/mod.rs:891-894` (chord condition) | `src/engine/mod.rs:906-908` | moved (+15) | `mark_completed` loop `:926-928` |
| `src/engine/mod.rs:885-887`, `:911-913` (the two loops) | `src/engine/mod.rs:900-902`, `:926-928` | moved (+16) | deleted by F1 |
| module-doc rules `mod.rs:202-204`, `:215-217`, `:247-249` | `src/engine/mod.rs:202-204`, `:215-217`, `:247-249` | unchanged | rule 4's "`Sequence` and `Chord` check their `when:` first", rule 5's completion mark, the known-defects line |
| — | `src/engine/mod.rs:780-783` (`on_key_down` head), `:352-375` (`Ids`), `:510-523` (`Engine`), `:759-777` (`reset`) | new anchors | `Ids` has `generation` and `last_seq` only; `reset` rebuilds `Chords`/`Sequences`; `foreground` is the lazy `EnvForeground(env)` (`:783`), so a condition is the only thing that asks the `Env` |

### Loader, config, scenarios, properties

| Spec | Now | Status | Note |
|---|---|---|---|
| `src/config/loader.rs:489-497` | `src/config/loader.rs:496-504` (comment `:496-498`, check `:499`, message `:501`) | moved (+7) | `with_allow_extra_modifiers` `:525`; `sequence_spec_to_kind` `:567-573` |
| `allow_extra_modifiers_is_only_for_keys_bindings` `:2326` | `src/config/loader.rs:2361-2378` | moved (+35) | asserts the error for `sequence` and `chord`; rewritten by D3 |
| `src/config/schema.rs:120`, `:131` (rustdoc examples) | `src/config/schema.rs:123` (`steps: ["g", "g"]`), `:134` (`keys: ["j", "k"]`) | moved (+3) | they name keys that are typed |
| `src/config/default_config.ron:206-209` | `src/config/default_config.ron:217-220` | moved (+11) | kinds header `:19-37`, examples `:29`, `:32`, commented examples `:356`, `:362` |
| `src/engine/scenarios.rs:1378-1407`, `:1410-1428` | `src/engine/scenarios.rs:1413-1444` (config `:1415`) and `:1445-…` (config `:1448`) | moved (+35) | `sided_shift_in_a_sequence_step_matches_only_its_side`, `win_in_the_last_sequence_step_does_not_swallow_its_key_up` |
| `src/engine/scenarios.rs:1336-1363` (chord repro) | `src/engine/scenarios.rs:1372-…` (`unsided_shift_in_a_chord_fires_for_either_side`) | moved (+36) | `sided_shift_in_a_chord_is_only_its_side` `:1401` |
| `src/engine/properties.rs:155-185` | `src/engine/properties.rs:165-182` (`chords` `:165-173`, `sequences` `:174-182`) | moved (+10) | `CONFIGS: [Config; 9]` `:136-229`; `SYMMETRY_SEEDS` `:108`; the 10 000-script test `:815-822` |
| — | `src/engine/testing.rs:198-230` (`Step`, `consumed` `:198-200`), `:323`, `:368`, `:424`, `:445`, `:481`, `:523`, `:680`, `:725`, `:809` | new anchors | harness steps this cut scripts |
| — | `src/engine/gestures.rs:154-156`, `:493`; `src/engine/mod.rs:711` | new anchors | lane 2's `#[cfg(test)]` fire collector, merged |

### Book and README

| Spec | Now | Status | Note |
|---|---|---|---|
| roadmap 3.2 `book/src/roadmap.md:686-696` | `book/src/roadmap.md:721-731` | moved (+35) | heading `:721` |
| roadmap 3.5 `:737`, `:739` | `book/src/roadmap.md:762-774` | moved (+25) | the `when:`-after-match line moved here by plan_draft.md section 2, C1 |
| roadmap F1 row `:991` | `book/src/roadmap.md:1029` | moved (+38) | status line only |
| `book/src/config/kinds.md:82` (§8.2 item 10) | `book/src/config/kinds.md:82` | unchanged | "the pending entry neither advances nor resets" — kept by D6 |
| `kinds.md:144` (chords and modifiers) | `book/src/config/kinds.md:144` (§9.2 item 6) | unchanged | kept by D4 |
| — | `book/src/config/kinds.md:3` (Facts describe `f4c1fb6`), `:74` (§8.2 item 2), `:77` (item 5, cites `keys.rs:250-261`), `:78` (item 6), `:91` (§8.3 identical steps), `:97` (KS-15), `:100` (KS-16), `:142` (§9.2 item 4), `:146` (§9.2 item 8), `:149` (§9.3) | new anchors | every one is rewritten or re-pinned by this lane |
| `book/src/config/known-issues.md:51` (row 19) | `:51`; rows 17 `:49`, 18 `:50`, 20 `:52`, 21 `:53`; "as of `f4c1fb6`" `:6` | unchanged | rows 17-19 close, 20-21 stay |
| `book/src/config/errors.md` §18.7 | `book/src/config/errors.md:284-287` | re-located | the duplicate warning `:195`; row 17 `:171` |
| `book/src/config/matching.md:174`, `:181` | unchanged | unchanged | §16.2 |
| `book/src/config/structure.md:151` | unchanged | unchanged | the `allow_extra_modifiers` row; per-kind table `:185` |
| `book/src/config/triggers-conditions.md:225-226` | unchanged | unchanged | §12.4 |
| `README.md:300-309`, `:346-349`, `:380-421`, `:641` | `README.md:309-317`, `:353-357`, `:390-431` (Emacs example `:414-416`), `:652` (the flag row: "A load error on `sequence` and `chord`") | moved (+9/+7/+10/+11) | `:140`, `:397-398`, `:427-428`, `:744`, `:976` also name the flag or the kinds |
| `book/src/audit.md` KS-15/KS-16 | rows `:38`, `:39`; sections `:421`, `:436` | re-located | status lines only; the page is pinned to `7cb3521` |
| `book/src/architecture.md:244-245`, `:416`, `:423-429`, `:440`, `:603` | `book/src/architecture.md:246-248`, `:381`, `:462-468`, `:473-479`, `:490`, `:657`, `:667` | moved | phase book sync, not this lane |
| `book/src/gaps.md:165` | `book/src/gaps.md:165` | unchanged | phase book sync |
| — | `book/src/methodology.md:376-411`, `:461-473`, `:627-634` | new anchors | the `cfgcheck` harness and the build commands |

## Goal, non-goals, and what depends on this lane

**Goal.** After this lane, on `master`:

1. A sequence step counts only on a key-down of one of its own trigger keys, with every key of the step held on its side and the modifier families held exactly the step's own, unless the binding sets `allow_extra_modifiers: true` (KS-15, the owner decision on exact matching applied to steps).
2. While an entry waits for step N, a key-down of a modifier that step N names neither aborts nor advances it and passes; the deadline does not move (KS-16).
3. `allow_extra_modifiers: true` loads on `sequence` and stays a load error on `chord` (**Breaking** for configs that relied on a step matching with extra modifiers held).
4. A completed sequence or chord no longer marks any key's key-up as swallowed (F1 of item 2.3): `KeyState::mark_completed` and the two key lists are gone.
5. A `sequence` or `chord` binding asks its `when:` only after its shape could be affected by this key-down; a false `when:` still changes no state.
6. One key-down feeds one shape once: two bindings with the same steps or the same chord keys fire the first binding's action once (known issue 19).
7. The bench gate this lane carries is a real measurement, and the lane's own cost is measured (D10).

**Non-goals.** Chords keep matching whatever modifiers are held (`kinds.md:144`, D4); no replay of suppressed keys; no change to `src/data/sequence.rs` (the macro action, lanes 3.1/3.3); no change to the hook adapter, the main loop, the timers, the watchdog, the IPC or the executor; no new dependency; no change to `Tap`/`Hold`/`DoubleTap` matching.

**What depends on this lane.**

- Roadmap item 3.5 (hot-path budget) reads this lane's title-`when:` result through the R19w row; the gate it inherits is replaced by D10, and `notes-from-lane-1.md` (FU-G1) is answered here.
- FU-O1 (`follow-ups.md`) is closed here by D8.
- Checkpoint 3's manual item 5 (`plan_draft.md` section 6) is M1-M3 below.
- The phase book sync inherits the non-config pages listed in the table above.

## Decisions

### D1: One step predicate — the `keys` rule, applied to steps (KS-15, item 2)

**What.** `Sequences::on_key_down` takes one key-down context and the binding's flag, and both of its tests — the next step while an entry is pending, and step 0 at a fresh start — become one call:

```rust
// src/engine/mod.rs — one context for both shape modules (finding I2)
#[derive(Clone, Copy)]
pub(super) struct KeyDown {
    /// The key Windows reports for this key-down.
    pub vk: VIRTUAL_KEY,
    /// The engine's clock reading for this key-down.
    pub now: Instant,
    /// The per-key-down number of D7. Added as a **field** in C11, so that
    /// no signature changes there and nothing is dead code before it.
    pub event: u64,
}

// src/engine/sequences.rs
pub(super) fn on_key_down<H: HeldKeys + ?Sized>(
    &mut self,
    key_down: &KeyDown,
    held: &H,
    action: &BindAction,
    steps: &[KeyCombination],
    max_gap: Duration,
    allow_extra_modifiers: bool,
) -> SequenceOutcome
```

`vk` and `now` arrive together in C3, `allow_extra_modifiers` in C7, `event` in C11 as a field of `KeyDown`; the shape above is the final one. **It has seven parameters including `self`** — `self`, `key_down`, `held`, `action`, `steps`, `max_gap`, `allow_extra_modifiers`. Seven is exactly clippy's default `too-many-arguments-threshold` (`clippy_config/src/conf.rs`: `too_many_arguments_threshold("too-many-arguments-threshold"): u64 = 7`) and the lint fires **above** it (`clippy_lints/src/functions/too_many_arguments.rs`: `if args > too_many_arguments_threshold`), so the signature passes gate 2 as it stands; the repository has no `clippy.toml` and no `[lints]` table in `Cargo.toml`, so the default applies. **The margin is zero**: an eighth argument breaks gate 2 at C7, and the only two ways out are an `#[allow]`, which the risks section forbids, or another grouping — which is why the timer token is neither a parameter nor a field of `KeyDown` (below). **No `#[allow(clippy::too_many_arguments)]` is added anywhere in this lane.** `Chords::on_key_down` takes the same context and stays at five arguments from C3 on:

```rust
// src/engine/chords.rs
pub(super) fn on_key_down(
    &mut self,
    key_down: &KeyDown,
    action: &BindAction,
    chord_keys: &[KeySpec],
    window: Duration,
) -> ChordOutcome
```

`Engine::on_key_down` builds the `KeyDown` once, at the top, before the binding loop, and passes it by reference to both arms (`src/engine/mod.rs:879-885`, `:926-928`). `held` stays a parameter and does not become a field of `KeyDown`: `HeldKeys::all_held` takes `impl FnMut` (`src/engine/matching.rs:38-40`), so the trait is not object-safe and `&dyn HeldKeys` will not compile; a generic parameter is the only form that does. The shape-module unit tests that build the call change at C3, and again at C11 when they supply `event`.

**The timer token is allocated per arm and stored by the engine (round-2 finding I1).** A token in `KeyDown` is one number per key-down, and `expire` deletes **every** entry carrying a number — `self.pending.retain(|p| p.seq != seq)` (`src/engine/sequences.rs:140-142`, `src/engine/chords.rs:129-131`) — so two shapes of one table armed by one key-down would die together at the earlier of their two deadlines. The seven-parameter limit rules out the token as an argument, and a context shared by both arms rules it out as a field. So each arm takes its own number where `master` takes it, after the binding's `when:` passed and immediately before the shape call (`src/engine/mod.rs:878`, `:910`): **the numbering does not change** — one number per consulted arm, consumed whether or not that arm arms anything, so no assertion on a token number moves. What changes is where the number is stored. The shape modules no longer receive it; they report which entry they armed, and the engine stores the number:

```rust
// src/engine/sequences.rs and src/engine/chords.rs — three parameters each
pub(super) fn set_token(&mut self, entry: usize, seq: u64)

// the two arming outcomes carry the index of the entry in `pending`
Advanced { due: Instant, entry: usize }   // SequenceOutcome: the advance and the fresh start
Started  { due: Instant, entry: usize }   // ChordOutcome: the fresh start
```

`NotMatching`, `NotInChord`, `Pending`, `Waiting` and `Completed` allocate nothing and arm nothing; `Pending` leaves the entry's existing number alone, because a chord window is not extended. A freshly pushed entry carries the placeholder `seq: 0` until `set_token` runs; `Ids::next_seq` increments before it returns (`src/engine/mod.rs:361-364`), so `0` is issued only after 2^64 armings, at which point numbers repeat anyway. **The invariant `expire` relies on:** the number issued for an entry removes that entry and no other. **The index's validity:** it holds until the next call on that table, and `set_token` runs in the same arm, immediately after the shape call, before anything else touches the table. `set_token` indexes `self.pending[entry]`, the same panic class as today's `self.pending[index]` (`src/engine/sequences.rs:92`, `src/engine/chords.rs:96`). The arm's order is: take the number, call the shape module, and on an arming outcome store the number with `set_token` and ask for the timer with `self.ids.request(TimerSlot::Sequence, seq, due)` (or `TimerSlot::Chord`); every other outcome is handled as it is today.

**Rejected.** `&mut Ids` inside `KeyDown` (the context stops being `Copy`, can no longer be shared by both arms, and would restructure the gesture block's own `next_seq` at `src/engine/mod.rs:806`); a table-local counter (it splits token identity across tables, and `expire` and `is_live` would stop agreeing with `TimerToken.seq`); the token as an eighth parameter (the lint, whose only fix is forbidden).

Shape-module unit tests that match `Advanced { due }` or `Started { due }` exactly gain `entry: _`; the tests that assert liveness with `is_live` arm the number themselves (C4).

The test is `matching::combo_matches(&steps[n], key_down.vk, held, allow_extra_modifiers)` (`src/engine/matching.rs:74-83`), which is already `is_trigger_key(combo, pressed) && keys_down(combo, held) && (allow_extra_modifiers || held.modifiers() == combo.modifiers())`. `keys_down` leaves `sequences.rs`; the import at `src/engine/sequences.rs:27` becomes `use super::matching::{HeldKeys, combo_matches};`.

**Why.** `combo_matches` is the rule the book already documents for `keys` (`book/src/config/kinds.md:16-18`), it is what the owner decision on exact matching asks for, and it makes a step behave exactly like a `keys` binding on its own key. `is_trigger_key` (`matching.rs:62-67`) is the KS-04 rule: a non-modifier key of the step, or any key of a modifier-only step.

**Red-first split.** C3 lands `is_trigger_key(&steps[n], key_down.vk) && keys_down(&steps[n], held)`, so that its red is KS-15 alone; C7 replaces both call sites with `combo_matches`, so that its red is the exact-modifier line alone. No commit carries two meanings.

**Rejected.** A step-local predicate in `sequences.rs` (a second copy of the rule, free to drift from `keys`); `keys_down` plus a separate trigger test kept as two expressions (the same thing written twice); testing the pressed code against the step's `KeySpec`s inline (that is `is_trigger_key`, already written and tested at `matching.rs:127`).

**Monotone, and only here.** The new predicate is strictly stronger than `keys_down`: every key-down that matches after the change matched before, so **D1** suppresses nothing that passed before. That is the whole extent of the claim: D2 adds suppressions (the completing key-down of a step `master` aborted), so the lane as a whole is not monotone, and the safety argument for the lane is the per-key record plus press symmetry (risks).

**Cost.** Per consulted key-down: one `is_trigger_key` scan, one `keys_down` scan and `held.modifiers()` (four `is_down` lookups, `matching.rs:44-50`) — table lookups in `KeyState`, no allocation, no Win32 call, no lock. Per consulted arm, one `Ids::next_seq` (`src/engine/mod.rs:361-364`) and, on an arming outcome, one `set_token` indexed store: the increment is where `master` already spends it, and the store replaces `entry.seq = seq` (`src/engine/sequences.rs:95`). Unrelated keys get cheaper (D6).

### D2: The modifier wait (KS-16)

**What.** A new outcome:

```rust
pub(super) enum SequenceOutcome {
    NotMatching,
    /// A key-down of a modifier the next step names, or of any modifier when
    /// the binding sets `allow_extra_modifiers`: the entry waits. Nothing is
    /// suppressed, nothing fires, no timer is asked for, the deadline does
    /// not move and no pending entry changes.
    Waiting,
    Advanced { due: Instant, entry: usize },
    Completed { action: BindAction },
}
```

The sketch is the final shape: C3 adds the `entry` index to `Advanced` (D1) and C9 removes `last_step_keys` from `Completed` (D5). `Waiting` and `Completed` carry no index, because neither arms a timer.

Inside the pending branch, in this order: (1) `combo_matches(&steps[next], …)` advances or completes; (2) otherwise, if `ModifierSet::ALL.contains(vk) && (matching::names_modifier(&steps[next], vk) || allow_extra_modifiers)`, return `Waiting`; (3) otherwise remove the entry and fall through to the step-0 check, as today (`src/engine/sequences.rs:108-110`).

`ModifierSet` here is `engine::modifiers::ModifierSet` — the eleven codes of `src/engine/modifiers.rs:15-25`, `ALL` `:38-39`, `contains` `:107-109` — and **not** `data::key_spec::ModifierSet`, the four families of `src/data/key_spec.rs:92-110`. The import in `sequences.rs` must name `super::modifiers::ModifierSet` and say which one it is.

`matching::names_modifier(combo: &KeyCombination, vk: VIRTUAL_KEY) -> bool` is a new pure helper next to `is_trigger_key`: whether `vk` is a modifier code that one of the combination's keys accepts (`key.modifier().is_some() && key.accepts(vk)`, `src/data/key_spec.rs:131-145`). It is sided: step `"LCtrl+S"` does not name `RCtrl`, and `"Ctrl+S"` names either.

**The wait is narrower than the match, and that is deliberate (finding M3).** `names_modifier` is sided, while `combo_matches` accepts a step whose named side is held even when the other side of the family is held (`src/engine/matching.rs:74-83` compares modifier families; `src/data/key_spec.rs:131-145` accepts either side of an unsided key). So for `["F13","LShift+F14"]`: F13 arms the entry, LShift waits, **RShift aborts it**, and F14 then passes with nothing fired — although holding both Shifts would have completed the step. The second case of `sided_shift_in_a_sequence_step_matches_only_its_side` (`src/engine/scenarios.rs:1413`) passes for exactly this reason, so the asymmetry is load-bearing, and it is documented in `kinds.md` §8.2 at C5. **Rejected:** widening the wait to whatever `combo_matches` would accept (a modifier that can never be part of the step is the "another key" that must break a leader sequence, and a family-wide wait would let RShift hold an entry open for a step it can never satisfy).

**Why.** This is KS-16 (`book/src/audit.md:436`, `book/src/config/kinds.md:100`): after F13, pressing Ctrl for `["F13","Ctrl+S"]` must not throw the entry away. The wait covers the spec's parenthetical — a key of a modifier-only step that does not complete it (`["F13","Alt+Shift"]`: LAlt waits, LShift completes). `allow_extra_modifiers` also waits, because that is what makes "with `allow_extra_modifiers: true` it fires" true for Ctrl+Shift+S after F13, and because the flag means "extra modifiers do not matter": a flag that still let an extra modifier break a pending entry would be half a flag.

**The deadline does not move.** `Waiting` touches neither `expires_at` nor the entry's token and asks for no timer: the token discipline of item 2.2 is kept — one number per start or advance, issued per arm, and a wait issues none — the entry's own timer still drops it, and a modifier held for ever cannot keep an entry alive. That discipline is the one item 2.2's cut states (`docs/ks-orch/p2-2.2-timers/cut.md:46`, `:52`); the cut is archived in the repository and has no copy under `<orch>/` on this machine.

**Scope.** The wait exists only while an entry is pending. With no pending entry a modifier press goes to the step-0 check exactly as today.

**Not observable in the harness.** `Step` (`src/engine/testing.rs:190-201`) records each event's suppression, the menu mask, the fires, the armed tokens and the consumed identities — not the engine's outcome — so `Waiting` leaves no trace of its own in `steps()`: what the property net sees is that the modifier's key-down passed. No property and no acceptance line asks for `Waiting` itself; the unit tests and scenarios of C4 and C5 pin it, and C5's two unit tests assert `matches!(outcome, SequenceOutcome::Waiting)` directly.

**Rejected.** Advancing on the modifier (the step is not satisfied, and Ctrl alone is not Ctrl+S); extending the deadline on a wait (an entry would outlive its `max_gap`); waiting for every modifier whatever the flag (an unnamed modifier is exactly the "another key" that must break a leader sequence — that is what the acceptance line "Ctrl+Shift+S after F13 fires nothing" requires).

**Cost.** One bit test per consulted key-down; for a modifier press while an entry is pending, one scan of the next step's keys. No allocation, no timer, no Win32 call, no wake-up.

### D3: `allow_extra_modifiers` loads on `sequence`, stays an error on `chord` (Breaking)

**What.** `src/config/loader.rs:499` rejects the flag only for `BindingKind::Chord`, and the message at `:501` becomes ``` `allow_extra_modifiers` applies only to `keys` and `sequence` bindings ```. The unit test `allow_extra_modifiers_is_only_for_keys_bindings` (`src/config/loader.rs:2361-2378`) is renamed `allow_extra_modifiers_is_only_for_keys_and_sequence_bindings` and asserts three things: it loads on `keys`, it loads on `sequence`, and it is an error on `chord` whose text names the field. Two doc comments change with it:

| File:line | Now | After |
|---|---|---|
| `src/config/schema.rs:74-79` | "Lets a `keys` binding fire … The loader rejects `true` on `sequence` and `chord` bindings." | "Lets a `keys` or `sequence` binding fire … The loader rejects `true` on `chord` bindings." |
| `src/data/binding.rs:115-120` | "Lets a `Combo` binding fire … The loader rejects `true` on `Sequence` and `Chord`." | "Lets a `Combo` or `Sequence` binding fire … The loader rejects `true` on `Chord`." |

Nothing else under `src/` states the restriction: `src/config/loader.rs:2466` only lists the field name, `src/data/binding.rs:204` and `:263-264` are about duplicates and `Display`, and `src/engine/winner.rs:6`, `:79`, `:172` use the flag for `Combo` bindings only.

**Why.** The owner decision is exact matching with a per-binding relaxation; a step is a combination, so the relaxation belongs to it. A chord is not a combination (D4), so the flag stays meaningless there, and the load error keeps a typo from silently doing nothing.

**Breaking.** A config whose sequence step relied on matching with an unnamed modifier held changes behaviour: the step no longer matches, its key-down passes, and the action does not fire. This is the owner decision, and it is stated under **Changed** with the word **Breaking** (D9).

**Rejected.** Accepting the flag on `chord` too (nothing in a chord reads modifier families, so the flag would be a silent no-op — the loader already prefers an error to a silent no-op, `loader.rs:496-504`); defaulting the flag to `true` on `sequence` (hides the change from existing configs and contradicts the owner decision).

### D4: Chords keep matching whatever modifiers are held

**What.** `Chords::on_key_down` keeps its membership test (`src/engine/chords.rs:81-83`) and gains no modifier rule, no flag and no wait. `chord` keeps rejecting `allow_extra_modifiers` (D3).

**Why.** A chord key is *pressed*, not *held as a combination*: the chord compares the event's code with its `KeySpec`s and ignores every other key (`book/src/config/kinds.md:139`, `:144`: "Ctrl+F13+F14 also fires, and Ctrl goes through to the application"). An exact-family rule would stop `["Shift","Space"]` from starting while Ctrl is held, which contradicts the kind's own documentation, the property config `chords` (`src/engine/properties.rs:165-173`) and the lane spec.

**Rejected.** The family rule on chords "for symmetry" (it would change documented behaviour that no roadmap item asks to change, and would need `allow_extra_modifiers` on `chord`, which the spec rules out); a wait for chord keys (a chord has no "next step" to wait for — every key-down of a chord key is already `Pending` or completes).

### D5: F1 of item 2.3 — delete the completion mark and the two key lists

**What.** Delete, with no replacement:

| Deleted | Where |
|---|---|
| `KeyState::mark_completed` | `src/engine/keys.rs:254-261` |
| its unit test `completion_marks_only_held_keys_whose_key_down_did_not_pass` | `src/engine/keys.rs:610-635` |
| `last_step_keys` of `SequenceOutcome::Completed` and the free function `last_step_keys` | `src/engine/sequences.rs:57-60`, `:150-170` |
| `keys` of `ChordOutcome::Completed` and its construction | `src/engine/chords.rs:62`, `:101-110` |
| the two marking loops | `src/engine/mod.rs:900-902`, `:926-928` |
| `chords::tests::completed_reports_the_pressed_codes` | `src/engine/chords.rs:338-…` |

Adjusted, not deleted: the three sequence unit tests that name the field (`src/engine/sequences.rs:237-239`, `:329-332`, `:381-383`) and the chord test at `src/engine/chords.rs:214` drop it and keep asserting the action. The module doc of rule 5 (`src/engine/mod.rs:215-217`) loses its last sentence.

**Why delete and not guard.** The function changes a record only for a held key whose record is not `Passed`: `Unknown` becomes `Suppressed`, and `RepeatSuppressed` is upgraded to `Suppressed` — and `is_blocked` already read false for `RepeatSuppressed` (`src/engine/keys.rs:272-275`, through `key_down_swallowed`, which is true for `Suppressed` only). A guarded version that keeps the `Unknown` case is the defect itself; a version that records nothing is a no-op with a name. The scope report's mutation run shows that the deletion changes no test except the function's own unit test and the new F1 scenario.

**Consequences, stated.** For a held key with no record, its auto-repeats are decided by the bindings, its key-up passes unless a binding swallowed a repeat, it counts for the menu mask, and the main thread's read may touch it. For a key whose record is `RepeatSuppressed` the change is **observable**, and revision 1's "changes nothing observable" was wrong: `mark_completed` upgraded the record to `Suppressed` (`src/engine/keys.rs:254-261`), and after this lane it stays `RepeatSuppressed`. Therefore (a) **later auto-repeats of that key follow the bindings** — the repeat tail reads `is_blocked` (`src/engine/mod.rs:955-956`), which is `last_down == Suppressed` only (`src/engine/keys.rs:213-216`, `:272-274`) — so a repeat that `master` swallowed now passes; (b) **the key keeps counting for the menu mask** (`src/engine/keys.rs:298-309`, asked at `src/engine/mod.rs:1030-1034`) where `master` stopped counting; and (c) **its key-up is unchanged**: `take_blocked` reports true for `RepeatSuppressed` (`src/engine/keys.rs:283-291`), so the key-up is swallowed unless the witness says Windows has the key down (`src/engine/mod.rs:1001-1014`). No key can stick either way.

**Rejected.** Keeping a guarded `mark_completed` for the `RepeatSuppressed` case (it would keep swallowing that key's later repeats and keep it out of the menu mask — two jobs the roadmap's completion rule, `book/src/roadmap.md:723`, does not ask for, since it speaks only of keys whose key-down was suppressed); replacing the mark with a "do not swallow this key-up" list (the same state, under another name, still keyed by a completion that no rule needs).

**Cost.** Nothing added: one function, two loops, one `Vec` per completion and one `Vec` per chord completion leave the key path.

### D6: `when:` after the match, for `sequence` and `chord`

**What.** The chord arm becomes: `if was_repeat || !matching::chord_contains(keys, key_down.vk) { continue; }`, then `if !binding.condition.evaluate(&foreground) { continue; }`, then `self.chords.on_key_down(key_down, …)`. The sequence arm becomes: `if was_repeat || !self.sequences.would_consult(key_down, steps) { continue; }`, then the condition, then the feed.

`matching::chord_contains(keys: &[KeySpec], vk: VIRTUAL_KEY) -> bool` is a new pure helper, the expression now at `src/engine/chords.rs:81-83` (`keys.iter().any(|key| key.accepts(vk))`); `Chords::on_key_down` keeps calling it as its own first guard. `Sequences::would_consult(&self, key_down: &KeyDown, steps: &[KeyCombination]) -> bool` is pure and mutates nothing: true when `!steps.is_empty()` and (`matching::is_trigger_key(&steps[0], key_down.vk)` or a pending entry for `steps` exists) and the shape was not already fed by this key-down (`key_down.event`, D7). The event number is a field of the context struct (I2), so this call adds no argument.

**Why.** On an unrelated key-down a shape cannot change, so its `when:` must not be asked: a title condition reads the foreground window's title on the hook thread, which is what `src/engine/mod.rs:1090-1092` and `book/src/config/kinds.md:170` call out. The documented rule that a false `when:` neither advances nor resets a pending entry (`book/src/config/kinds.md:82`) is kept: the condition is still asked before any mutation, and a false one `continue`s.

**Consequence to state.** The expired-entry drop (`src/engine/sequences.rs:86`, `src/engine/chords.rs:86-88`) now runs only when the shape is consulted, not on every key-down. No outcome changes: `on_key_down` still drops expired entries before it matches, and an entry that no key-down consults is dropped by its own timer — the timer that armed it (item 2.2).

**Cost, and what it removes.** `would_consult` short-circuits in this order: `!steps.is_empty()`, then `is_trigger_key(&steps[0], key_down.vk)` **or** a pending entry for `steps` exists (`position(|p| p.steps == steps)`, `src/engine/sequences.rs:89`), and only then the fed-once rules 1 and 2 of D7. So on an unrelated key-down with no pending shape it costs one `is_trigger_key` scan **and** one pending lookup per `sequence` binding — the `done` scan is not reached — plus one `chord_contains` scan per `chord` binding, and no condition. On a key-down that **does** consult a sequence, the fed-once rules run **twice**, once here and once inside `on_key_down` (finding M3); a chord has no `would_consult`, so its rules run once, and a second chord binding with an already-fed shape still asks its `when:`. Removed from the unrelated key-down: the condition's work — `Condition::evaluate` (`src/data/condition.rs:55`), which for `TitleContains` allocates two `String`s (`condition.rs:63`) and for `AppEquals` or `TitleEquals` two more only when the text is not ASCII (`condition.rs:80-86`: `equal_ignoring_case` compares ASCII byte by byte without allocating, so the two `String`s exist only for a non-ASCII title or executable name), and for a title condition the live title read through the foreground cache (`GetWindowTextW` and its `String`), about 0.2 µs at the median by 2.5's R10 − R9 (`<orch>/p2-2.5-latency-trim/bench/H1.md:20-21`; the scope report's 1.7 µs is a pre-2.5 figure) — plus the whole feed of the shape. Nothing is added.

### D7: One key-down feeds one shape once (known issue 19)

**What.** A per-key-down number and a fed-once record per table:

```rust
struct Ids { generation: u32, last_seq: u64, last_event: u64 }
impl Ids { fn next_event(&mut self) -> u64 { self.last_event = self.last_event.wrapping_add(1); self.last_event } }

struct PendingSequence { /* … */ fed_event: u64 }
struct PendingChord    { /* … */ fed_event: u64 }

pub(super) struct Sequences { pending: Vec<PendingSequence>, done: Vec<PendingSequence> }
pub(super) struct Chords    { pending: Vec<PendingChord>,    done: Vec<PendingChord> }

impl Sequences { pub(super) fn begin_key_down(&mut self) { self.done.clear(); } }
impl Chords    { pub(super) fn begin_key_down(&mut self) { self.done.clear(); } }
```

`Engine::on_key_down` takes `let event = self.ids.next_event();` once, at the top, before the binding loop (`src/engine/mod.rs:780-783`), and calls `begin_key_down()` on **both** tables there — for every key-down, repeats included, so that no record can outlive the key-down it belongs to. `Ids` is at `src/engine/mod.rs:352-375`; `last_event` wraps and is never reset, like `last_seq`.

The rules, in `Sequences::on_key_down` and `Chords::on_key_down`, before any mutation:

1. A shape present in `done` (`done.iter().any(|p| p.steps == steps)` for a sequence, `same_keys(&p.chord_keys, keys)` for a chord, `src/engine/chords.rs:141-143`) → `NotMatching` / `NotInChord`, nothing touched.
2. A pending entry for this shape whose `fed_event == key_down.event` → the same, nothing touched.
3. On start, on advance and on wait, `fed_event = key_down.event`.
4. On completion the removed entry is **moved** into `done` — no allocation, and its `fed_event` already equals `key_down.event`. Both tables can complete more than one shape in one key-down, and each completion appends to `done`, so no shape is lost.
5. A bare abort marks nothing: the entry is removed and no shape was fed, so a later binding with the same shape may still start it.
6. `would_consult` (D6) returns false for a shape already fed by this key-down (rules 1 and 2), so the second binding does not read its condition either.

**Why a list and not a slot (finding I1).** Two shapes of one table can complete in the same key-down — the chord case of C10's three-binding red does exactly that — and a single `completed: Option<(u64, Vec<..>)>` slot would let the second completion overwrite the first, so the first shape could be fed again by the next binding. A `Vec` per table, cleared once per key-down, costs one `clear()` (a length store) and, on completion, one move of an entry that already exists. **Rejected:** a single slot per table (above); a per-key-down `Vec<(u64, Shape)>` owned by `Engine` holding copies of the shapes (allocates, and copies what the entry already owns); a `HashSet` of shape hashes (allocation and hashing on the key path); proving that one key-down cannot complete two shapes of one table (the three-binding case is a counterexample).

**Also rejected.** A per-binding "already fed" flag (needs a map keyed by binding — an allocation on the key path); skipping the second binding by index in `mod.rs` (the *shape* is what must be fed once, not the binding: two bindings with different steps are independent, and the pending entry is keyed by steps, `sequences.rs:89`); a generation counter instead of an event number (generations change on resets, which do not happen inside a key-down).

**Why.** Known issue 19 (`book/src/config/known-issues.md:51`, `book/src/config/kinds.md:91`). On `master` two `[F13,F13]` bindings complete on the **first** press, two `[F13,F14]` bindings fire the **second** binding's action, and a `[J,K]` chord bound twice fires **again** for a further J inside the window. One key-down must feed one shape once, and the first binding in file order fires. The module doc at `src/engine/sequences.rs:8-10` is corrected to say so.

**No reset needed.** `Engine::reset` rebuilds both structs (`src/engine/mod.rs:761-762`), and `done` is cleared at every key-down, so a stale record can never be read.

**Cost.** One `wrapping_add` per key-down, two `clear()` calls, and one `u64` compare per consulted shape; `done` grows only to the number of shapes that complete in one key-down, and `clear()` keeps its capacity, so no allocation after the first completion of a run.

### D8: FU-O1 — the oracle needs no binding identity in its claim

**Ruling.** Lane 2's claim-by-key rule needs no binding identity in its claim, and the claim stays as it is; what the oracle cannot see — which fire consumed which record — is asserted by this lane's scripted test. What the code does: one `Engine::on_timer` call resolves at most one record of a key, the `DueHold` or the press whose `seq` the token carries (`src/engine/gestures.rs:374-410`), and then `fire_closed_windows` may add the waiting Taps whose windows that call closed (`gestures.rs:413-441`); but one **step** of the harness runs every timer that fell due, earliest first, and records them in one `Step` (`advance_ms`, `src/engine/testing.rs:680-719`, one `push_step` at `:717`). So a `DueHold` and an `AwaitSecond` of one key **do** fire in one step, with two identities in `Step.consumed` (`src/engine/testing.rs:199`), and the shape is reachable: the script below reaches it. The oracle pairs each fire with the unclaimed identity of `step.consumed` that its binding's keys accept and whose press number is smallest (`min_by_key(|id| (number_of(id).unwrap_or(u32::MAX), id.1))`, `src/engine/testing.rs:1315-1320`), so a **swap** of the two identities is invisible to it: both identities name CapsLock, both bindings accept CapsLock, and the smaller press number wins either way. **What D8 concludes about the pairing:** the pairing is not the oracle's claim and must not become it; it is asserted by the scripted test, which knows which token each record was armed with.

**Deliverable.** A tenth `Config` named `shared_key_groups`, appended **last** in `CONFIGS` (`src/engine/properties.rs:136-229`, after `tap_double_tap`, so the other configs keep their scripts — the seed is `seed * 0x100 + index`, `properties.rs:492`):

```ron
( bindings: [
    (keys: "Ctrl+CapsLock", action: SwitchLanguage, trigger: Hold(200)),
    (keys: "CapsLock", action: ToggleCapsLock, trigger: Tap(200)),
    (keys: "CapsLock", action: PressKey("LShift"), trigger: DoubleTap(300)),
] )
```

plus one deterministic scripted test in `properties.rs`, run with `check_one_gesture_per_press(marker_keys(&markers))` on (`src/engine/testing.rs:225-228`) after `with_markers(bindings_of(config))`, over this script:

| Step | Calls | What it arms |
|---|---|---|
| 1 | `down("LCtrl")`, `down("CapsLock")` | press 1: the `Ctrl+CapsLock` `Hold(200)` group wins and arms the Hold timer — token `s1`, `TimerSlot::Gesture(CapsLock)`, due +200 ms |
| 2 | `advance_ms_stalled(250)` (`src/engine/testing.rs:725`) | the clock passes the Hold term; the timer has not run |
| 3 | `up("CapsLock")` | `now >= hold.due`, so `release` pushes a `DueHold` (`src/engine/gestures.rs:270-275`) and the Hold timer stays queued |
| 4 | `up("LCtrl")`, `down("CapsLock")`, `up("CapsLock")` | press 2: the `CapsLock` `Tap(200)` + `DoubleTap(300)` group wins; the key-up inside both windows pushes an `AwaitSecond` with a deferred Tap (`gestures.rs:284-294`) and arms its window timer — token `s2`, due +300 ms |
| 5 | `advance_ms_stalled(400)`, `advance_ms(0)` | both timers are due; **one** `advance_ms` call runs both and records **one** step |

The step of row 5 is the shape: the Hold's timer fires first (`SwitchLanguage`, identity `(CapsLock, s1)`), the window timer second (the deferred Tap, `ToggleCapsLock`, identity `(CapsLock, s2)`). `fire_closed_windows` adds nothing on either call, because the `AwaitSecond` window is still open when the Hold's timer runs and its record is gone by the time its own timer runs (`src/engine/gestures.rs:406-409`).

The test asserts three things, and **all three must hold**:

1. **The oracle's invariant.** No `(vk, seq)` identity is consumed twice across the whole script, and each step's `consumed.len()` equals the number of marker fires in that step (`src/engine/testing.rs:199`).
2. **That the shape was reached.** Exactly one step has two marker fires, and mapping them through `unmark` (`properties.rs`) gives `[SwitchLanguage, ToggleCapsLock]` in that order; that step's `consumed.len() == 2`, both identities name `VK_CAPITAL`, and their two `seq` values differ. Without this the test would also pass on a run that never produced the shape.
3. **The pairing.** `s1` is the `seq` of the `TimerSlot::Gesture(VK_CAPITAL)` token in the `armed` list of the step of row 1, and `s2` the one in the `armed` list of the key-up step of row 4 (`Step.armed`, `src/engine/testing.rs:194`, read through `slot_seq`, `properties.rs`); the test asserts `consumed == vec![(VK_CAPITAL.0, s1), (VK_CAPITAL.0, s2)]`. **A swap fails this assertion**, with `left: [(0x0014, s2), (0x0014, s1)]`, and the oracle does not catch a swap because it re-pairs by the smallest press number.

A per-step "one key" assertion is not an engine invariant and is not used. The 10 000-script test then counts `2 * 10 * 556 = 11 120` scripts (`properties.rs:815-822`); its assertion is `>= 10_000`, so it stays green, and every property runs one config more.

**Pre-declared branch.** The developer runs the property tests on the parent with the new config. If any **property** is red on the parent, the config leaves `CONFIGS` (the scripted test stays), and the defect is filed as **FU-O2** in `<orch>/phase-3/follow-ups.md`. FU-O2 is for a red property only. If the **scripted test** itself is red on the parent, the developer stops at C14 and reports to the orchestrator **which of the three assertions failed and the step it failed on**; the assertion is neither weakened nor deleted, FU-O2 is not filed, and no engine fix is in scope.

**Rejected.** Adding the binding identity to the oracle's claim (the claim is checked per identity and per press, and a binding identity would make it depend on binding order rather than on the engine's records; the pairing the oracle cannot see is asserted by the scripted test instead); a per-step "one key" assertion (not an engine invariant — one step legitimately fires a `DueHold` and an `AwaitSecond` of one key); leaving FU-O1 open (this lane owns it).

### D9: Bookkeeping and documentation

**Code comments and rustdoc.** `src/config/schema.rs:123` becomes `sequence: (steps: ["F13", "F14"])` and `:134` `chord: (keys: ["F13", "F14"])` — they name `g, g` and `j, k` today, keys that are typed. The module doc of `src/engine/sequences.rs:1-23` is rewritten where it states the step rule (`:6-8`), the shared slot (`:8-10`) and the key-up suppression (`:18-23`). The module doc of `src/engine/mod.rs` changes at `:202-204` (rule 4: the `when:` of `Sequence` and `Chord` is asked after the shape could be affected), `:215-217` (rule 5 loses the completion mark) and `:247-249` (KS-15 and KS-16 are no longer known defects).

**CHANGELOG `[Unreleased]`.** Fixed: KS-15, KS-16, F1 of item 2.3 (roadmap 3.2), known issue 19. Changed: **Breaking:** sequence steps match modifiers exactly and `allow_extra_modifiers` is accepted on `sequence` (owner decision, roadmap 3.2); `when:` is asked after the match for `sequence` and `chord` (roadmap 3.2/3.5).

**README.md.** `:652` (the flag row: "A load error on `sequence` and `chord`"), `:397-398` (the two kind rows), `:414-416` (the Emacs example) and `:421` (the suppression note), `:309-317` and `:353-357` (the exact-modifier prose), `:976`.

**`src/config/default_config.ron`.** `:217-220` (the flag note), `:19-37` (the kinds header), `:351-364` (the commented examples).

**Book config pages.** `book/src/config/kinds.md` §8.1 (the loader bullet that calls the flag an error), §8.2 items 2, 5, 6, 10 (`:74`, `:77`, `:78`, `:82`), §8.3 (`:91`), §8.4 (`:97`, `:100`), §9.2 items 4, 6, 8 (`:142`, `:144`, `:146`), §9.3 (`:149`); `known-issues.md` rows 17-19 (`:49-51`) and its "as of" line (`:6`); `triggers-conditions.md` §12.4 (`:225-226`); `matching.md` §16.2 (`:174`, `:181`); `structure.md` `:151` and `:185`; `errors.md` §18.7 (`:284-287`) and `:171`.

**Which commit carries which edit (finding I5).** The anchors are `master`'s line numbers; a commit that edits an earlier line of the same file re-locates the later ones.

| Item | Commit |
|---|---|
| `book/src/config/known-issues.md` row 17 (`:49`, KS-15) | C3 |
| `known-issues.md` row 18 (`:50`, KS-16) | C5 |
| `known-issues.md` row 19 (`:51`) | C11 |
| `known-issues.md` "as of" line (`:6`) | C16 |
| `kinds.md` §8.2 item 2 (`:74`: the subset test becomes the trigger-key rule), §8.4 KS-15 (`:97`) | C3 |
| `kinds.md` §8.2 item 6 (`:78`: the wait exception), §8.4 KS-16 (`:100`), and the sided-wait sentence of D2 | C5 |
| `kinds.md` §8.1 (the loader bullet that calls the flag an error) | C7 |
| `kinds.md` §8.2 item 5 (`:77`), §9.2 item 4 (`:142`) — both describe the completion mark | C9 |
| `kinds.md` §9.3 (`:149`) | C9 checks it and leaves it: the trap it describes is the chord's own key-down suppression, which F1 does not touch |
| `kinds.md` §8.3 (`:91`: the identical-step-list warning), §9.2 item 8 (`:146`: the second binding opening a new attempt) | C11 |
| `kinds.md` §8.2 item 10 (`:82`), §9.2 item 6 (`:144`) — the `when:` is asked only when the shape could change | C13 |
| `triggers-conditions.md` §12.4 (`:225-226`) | C13 |
| `matching.md` §16.2 (`:174`, `:181`) | C13 |
| `errors.md` row 17 (`:171`: the flag's load message) | C7 |
| `errors.md` §18.7 (`:284-287`: a bullet for two bindings with the same steps and different `when:`) | C11 |
| `errors.md` §18.6 (`:195`, the duplicate warning row) | C11 checks it and leaves it: the loader's warning condition does not change |
| `structure.md` `:151` (the `allow_extra_modifiers` row) and `:185` (the per-kind table) | C7 |
| `README.md` `:652`, `:309-317`, `:353-357` (incl. `:316`), `:390-431` (kind rows `:397-398`, examples `:407`, `:411`, the suppression note `:421`, restrictions `:425-431`), `:976` | C7 |
| `README.md` the Emacs example (`:414-416`, "Ctrl held throughout") | C5 |
| `src/config/default_config.ron` `:217-220`, `:19-37`, `:351-364` | C7 |
| `src/config/schema.rs` the two rustdoc examples (`:123`, `:134`) | C16 — doc hygiene, tied to no behaviour change |
| `src/engine/sequences.rs` module doc `:6-8` (step rule), `:8-10` (shared slot), `:18-23` (key-up suppression) | C3, C11, C9 |
| `src/engine/mod.rs` `:247-249` (the known-defects line) | C3 narrows it to KS-16, C5 deletes it |
| `src/engine/mod.rs` `:202-204` (rule 4) / `:215-217` (rule 5) | C13 / C9 |
| `CHANGELOG.md` `[Unreleased]` | C3, C5, C7, C9, C11, C13 |

**Where each edit goes.** The table above is the rule: the prose that changes meaning goes in the commit that changes the meaning (C3, C5, C7, C9, C11, C13). One final `Docs:` commit re-pins every permalink the lane moved and every "Facts describe commit" line (`kinds.md:3`, `known-issues.md:6`, `triggers-conditions.md:3`, `matching.md:3`, `structure.md:8`, `errors.md:3`), carries the two `schema.rs` rustdoc examples (they change no behaviour, so they ride with the docs commit), runs every published RON example through `cfgcheck` (`book/src/methodology.md:376-411`, `:461-473`, output read with `2>&1`) and builds the book outside the repository (`methodology.md:627-634`).

**Not this lane.** `book/src/architecture.md`, the status lines of `book/src/roadmap.md` and `book/src/audit.md`, and `book/src/gaps.md` go to the phase book sync; their `file:line` anchors are in the re-location table above.

### D10: The bench gate this lane carries, and R20

**The inherited gate is vacuous.** "H R19w p50 ≤ H R19 p50 + 0.1 µs" compares two rows built by `r19_unbound_key` (`src/bench.rs:841-849`), which alternates `WM_KEYDOWN` and `WM_KEYUP` and times both, so both medians land on the key-up half (`<orch>/p3-3.2-seq-chord-matching/notes-from-lane-1.md`). It must not be accepted as it stands.

**Decision: option 2 of `notes-from-lane-1.md`, a different statistic on the existing rows.** `Row` (`src/bench.rs:209-213`) gains `key_down: Option<Vec<Duration>>`; `r19_unbound_key` keeps timing both halves and the caller splits the samples by parity (even indices are key-downs); the table writer (`src/bench.rs:1955-1976`) emits one extra line for a row that has it, `| <id> (key-down samples) | <what> | <summary> |`. No new row id, no change of what is timed, no change to lane 1's construction of R19 and R19w (`bench.rs:836-849`, `:889-907`).

**The gate becomes: H R19w key-down mean ≤ H R19 key-down mean + 0.1 µs.** The tester runs the bench on P and on H in one session, three runs each, with the command documented at `src/bench.rs:10`; the row is counted apart and never as a pass.

**Aggregation and noise (finding M4).** Each row's value is the **median of its three run means**; a row's spread is `max − min` of those three means. The diagnostic probe on P passes when R19w's key-down value exceeds R19's by more than the larger of the two rows' spreads; if it does not, the tester reruns the whole session once, and if it is still inside the spread the gate is reported `NOT MEASURED` — never as passed. The same rule applies to the gate on H: a difference inside the larger spread is a rerun, not a breach; a difference outside it is a defect unless this cut justified the work, and it does not. The `NOT MEASURED` rule for an untitled foreground window (`src/bench.rs:895-907`) stays as it is.

**A diagnostic probe on P comes first.** On the parent, R19w's key-down mean must exceed R19's; otherwise the row cannot show the cost it is meant to show, and the gate is reported `NOT MEASURED`, not passed. P is the branch at the bench commit C1, as 2.5's D13 prescribes (`<orch>/p2-2.5-latency-trim/cut.md` D13). The probe is a measurement, not a change.

**The rest of the rules.** The R19 family's p99 ≤ 100 µs still gates; R1 may move down; R2–R18 stay within the CLAUDE.md rules; R19w may be `NOT MEASURED` when the foreground window has no title (`src/bench.rs:895-907`), and the tester must report the row's status.

**R20, evidence only, never a gate.** `Engine::on_key` over a sequence start and completion, using `TYPING_CONFIG`'s `(sequence: (steps: ["F13", "F16"]), action: SwitchLanguage)` (`src/bench.rs:303`): a script `[(0, down F13), (30, up F13), (30, down F16), (30, up F16)]` cycled to `events` events per sample, batch-timed exactly like `r19e_engine` (`bench.rs:914-931`) — a fresh `BenchEnv` and a fresh `Engine` per sample, `measured.push(begun.elapsed() / divisor)`. It shows what the deleted `Vec` per completion was worth; it gates nothing.

## Win32 API choices

This lane adds **no** Win32 call, **no** hook or raw-input registration and **no** input synthesis. Every change is in `src/engine`, which is `#![forbid(unsafe_code)]` (`src/engine/mod.rs:251`; the module-doc paragraph that names it is at `:31-37`) and reaches the OS only through the `Env` the caller passes.

| Purpose | `windows` path | Feature flag | Thread | Errors | Doc |
|---|---|---|---|---|---|
| nothing added | — | — | — | — | — |
| removed from unrelated key-downs: the live title read of a title condition | `windows::Win32::UI::WindowsAndMessaging::GetWindowTextW`, reached through `src/platform/foreground.rs` | `Win32_UI_WindowsAndMessaging` (present, `Cargo.toml:45`) | hook thread | unchanged; the read is not this lane's | [GetWindowTextW](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getwindowtextw) |

The one Win32 fact the lane leans on is the documented behaviour of that read: for a window owned by another process `GetWindowTextW` retrieves the caption text and, if there is none, returns an empty string without sending a message, "so that an application can call GetWindowText without becoming unresponsive if the target window is hung" ([GetWindowTextW](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getwindowtextw)). D6 removes that read from key-downs that cannot change a shape; it does not change how or where the read happens.

Not touched, and therefore not re-decided here: `GetAsyncKeyState` (the witness, the KS-05 blocker read and the clear-only check stay exactly as they are), `SendInput` and the injected-event sentinel (this lane adds no synthesis, so there is no new sentinel path), `SetWindowsHookEx`/`SetWinEventHook`/`RegisterRawInputDevices` (nothing new goes through `hook::installer`), the named pipe, the registry and the manifest.

## Latency on the key path

| Event | Before | After | Net |
|---|---|---|---|
| non-repeat key-down of an unrelated key, no pending shape | every `sequence` and `chord` binding evaluates its `when:` — for `TitleContains` two `String`s (`src/data/condition.rs:63`) and the live title read, about 0.2 µs at the median by 2.5's R10 − R9 (`<orch>/p2-2.5-latency-trim/bench/H1.md:20-21`) — and feeds its shape | one `is_trigger_key` scan **and** one pending lookup (`position(|p| p.steps == steps)`, `src/engine/sequences.rs:89`) per `sequence` binding, the `done` scan not reached (`would_consult` short-circuits, D6); one `chord_contains` scan per `chord` binding; no condition, no feed | less work; the added cost is one step-list comparison per `sequence` binding; no allocation, no Win32 call, no lock |
| non-repeat key-down that consults a shape | condition, then feed | `would_consult` / `chord_contains`, then condition, then feed | for a `sequence` binding the fed-once rules 1-2 of D7 run **twice**, once in `would_consult` and once in `on_key_down`: two pending lookups, two `done` scans, two `fed_event` compares, plus one `is_trigger_key` scan. For a `chord` binding they run **once** (there is no `would_consult` for chords), and a second chord binding with an already-fed shape still asks its `when:` |
| key-down that starts, advances, waits or completes | — | `Ids::next_event`, two `begin_key_down` clears, the per-arm `Ids::next_seq`, the `fed_event` store, the `done` lookup and the move into `done`, and on an arming outcome one `set_token` indexed store | one `wrapping_add` per key-down plus one per consulted arm (unchanged from `master`), two length stores, one `u64` compare plus one shape compare per consulted shape, one indexed store per arming outcome; no allocation after the first completion of a run |
| completion | one `Vec` per completion (`last_step_keys`, chord `keys`) and one `mark_completed` per key | nothing | one allocation and two loops removed |
| auto-repeat | — | — | unchanged: both arms still `continue` on `was_repeat` |
| key-up | — | — | unchanged |

No Win32 call, no lock, no blocking call, no timer, no wake-up and no allocation is added on any path. Nothing heavy runs in the low-level callback: the changes are pure data decisions inside `Engine::on_key`.

Measured by: R19w's key-down mean against R19's (the gate, D10), the R19 family's p99 ≤ 100 µs, R1 (may move down), R2–R18 (unchanged rules) and the evidence row R20.

**What those rows measure, and what they do not (finding M3).** R19w's key-down mean is the unrelated-key row against the fifty-binding config, which carries four chords and four sequences (`src/bench.rs:460-468`), so it measures the pending lookup. R20 measures the consulted-shape row — `Engine::on_key` over a start and a completion of `TYPING_CONFIG`'s single `["F13","F16"]` (`src/bench.rs:303`, D10) — so the double lookup is inside it, but R20 is evidence and never a gate. **Why the double lookup stays:** carrying `would_consult`'s verdict into `on_key_down` would need an eighth parameter and an `#[allow]`, and dropping the fed-once check from `would_consult` would cost one condition evaluation per consulted binding, which for a title condition is a live `GetWindowTextW` read on the hook thread (`src/engine/mod.rs:1090-1092`).

## Touch set

| File | Change | Why |
|---|---|---|
| `src/engine/sequences.rs` | the step predicate (D1), `set_token` and the `entry` index of `Advanced` (D1), `SequenceOutcome::Waiting` (D2), `Completed { action }` and the deleted `last_step_keys` (D5), `would_consult` (D6), `fed_event`, `done` and `begin_key_down` (D7), the module doc (D9), the unit tests | the lane's core |
| `src/engine/chords.rs` | the `KeyDown` call shape, `set_token` and the `entry` index of `Started` (D1), `Completed { action }` (D5), `matching::chord_contains` as the first guard (D6), `fed_event`, `done` and `begin_key_down` (D7), the deleted `completed_reports_the_pressed_codes` | F1, the `when:` order, known issue 19 |
| `src/engine/matching.rs` | `names_modifier` (D2), `chord_contains` (D6), the module doc | the pure predicates, next to `combo_matches` |
| `src/engine/keys.rs` | delete `mark_completed` and its unit test (D5) | F1 |
| `src/engine/mod.rs` | the `KeyDown` context struct, its two call sites, the per-arm `Ids::next_seq` and the two `set_token` calls (D1), `Ids::last_event`, `next_event` and the two `begin_key_down` calls (D7), the two arms reordered (D6), the two marking loops deleted (D5), the module doc rules (D9), the new `ForegroundForbiddenEnv` test | the engine's entry point |
| `src/engine/scenarios.rs` | the two deadline pins (C3), the sided-wait pin (C5), the two rewritten step-0-modifier scenarios (C7) and the new scenarios of C2, C4, C6, C8, C10, C12 | acceptance |
| `src/engine/properties.rs` | the tenth config `shared_key_groups` and one scripted test (D8) | FU-O1 |
| `src/config/loader.rs` | the `chord`-only rejection, the message, the renamed test (D3) | the flag on `sequence` |
| `src/config/schema.rs` | the field's rustdoc (D3) and the two examples (D9) | the flag and the typed-key examples |
| `src/data/binding.rs` | the field's rustdoc (D3) | the flag |
| `src/bench.rs` | `Row::key_down`, the parity split, the extra writer line, R20 (D10) | the gate and the evidence row |
| `src/config/default_config.ron` | the flag note `:217-220`, the kinds header `:19-37`, the commented examples `:351-364` | no hidden behaviour change |
| `README.md` | `:309-317`, `:353-357`, `:390-431`, `:652`, `:976` | the same |
| `CHANGELOG.md` | `[Unreleased]` Fixed and Changed entries (D9) | the same |
| `book/src/config/kinds.md`, `known-issues.md`, `triggers-conditions.md`, `matching.md`, `structure.md`, `errors.md` | the sections D9 lists, then the permalinks and the "Facts describe commit" lines | the public reference |

**Not touched.** `src/hook/*`, `src/core/*`, `src/platform/*`, `src/logging/*`, `src/ipc.rs`, `src/system/*`, `src/data/sequence.rs`, `src/engine/gestures.rs`, `src/engine/winner.rs`, `src/engine/resync.rs`, `src/engine/modifiers.rs`. Lane 2's fire collector and its five append sites in `gestures.rs` stay where they are (`notes-from-lane-2.md`), because D8 changes no gesture code. `src/scan.rs` is untouched; if a scan is added, it uses `scan::code_lines` (`src/scan.rs:1-10`), not a line-based helper.

## Commits, in order

Branch `fix/sequence-chord-matching` from `master` (`ad57808`). One coherent item per commit, subject `<Area>: <what>`; every message ends with a blank line and `Co-Authored-By: Claude <model> 5.5 <noreply@anthropic.com>` naming the model that wrote it. Fix rounds add follow-up commits and never amend.

Every commit compiles and passes `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings` and `cargo test --locked`, **except** the declared red commits (C2, C4, C6, C8, C10, C12), which fail `cargo test` for the stated reason and nothing else. A red commit names the tree it runs on: that tree holds both the code the test observes and the test.

### C1 — `Bench: split the key-down samples of R19 and R19w, and add R20`

- **Red-first:** none; this commit measures, it changes no behaviour. It must be first, because P is the branch at this commit (D10).
- **Touches:** `src/bench.rs`.
- **What:** `Row` (`bench.rs:209-213`) gains `key_down: Option<Vec<Duration>>`; a helper takes the even indices of `r19_unbound_key`'s samples (index 0 is `WM_KEYDOWN`, `bench.rs:841-849`); the rows R19 and R19w (`bench.rs:1885`, `:895-907`) fill it; the writer (`bench.rs:1955-1976`) prints `| <id> (key-down samples) | <what> | <summary> |` for a row that has it. R20 is added as in D10, batch-timed like `r19e_engine` (`bench.rs:914-931`), using `TYPING_CONFIG`'s `["F13","F16"]` (`bench.rs:303`). The row-id list (`bench.rs:1840-1895`) gains R20; the row doc (`bench.rs:20-160`) gains the key-down line and R20.
- **Invariant:** what is timed does not change; lane 1's rows keep their samples and their `NOT MEASURED` rule.
- **Gate:** green.

### C2 — `Tests: a sequence step ignores a key that is not its own (KS-15)`

- **Red-first, on the C1 tree.** Unit tests in `engine::sequences::tests`:
  - `sequence_completes_on_rollover_of_unrelated_key` (the audit's test, ported and inverted): `[F13, F13]`; with F13 held, a key-down of A gives `NotMatching`. **PREDICTED RED:** `SequenceOutcome::Completed { .. }`, because `keys_down(&steps[1], held)` (`sequences.rs:91`) is satisfied by the held F13.
  - `an_unrelated_key_does_not_rearm_a_pending_entry`: `[F13, F14]`; with F13 held, A gives `NotMatching`. **PREDICTED RED:** `Advanced { .. }`, because the abort falls through to the step-0 test, which `keys_down` (`sequences.rs:114`) satisfies.
- **Scenarios** in `engine::scenarios`: `a_rollover_key_does_not_complete_a_sequence` (`["F13","F13"]`, F13 held, A passes and fires nothing) and `a_rollover_key_does_not_rearm_a_sequence` (`["F13","F14"]`, F13 held, A passes, then F14 passes). **PREDICTED RED:** in the first, A is suppressed and the action fires; in the second, A is suppressed and F14 then completes and fires.
  - `a_modifier_pressed_after_a_step_does_not_start_the_sequence` — `["Ctrl+X","Ctrl+S"]`: X pressed without Ctrl passes and starts nothing; Ctrl pressed while X is held passes and starts nothing. **PREDICTED RED:** Ctrl pressed while X is held is suppressed and arms the sequence, because the step-0 test is `keys_down` alone.
- **Touches:** `src/engine/sequences.rs` (tests), `src/engine/scenarios.rs`.
- **Gate:** `cargo test` fails on exactly these five tests.

### C3 — `Engine: a sequence step counts only on its own trigger key`

- **Makes C2 green.**
- **Touches:** `src/engine/sequences.rs`, `src/engine/chords.rs` (the signature, `set_token` and the call site), `src/engine/mod.rs` (the `KeyDown` context struct, the call sites at `:879-885`, `:926-928`, and the per-arm token with its `set_token` call), `src/engine/scenarios.rs` (the two deadline pins), `book/src/config/kinds.md` (§8.2 item 2 `:74`, §8.4 KS-15 `:97`), `book/src/config/known-issues.md` (row 17 `:49`), `CHANGELOG.md`.
- **What:** the `KeyDown { vk, now }` context struct of D1 is added next to the shape modules and both `on_key_down` functions take `&KeyDown` (finding I2); the interim predicate `matching::is_trigger_key(&steps[n], key_down.vk) && matching::keys_down(&steps[n], held)` replaces both tests. The token moves out of the context and into the arm (round-2 finding I1): each arm takes `Ids::next_seq()` where `master` takes it (`src/engine/mod.rs:878`, `:910`), `SequenceOutcome::Advanced` and `ChordOutcome::Started` gain the `entry` index, both tables gain `set_token`, and `entry.seq = seq` leaves `src/engine/sequences.rs:95`. No chord behaviour changes. The module doc of `sequences.rs:6-8` states the rule, and `mod.rs:247-249` is narrowed to KS-16 alone. The shape-module unit tests are updated to build a `KeyDown` and to match `Advanced { due, entry: _ }` / `Started { due, entry: _ }`.
  - **Two pins join this commit (round-2 finding I1).** `two_chords_with_different_windows_keep_their_own_deadline`: chords `["J","K"]` window 50 ms → `SwitchLanguage` and `["J","L"]` window 2000 ms → `ToggleCapsLock`; down J (both entries armed, both suppressed), `advance_ms_stalled(60)`, `advance_ms(0)` (the 50 ms timer expires **only** its own entry), down L suppressed and firing `ToggleCapsLock`. `two_sequences_with_different_gaps_keep_their_own_deadline`: `["F13","F14"]` `max_gap` 200 ms → `SwitchLanguage` and `["F13","F15"]` `max_gap` 2000 ms → `ToggleCapsLock`; down F13, up F13, `advance_ms_stalled(300)`, `advance_ms(0)`, down F15 suppressed and firing `ToggleCapsLock`.
  - **They are pins, not reds, and the ruling's letter is not met.** `master` is already correct for this shape (`next_seq` per arm), so both are green on `master`, on this commit and on every later tree of the plan, and red only on revision 2's shape of this commit, which is not built. To see the red, the developer applies a scratch edit that adds a `seq` field to `KeyDown` and lets both arms read it, runs the two tests, sees both fail (`down L` and `down F15` fire nothing, because `expire` removed both entries at the earlier deadline), and reverts the scratch edit. **The scratch edit is never committed.** **Before C4 the developer records the proof in `impl.md`** — the scratch diff, the two failure messages verbatim, that they are the predicted ones (`down L` and `down F15` fire nothing), and that the working tree is clean after the revert; the lane spec already makes `impl.md` the place where a mutation proof is shown (`<orch>/p3-3.2-seq-chord-matching/spec.md:32-33`) — and enters the two deadline tests in the lane's ledger as **pins**, not reds.
- **Invariant:** `max_gap`, the deadline and the suppression of starting and advancing key-downs are untouched, and **the token's numbering is untouched** — one number per consulted arm, consumed whether or not that arm arms anything, exactly as `master`. What moves is the token's **storage**: the shape module no longer stores it, the engine does, through `set_token`, so every arming entry keeps a number of its own and `expire` removes that entry and no other (D1). The outcome enum gains the `entry` index on the two arming variants and nothing else. No signature carries more than **seven parameters including `self`**, which is clippy's default threshold with zero margin, so no `#[allow(clippy::too_many_arguments)]` appears (finding M1).
- **Gate:** green.

### C4 — `Tests: a modifier pressed on a later step waits (KS-16)`

- **Red-first, on the C3 tree.** Unit tests in `engine::sequences::tests`, written so that they compile before the fix:
  - `sequence_modifier_press_aborts_pending` (the audit's test, ported and inverted): `[F13, Ctrl+S]`; after step 0, a key-down of `VK_LCONTROL` with `{LCtrl}` held leaves the entry alive — asserted with `Sequences::is_live` (`src/engine/sequences.rs:145-147`) and "the outcome is not `Completed`" — and S with `{LCtrl, S}` held then gives `Completed`. **The test arms the number itself**, because after C3 the token is the engine's (D1): it takes the `entry` index out of step 0's `Advanced`, calls `sequences.set_token(entry, 7)` and asserts `is_live(7)`. **PREDICTED RED:** `is_live(7)` is false after the Ctrl press, because the entry was removed at `sequences.rs:108-110`.
  - `a_key_of_a_modifier_only_step_waits`: `[F13, Alt+Shift]`; after step 0, LAlt leaves the entry alive — with the number armed by the test through `set_token`, as above — and LShift completes it. **PREDICTED RED:** `is_live` is false after LAlt.
- **Scenario** `a_modifier_press_on_a_later_step_waits`: `["F13","Ctrl+S"]` — down F13 suppressed, up F13, down LCtrl **passed**, down S suppressed and fires, up S suppressed, up LCtrl passed, with `check_nothing_stuck` and `check_press_symmetry`. **PREDICTED RED:** down S passes and nothing fires.
  - `ctrl_released_and_pressed_again_between_steps_completes` — `["Ctrl+X","Ctrl+S"]`: down LCtrl, down X (suppressed), up X, up LCtrl, down LCtrl (**passed**), down S (suppressed, fires). **PREDICTED RED:** the re-pressed Ctrl aborts the entry at `sequences.rs:108-110`, so S passes and nothing fires.
- **Touches:** `src/engine/sequences.rs` (tests), `src/engine/scenarios.rs`.
- **Gate:** `cargo test` fails on exactly these four tests.

### C5 — `Engine: a modifier the next step names waits`

- **Makes C4 green.**
- **Touches:** `src/engine/sequences.rs`, `src/engine/matching.rs`, `src/engine/mod.rs` (the new `Waiting` arm, and the known-defects line `:247-249` deleted), `src/engine/scenarios.rs` (the sided-wait pin), `book/src/config/kinds.md` (§8.2 item 6 `:78`, §8.4 KS-16 `:100`, and the sided-wait sentence of D2), `book/src/config/known-issues.md` (row 18 `:50`), `README.md` (the Emacs example `:414-416`, "Ctrl held throughout"), `CHANGELOG.md`.
- **What:** `SequenceOutcome::Waiting` (D2), `matching::names_modifier`, the `super::modifiers::ModifierSet` import with the comment that says which `ModifierSet` it is, and the three-way order of D2. C4's two unit tests are extended to assert `matches!(outcome, SequenceOutcome::Waiting)`. The book bullet states the asymmetry of D2 (finding M3): the wait is sided and the match is not, so for `["F13","LShift+F14"]` RShift still aborts the entry.
  - **The sided-wait pin (round-2 finding M2).** `a_sided_wait_does_not_survive_the_other_side_of_the_family` in `engine::scenarios`: `["F13","LShift+F14"]` — down F13 (suppressed), up F13, down LShift (**passes**, the entry waits), down RShift (**passes** and aborts the entry), up RShift, down F14 (**passes**, nothing fires), with `check_nothing_stuck`. RShift is released before F14 so that the completing key-down sees only the named side, and the script needs no time advance. It is green on `master` (no wait at all), on C3, on this commit and after C7, and **red if the wait is widened** to the other side of the family or to every modifier: the entry would survive RShift and F14 would complete and fire. It is not counted in this commit's gate.
- **Invariant:** a wait moves no deadline, asks for no timer and changes no record, and it **allocates no token** — `Waiting` carries no `entry`, so the arm has nothing to store (D1); the token discipline of item 2.2 is kept, with the number issued per arm.
- **Gate:** green.

### C6 — `Tests: a sequence step matches modifiers exactly`

- **Red-first, on the C5 tree.** Four reds, each of which can fail on that tree:
  - Unit, `engine::sequences::tests`: `a_step_does_not_match_with_an_unnamed_modifier_held` — `[F13, S]`, **step 0**: a key-down of F13 with `{LShift, F13}` held gives `NotMatching`. **PREDICTED RED:** `Advanced { .. }`, because the interim predicate has no modifier clause and `keys_down(&steps[0], held)` is satisfied.
  - Unit, `config::loader`: `allow_extra_modifiers_is_only_for_keys_and_sequence_bindings` — the flag loads on `keys` and on `sequence` and is an error on `chord`. **PREDICTED RED:** the `sequence` config fails to load with "applies only to `keys` bindings" (`loader.rs:499-504`).
  - Scenario: `an_unnamed_modifier_held_before_step_0_stops_the_sequence` — `["F13","Ctrl+S"]` with **LCtrl held before F13**: down LCtrl passes, down F13 **passes** and arms nothing, down S passes, nothing fires. **PREDICTED RED:** on the C5 tree F13 is suppressed, the entry arms, and S then completes and fires, because the interim predicate is `is_trigger_key && keys_down` while the final one is `combo_matches(F13, F13, {Ctrl, F13}, false)`, which is false.
  - Scenario: `allow_extra_modifiers_lets_a_later_step_match` — `["F13","Ctrl+S"]` with `allow_extra_modifiers: true`: Ctrl waits, Shift waits, S completes and fires. **PREDICTED RED:** the config does not load.
- **Coverage, not a red (finding I3).** `an_unnamed_modifier_breaks_a_later_step` — `["F13","Ctrl+S"]`, after F13: Ctrl passes, Shift passes and breaks the entry, S passes and nothing fires. It asserts only what is observable in a scenario (suppression, fires, nothing stuck), so it is **green on `master`, on the C5 tree and after C7**, and it is not counted in this commit's gate.
  - **After C7 it no longer pins the sided wait (round-2 finding M2).** With Shift still held when S is pressed, exact matching makes S fail the step whether or not the entry survived, so the scenario would stay green under a widened wait. What pins the sided wait from C5 on is **only** C5's `a_sided_wait_does_not_survive_the_other_side_of_the_family`; `a_key_of_a_modifier_only_step_waits` is coverage of the wait's existence and the second case of `sided_shift_in_a_sequence_step_matches_only_its_side` (`src/engine/scenarios.rs:1413`) is coverage of the match's sidedness, and both stay green under a widened wait.
- **Touches:** `src/engine/sequences.rs` (test), `src/config/loader.rs` (test), `src/engine/scenarios.rs`.
- **Gate:** `cargo test` fails on exactly the four reds above.

### C7 — `Engine: steps match modifiers exactly; allow_extra_modifiers on sequence`

- **Makes C6 green.** This is the **Breaking** commit.
- **Touches:** `src/engine/sequences.rs`, `src/engine/mod.rs`, `src/config/loader.rs`, `src/config/schema.rs`, `src/data/binding.rs`, `src/engine/scenarios.rs`, `src/config/default_config.ron` (`:217-220`, `:19-37`, `:351-364`), `README.md` (`:652`, `:309-317`, `:353-357` incl. `:316`, `:390-431`, `:976`), `CHANGELOG.md`, `book/src/config/kinds.md` (§8.1, the loader bullet), `book/src/config/structure.md` (`:151`, `:185`), `book/src/config/errors.md` (row 17 `:171`).
- **What:** the interim predicate becomes `matching::combo_matches(&steps[n], key_down.vk, held, allow_extra_modifiers)` and `on_key_down` takes the flag (D1); the loader rejects the flag for `Chord` only, with the new message, and the test is renamed (D3); the two rustdoc comments of D3 change; the two step-0-modifier scenarios are rewritten with the modifier pressed **after** step 0 — `sided_shift_in_a_sequence_step_matches_only_its_side` (`scenarios.rs:1413`, config `:1415`) and `win_in_the_last_sequence_step_does_not_swallow_its_key_up` (`scenarios.rs:1445`, config `:1448`).
- **Those two rewritten scenarios are this commit's evidence, not its reds (finding I3).** Both are red on `master` and green from C5 on, because C5 already made an unnamed modifier abort a pending entry; they are what a reviewer reads to see the Breaking change. C6's four reds are what the gate counts.
- **Invariant:** D1 is monotone — it only removes matches — so no key-down that passed before is suppressed by this commit. The lane as a whole is not monotone: D2 added suppressions at C5, and the safety argument is the per-key record plus press symmetry (risks).
- **Gate:** green.

### C8 — `Tests: a completed chord does not swallow the repeat of a key with no record (F1)`

- **Red-first, on the C7 tree.** Two scenarios in `engine::scenarios`:
  - `a_completed_chord_leaves_a_key_with_no_record_alone`: chord `["Shift","Space"]`, window 2000 — down LShift, up LShift, `down_unseen` LShift, `hidden_input_noted`, down Space (fires), `repeat` LShift **passes**, up LShift **passes**, with `check_nothing_stuck`. **PREDICTED RED:** `repeat LShift` is suppressed. The trace: the first drain after `down_unseen` leaves LShift out of the read, because the key-up event touched it (`src/engine/resync.rs:65-72`, `:91-108`); the second drain, from `hidden_input_noted`, reads it and takes the flag from the OS (`src/engine/keys.rs:104-116`), so LShift is held with an `Unknown` record; `mark_completed` (`keys.rs:254-261`) turns that into `Suppressed`, and the repeat's tail reads `is_blocked` (`src/engine/mod.rs:955-956`). `up LShift` passes on both trees, through the witness: the modelled OS has the key down (`src/engine/testing.rs:979-982`).
  - `a_completed_chord_does_not_swallow_the_repeat_of_a_swallowed_repeat` (the pin of finding M1): chord `["Alt","Space"]`, window 2000, plus `(keys: "LAlt", action: DoNothing, block_default: true, when: AppEquals("a.exe"))`, the scenario started with `.foreground("a.exe", "t")` (`src/engine/testing.rs:407-411`) — down LAlt, up LAlt, `down_unseen` LAlt, `hidden_input_noted`, `repeat` LAlt (the binding still matches, so the repeat is swallowed and recorded `RepeatSuppressed`), `.foreground("b.exe", "t").foreground_changed()` (`src/engine/testing.rs:547-558`), down Space (the chord completes; `expect_masked`), `repeat` LAlt **passes**, up LAlt **passes**, up Space suppressed, with `check_nothing_stuck`. **PREDICTED RED, two assertions:** `repeat LAlt` is suppressed, because `mark_completed` upgrades the `RepeatSuppressed` record to `Suppressed` and the repeat tail reads `is_blocked`; and no mask is asked at `down Space`, because `alt_or_win_down_in_windows` (`src/engine/keys.rs:298-309`) does not count a key whose record is `Suppressed` (`src/engine/keys.rs:213-216`). The chord sorts before the `keys` binding (two keys against one, `src/data/binding.rs:41-47`), and sequences and chords take no part in the winner election (`src/engine/winner.rs:19-21`), so at the first `down LAlt` both the chord's attempt and the binding's suppression apply. The script needs no time advance: the 2000 ms window covers all of it.
- **Touches:** `src/engine/scenarios.rs`.
- **Gate:** `cargo test` fails on exactly these two scenarios.

### C9 — `Engine: delete the completion mark and the outcome key lists`

- **Makes C8 green.**
- **Touches:** `src/engine/keys.rs`, `src/engine/sequences.rs`, `src/engine/chords.rs`, `src/engine/mod.rs`, `book/src/config/kinds.md` (§8.2 item 5 `:77`, §9.2 item 4 `:142`; §9.3 `:149` is read and left unchanged), `CHANGELOG.md`.
- **What:** the deletions of D5, the four adjusted unit tests (`sequences.rs:237-239`, `:329-332`, `:381-383`, `chords.rs:214`), the last sentence of module-doc rule 5 (`mod.rs:215-217`) and the key-up claim of the `sequences.rs` module doc (`:18-23`).
- **Invariant:** suppression still follows the key's own key-down: a key whose key-down was suppressed keeps its repeats and its key-up suppressed; a key whose key-down passed keeps them passing; a key with no record is decided by the bindings, and its key-up passes unless a binding swallowed one of its repeats. A key whose record is `RepeatSuppressed` keeps that record (D5, finding M1).
- **Gate:** green.

### C10 — `Tests: one key-down feeds one shape once (known issue 19)`

- **Red-first, on the C9 tree.** Unit test `two_bindings_with_the_same_steps_complete_once` in `engine::sequences::tests`. **PREDICTED RED:** the entry completes on the first feed.
- **Scenarios** in `engine::scenarios`:
  - `two_sequence_bindings_with_the_same_steps_fire_the_first_once` — two `[F13,F13]` bindings whose `when:` both hold; the first binding's action fires once, on the **second** press. **PREDICTED RED:** it fires on the **first** press, because the second binding finds the entry the first one started and advances it (`sequences.rs:89-104`).
  - `two_sequence_bindings_with_the_same_steps_fire_the_first_binding` — two `[F13,F14]`; the first binding's action fires. **PREDICTED RED:** the **second** binding's action fires, because the second binding resets the entry on the same key-down and starts it again with its own action (`sequences.rs:108-131`).
  - `a_chord_bound_twice_fires_once` — chord `[J,K]` bound twice; it fires once for J, K, and not again for a further J inside the window. **PREDICTED RED:** the further J fires again, because the second binding re-arms an attempt with the completing key (`chords.rs:86-124`).
  - `three_chord_bindings_fire_once_when_two_shapes_complete_in_one_key_down` (finding I1) — chords `["J","K"]` → `SwitchLanguage`, `["K","L"]` → `ToggleCapsLock`, `["J","K"]` → `PressKey("F15")`, in that file order (all three have two keys, so the stable sort keeps it, `src/data/binding.rs:41-47`): down J, down L, down K, up K, up J, down J. The green tree fires `SwitchLanguage` and `ToggleCapsLock` once each at `down K` and nothing at the further J. **PREDICTED RED:** the further J fires `PressKey("F15")`, because at `down K` the third binding finds no pending entry for `["J","K"]` — the first one has just completed — and re-arms an attempt with K (`chords.rs:115-125`).
  - `three_sequence_bindings_fire_once_when_two_shapes_complete_in_one_key_down` (finding I1) — sequences `["F13","F13"]` → `SwitchLanguage`, `["F13","F13+F14"]` → `ToggleCapsLock`, `["F13","F13"]` → `PressKey("F15")`, in that file order (all three have two steps, so the order is kept), with F14 held: down F14, then F13 pressed and released three times, then up F14. The green tree fires `SwitchLanguage` and `ToggleCapsLock` once each, both on the **second** press, and nothing on the third. **PREDICTED RED:** the first press already fires `SwitchLanguage` (the third binding completes the entry the first one started), the second fires `ToggleCapsLock` and `SwitchLanguage`, and the third fires `SwitchLanguage` again — at the second press the third binding finds no pending entry for `["F13","F13"]` and starts a fresh one.
- **What the last two reds are for.** They are the case a single `completed` slot per table cannot handle: at one key-down two shapes of one table complete, and a later binding with the first shape then re-arms it. With a slot the second completion overwrites the first, and the further J (chords) or the third press (sequences) fires `PressKey("F15")`; with D7's `done` list both shapes stay on record and that binding is refused.
- **Touches:** `src/engine/sequences.rs` (test), `src/engine/scenarios.rs`.
- **Gate:** `cargo test` fails on exactly these six tests.

### C11 — `Engine: one key-down feeds one shape once`

- **Makes C10 green.**
- **Touches:** `src/engine/sequences.rs`, `src/engine/chords.rs`, `src/engine/mod.rs`, `book/src/config/kinds.md` (§8.3 `:91`, §9.2 item 8 `:146`), `book/src/config/known-issues.md` (row 19 `:51`), `book/src/config/errors.md` (§18.7 `:284-287`; §18.6 `:195` is read and left unchanged), `CHANGELOG.md`.
- **What:** `Ids::last_event` and `next_event`, the `event` field of `KeyDown` (D1), `fed_event` on both pending entries, `done` and `begin_key_down` on both tables, the six rules of D7, and the corrected module doc at `sequences.rs:8-10`.
- **Invariant:** a completed entry is **moved** into `done`, so nothing is allocated; `done` is cleared at the top of every key-down, so no record outlives the key-down that filled it; `Engine::reset` rebuilds both tables (`mod.rs:761-762`), so no reset code changes. The shape-module unit tests are updated to supply `key_down.event`.
- **Gate:** green.

### C12 — `Tests: a sequence and a chord ask their when: only for a key-down that can change them`

- **Red-first, on the C11 tree.** Unit test in `engine::mod::tests`, next to `a_when_condition_is_asked_only_for_a_binding_whose_keys_match` (`src/engine/mod.rs:1089`): `a_sequence_and_a_chord_ask_nothing_of_the_foreground_for_an_unrelated_key` — a config with one `sequence` and one `chord`, each under `when: TitleContains("no-such-title")`, sorted with `sort_by_specificity`, and `engine.on_key(KeyEvent::down(VK_A), &bindings, &ForegroundForbiddenEnv(Instant::now()))`.
- **PREDICTED RED:** the panic in `ForegroundForbiddenEnv::foreground_title` (`src/engine/mod.rs:1083`), because both arms evaluate their condition before they look at the key (`mod.rs:875`, `:907`).
- **Touches:** `src/engine/mod.rs` (test).
- **Gate:** `cargo test` fails on this one test.

### C13 — `Engine: ask the when: of a sequence or a chord after its shape can change`

- **Makes C12 green.**
- **Touches:** `src/engine/sequences.rs`, `src/engine/chords.rs`, `src/engine/matching.rs`, `src/engine/mod.rs`, `src/engine/scenarios.rs`, `book/src/config/kinds.md` (§8.2 item 10 `:82`, §9.2 item 6 `:144`), `book/src/config/triggers-conditions.md` (§12.4 `:225-226`), `book/src/config/matching.md` (§16.2 `:174`, `:181`), `CHANGELOG.md`.
- **What:** `matching::chord_contains`, `Sequences::would_consult`, the two reordered arms (D6), and the module doc of rule 4 (`mod.rs:202-204`).
- **Also adds a pin, green on both trees:** `a_false_when_neither_advances_nor_aborts_a_pending_sequence` — a pending sequence whose `when:` turns false at a key-down neither advances nor aborts (`book/src/config/kinds.md:82`). It is a pin, not a red, and the cut says so.
- **Invariant:** a false `when:` still changes no sequence or chord state, because the condition is asked before any mutation.
- **Gate:** green.

### C14 — `Tests: one synthetic config for the KS-25 claim-by-key rule (FU-O1)`

- **Red-first:** none; this is coverage, not a fix. The ruling of D8 is that the oracle needs no binding identity in its claim; the pairing the oracle cannot see is asserted by this commit's scripted test.
- **Touches:** `src/engine/properties.rs`.
- **What:** the tenth config `shared_key_groups`, appended last, and the scripted test of D8.
- **Pre-declared branch:** if any property is red on the parent with the new config, the config leaves `CONFIGS`, the scripted test stays, and **FU-O2** is filed in `<orch>/phase-3/follow-ups.md`. If the **scripted test** itself is red on the parent, the developer stops at this commit and reports to the orchestrator **which of the three assertions of D8 failed and the step it failed on**; the assertion is neither weakened nor deleted, FU-O2 is not filed, and no engine fix is in scope.
- **Gate:** green.

### C15 — `Tests: the manual checks of item 3.2 as ignored stubs`

- **Red-first:** none; these tests never run.
- **Touches:** `src/engine/scenarios.rs` (a `#[cfg(test)] mod manual_checks` at the end).
- **What:** three `#[test]` functions, each `#[ignore = "manual: <what a human checks>"]`, one per manual check M1-M3. Each body loads the exact RON of its check through `config::from_ron_str` and asserts that the loader accepts it, so the config of a manual check is validated by the real loader if a human ever runs it, and nothing in the body needs a daemon, a hook or injected input.
- **Rule:** they are reported as manual checks and never counted as passes. No agent runs them, with or without `--ignored`.
- **Gate:** green.

### C16 — `Docs: re-pin the moved permalinks and the facts lines`

- **Red-first:** none.
- **Touches:** `book/src/config/kinds.md`, `known-issues.md`, `triggers-conditions.md`, `matching.md`, `structure.md`, `errors.md`, `src/config/schema.rs`.
- **What:** every permalink the lane moved is re-pinned, and the six "Facts describe commit" lines (`kinds.md:3`, `known-issues.md:6`, `triggers-conditions.md:3`, `matching.md:3`, `structure.md:8`, `errors.md:3`) name the new commit. The sha to pin is `git rev-parse HEAD` taken at the start of this commit, that is C15: the branch is merged with `--no-ff`, so that sha is an ancestor of the merge commit and its links resolve on GitHub. This commit also carries the two rustdoc examples of D9 (`src/config/schema.rs:123` → `sequence: (steps: ["F13", "F14"])`, `:134` → `chord: (keys: ["F13", "F14"])`), which change no behaviour and therefore ride with the docs commit.
- **Invariant:** this commit moves no source line number. Its only source edit replaces one rustdoc line by one line in `src/config/schema.rs`, so the permalinks that span those lines — `book/src/config/kinds.md:51` (`schema.rs:122-128`), `book/src/config/kinds.md:120` (`:132-138`), `book/src/glossary.md:473` (`:120-128`) and `book/src/glossary.md:107` (`:130-138`) — keep resolving to the same line numbers on the pinned sha and on the merge commit, and the two lines they contain are rustdoc examples the book does not quote.
- **Verification, in this commit:** every published RON example the lane touched goes through `cfgcheck` (`book/src/methodology.md:376-411`, `:461-473`; output read with `2>&1`), and `mdbook build book -d <orch>/p3-3.2-seq-chord-matching/book` builds the book outside the repository (`methodology.md:627-634`).
- **Gate:** green.

## Acceptance mapping

Every line of the roadmap item (`book/src/roadmap.md:721-731`), of the lane spec's acceptance list, and of the two lines of item 3.5 that this lane carries.

| Acceptance line | Covered by | Commit |
|---|---|---|
| Roadmap **What**: "A sequence step counts only if the key just pressed belongs to it." (`roadmap.md:723`) | `sequence_completes_on_rollover_of_unrelated_key`, `an_unrelated_key_does_not_rearm_a_pending_entry`; scenarios `a_rollover_key_does_not_complete_a_sequence`, `a_rollover_key_does_not_rearm_a_sequence`, `a_modifier_pressed_after_a_step_does_not_start_the_sequence` | C2 red, C3 green |
| Roadmap **What**: "A strict subset of the next step, usually its modifier, does not abort the wait." (`roadmap.md:723`) | `sequence_modifier_press_aborts_pending`, `a_key_of_a_modifier_only_step_waits`; scenarios `a_modifier_press_on_a_later_step_waits`, `ctrl_released_and_pressed_again_between_steps_completes`. D2 waits for a modifier the step names (or any modifier with `allow_extra_modifiers`); the roadmap's wider `strict subset` wording is not implemented and is filed as **FU-O3** (question 4) | C4 red, C5 green |
| Roadmap **What**: "On completion, only keys whose key-down was suppressed are blocked." (`roadmap.md:723`) | `a_completed_chord_leaves_a_key_with_no_record_alone` and the M1 pin `a_completed_chord_does_not_swallow_the_repeat_of_a_swallowed_repeat` | C8 red, C9 green |
| Roadmap **What**: "A chord does not mark keys that were already released." (`roadmap.md:723`) | already true — `mark_completed` requires the key to be held (`src/engine/keys.rs:256`) — and vacuous after C9; `chord_completion_keeps_the_key_up_of_a_chord_key_whose_down_passed` (`src/engine/scenarios.rs:3651`) and `sequence_completion_keeps_the_key_up_of_a_key_whose_down_passed` (`:3628`) stay green | the gate |
| Roadmap **Acceptance**: the three repro tests "ported, inverted, and pass" (`roadmap.md:729`) | the first two by the unit tests above; `chord_with_unsided_modifier_never_matches_raw_sided_vk` is **already ported** as `engine::chords::tests::unsided_shift_chord_completes_with_either_shift` (`src/engine/chords.rs:310-336`) with `engine::scenarios::unsided_shift_in_a_chord_fires_for_either_side` (`src/engine/scenarios.rs:1372`). The cut names the mapping; no new test | the gate |
| Roadmap **Acceptance**: `["F13","Ctrl+S"]` fires, and Ctrl's key-up reaches the OS (`roadmap.md:729`) | `a_modifier_press_on_a_later_step_waits` (up LCtrl passes) and manual check M1 | C4, C5, M1 |
| Spec: unit, red on master — the two ported and inverted tests | as above | C2, C4 |
| Spec: scenario, red on master — `["F13","Ctrl+S"]`, down F13 suppressed, up F13, down LCtrl passed, down S suppressed and fires, up S suppressed, up LCtrl passed, `check_nothing_stuck` and `check_press_symmetry` | `a_modifier_press_on_a_later_step_waits` | C4 red, C5 green |
| Spec: scenario, red on master — `["F13","F13"]` with F13 held, A passes and fires nothing; `["F13","F14"]` with F13 held, A passes and re-arms nothing, F14 then passes | `a_rollover_key_does_not_complete_a_sequence`, `a_rollover_key_does_not_rearm_a_sequence` | C2 red, C3 green |
| Spec: scenario — `["Ctrl+X","Ctrl+S"]` with Ctrl released and pressed again completes; Ctrl pressed while X is held starts nothing | `ctrl_released_and_pressed_again_between_steps_completes` (C4) and `a_modifier_pressed_after_a_step_does_not_start_the_sequence` (C2) | C2, C4, C5 |
| Spec: scenario (exact steps) — `["F13","Ctrl+S"]`, Ctrl+Shift+S after F13 fires nothing and S passes; with `allow_extra_modifiers: true` it fires; loader unit — the flag loads on `sequence` and is an error on `chord` | reds: `an_unnamed_modifier_held_before_step_0_stops_the_sequence`, `allow_extra_modifiers_lets_a_later_step_match`, `allow_extra_modifiers_is_only_for_keys_and_sequence_bindings` and the step-0 unit `a_step_does_not_match_with_an_unnamed_modifier_held`; coverage, green on every tree: `an_unnamed_modifier_breaks_a_later_step` | C6 red, C7 green |
| Spec: scenario, red on master (F1) — chord `["Shift","Space"]`, window 2000 | `a_completed_chord_leaves_a_key_with_no_record_alone` | C8 red, C9 green |
| Spec: unit, red on master (`ForegroundForbiddenEnv`) — the key-down of A with a sequence and a chord under a title `when:` asks nothing of the foreground; scenario — a pending sequence whose `when:` turns false neither advances nor aborts | `a_sequence_and_a_chord_ask_nothing_of_the_foreground_for_an_unrelated_key` (red) and `a_false_when_neither_advances_nor_aborts_a_pending_sequence` (a pin) | C12 red, C13 green |
| Spec: scenario, red on master (known issue 19) — two `[F13,F13]`, two `[F13,F14]`, chord `[J,K]` bound twice | `two_bindings_with_the_same_steps_complete_once`, `two_sequence_bindings_with_the_same_steps_fire_the_first_once`, `two_sequence_bindings_with_the_same_steps_fire_the_first_binding`, `a_chord_bound_twice_fires_once`, and the two three-binding reds of finding I1: `three_chord_bindings_fire_once_when_two_shapes_complete_in_one_key_down`, `three_sequence_bindings_fire_once_when_two_shapes_complete_in_one_key_down` | C10 red, C11 green |
| Spec: every existing sequence and chord scenario and both property configs stay green except the deliberate rewrites; the 10 000-script net of p3-3.4-groundwork stays green; the tester re-runs the Sequence and Chord leak-form mutations of item 1.1 (`<orch>/p1-1.1-repeat/results.md:103`) | the three gates on the merge commit, plus the tester's mutation re-run | the gate |
| Spec: bench — R19w against R19, R1 may move down, R2-R18 within the rules, optional R20 | D10: **H R19w key-down mean ≤ H R19 key-down mean + 0.1 µs**, after the diagnostic probe on P, with the aggregation and noise rule of D10 (median of three run means; a difference inside the larger spread is a rerun or `NOT MEASURED`); R19 family p99 ≤ 100 µs; R20 evidence | C1, the bench run |
| Spec: manual M1-M3, `#[ignore = "manual: ..."]` stubs, never counted as passes | the three stubs of C15 and the table below | C15, M1-M3 |
| Spec: gate green | `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo test --locked` on the merge commit | the gate |
| Item 3.5: "`when:` is evaluated after the keys match" for `sequence` and `chord` (`roadmap.md:764`) | C12 and C13 | C12, C13 |
| Item 3.5: "The callback stays under 100 µs with 50 bindings" (`roadmap.md:770`) | the R19 family's p99 ≤ 100 µs gate | the bench run |

## Manual checks (human only)

The owner runs the daemon with each config; no agent runs `key-switch-rs.exe` or `swch`, installs a hook, injects input or writes the registry, and no agent runs the ignored tests. The default `max_gap_ms` is 500 (`book/src/config/kinds.md:51`), so the second step must follow the first within that time.

| # | Setup | Steps | Expected | Ignored test that names it |
|---|---|---|---|---|
| M1 | Notepad with an unsaved document; `( sequence: (steps: ["ScrollLock", "Ctrl+S"]), action: SwitchLanguage )` | press and release ScrollLock, then Ctrl+S within 500 ms; then type `a` | the layout switches, no Save dialog opens, and `a` is typed as `a` | `m1_scrolllock_then_ctrl_s_switches_the_layout` |
| M2 | the same, with `( sequence: (steps: ["ScrollLock", "ScrollLock"]), action: SwitchLanguage )` | hold ScrollLock and type `x` | `x` is typed and nothing fires | `m2_holding_scrolllock_and_typing_x_types_x` |
| M3 | the config of M1 | press and release ScrollLock, then Ctrl+Shift+S within 500 ms | Notepad's Save As dialog opens: the step `Ctrl+S` does not match with Shift held, and the shortcut reaches the application | `m3_scrolllock_then_ctrl_shift_s_opens_save_as` |

## Risks and edge cases

- **Rollover.** A key pressed while a step's keys are held now neither completes nor re-arms the sequence, and it passes. A sequence whose steps share a key (`["F14+F15","F14+F16"]`, `src/engine/properties.rs:179`) still advances: `is_trigger_key` wants the pressed key (F16) and `keys_down` wants both keys held.
- **Sided modifiers.** `is_trigger_key`, `names_modifier` and `KeySpec::accepts` are sided (`src/data/key_spec.rs:131-136`): `"Shift"` accepts either side, `"LShift"` only the left. The two rewritten scenarios (`src/engine/scenarios.rs:1413`, `:1445`) cover both.
- **Generic modifier codes.** Another program can inject `VK_SHIFT`, `VK_CONTROL` and `VK_MENU`; `engine::modifiers::ModifierSet::ALL` names all eleven codes (`src/engine/modifiers.rs:15-25`), so a wait covers an injected generic Ctrl as well.
- **AltGr.** Right Alt arrives with a fake left Ctrl (known issue 15, `book/src/config/known-issues.md:39`). Under exact modifiers a step `"Alt+X"` no longer matches while the fake Ctrl is held — the behaviour `keys` bindings already have (`README.md:330`). `allow_extra_modifiers: true` on the sequence restores it. This is the owner decision at work, not a new defect.
- **The deadline.** A wait does not extend it: a modifier held longer than `max_gap` lets the entry expire, and its timer drops it.
- **Same steps, different `max_gap`.** The entry is keyed by steps (`src/engine/sequences.rs:89`), so the first binding's deadline wins and the fed-once rule stops the second from re-arming in the same key-down. The loader's duplicate warning (`src/config/loader.rs:312-327`) is unchanged.
- **Two shapes, one key-down.** The fed-once record is per shape: a key-down that feeds one shape may still start another, and two shapes of one table may both complete in the same key-down (C10's three-binding reds). `done` holds both, which is why it is a list and not a slot.
- **Reset, reload, `swch off`/`on`, a foreground change, a desktop switch, a hook reinstall.** `Engine::reset` rebuilds both tables (`src/engine/mod.rs:761-762`), so no fed-once mark and no `done` record survives; nothing else changes.
- **A stale record.** `done` is cleared at the top of every key-down, before the binding loop, so no record can outlive the key-down that filled it, and a key-down that consults no shape leaves nothing behind.
- **Monotonicity.** D1 only removes matches, so no key-down that passed before is suppressed by C3 or C7. **D2 adds suppressions**: the completing key-down of a step that `master` aborted — `["F13","Ctrl+S"]`, F13 then Ctrl then S — is now swallowed, and under a held Alt or Win that new suppression also asks for the menu mask key (`src/engine/mod.rs:1030-1034`). The safety argument for the lane is therefore not monotonicity but the per-key record plus press symmetry: a key whose key-down was suppressed keeps its repeats and its key-up suppressed, a key whose key-down passed keeps them passing, and the key-up of a key Windows has down passes through the witness (`book/src/config/kinds.md:170`). The property net's invariants are stated in terms of those records, not in terms of which key-downs match.
- **The bench on the owner's machine.** R19w may be `NOT MEASURED` when the foreground window has no title (`src/bench.rs:895-907`); the tester reports the status, and the gate is then reported as skipped, never as passed.
- **Toolchain.** cargo/rustc 1.100.1 may add clippy lints unrelated to the lane; report them, do not silence them with `#[allow]`.

## Follow-ups (out of scope, named)

| ID | What | Owner |
|---|---|---|
| FU-O2 (conditional) | If the `shared_key_groups` config of D8 turns a property red on the parent, the config leaves `CONFIGS` and the defect is filed here | the phase, after this lane |
| FU-O3 | The roadmap's wider rule — "A strict subset of the next step, usually its modifier, does not abort the wait" (`book/src/roadmap.md:723`) and KS-16's suggested fix (`book/src/audit.md:449`) — is not implemented: D2 waits only for a modifier the step names, or any modifier with `allow_extra_modifiers`. Example: for `["F13","F14+F15"]`, pressing F14 then F15 still aborts, because F14 is not a modifier. No acceptance line of this lane covers a non-modifier subset, and the narrower rule is today's behaviour for that case | the phase book sync, to reconcile the roadmap wording; widening the wait is a later roadmap item |
| known issue 15 | AltGr's fake left Ctrl still makes `Alt+X` fire `Ctrl+Alt+X` (`book/src/config/known-issues.md:39`); unchanged by this lane | item 3.1's input module |
| FU-B1, FU-W1, FU-S1, FU-B2 | other lanes' follow-ups (`<orch>/phase-3/follow-ups.md`); untouched here | as listed there |
| KS-30, KS-32 rows | `book/src/config/known-issues.md:52-53` stay **Fixed**; F1 removes the mechanism they describe, and their "Where" column points at commits, so no edit | — |

## Questions for the orchestrator

Each has a recommendation; none blocks the lane.

1. **The R19w gate becomes a derived statistic (D10).** `notes-from-lane-1.md` offers three options and the cut takes the second: a key-down line derived from the existing rows, not a new row id. **Recommendation:** accept. The plan's central row allocation has no id left for this lane, the derived line measures exactly the cost the gate is about (the title read on an unrelated key-down), and what is timed does not change.
2. **A gate that cannot show its cost is reported `NOT MEASURED`, not passed (D10).** If R19w's key-down mean does not exceed R19's on P, the lane reports the gate as not measured. **Recommendation:** accept. The tester reports the status either way, and the row may also be `NOT MEASURED` because the foreground window has no title.
3. **`would_consult` is narrower than the spec's letter (D7 rule 5).** The spec says a sequence asks its condition "for any non-repeat key-down while its shape is pending"; the cut returns false for a shape this key-down already fed. **Recommendation:** accept. The outcome is identical — the second binding's feed returns `NotMatching` without touching state — and it saves one condition evaluation, which for a title condition is a live title read on the hook thread.
4. **The wait covers modifiers only, while the roadmap and the audit phrase it wider.** `book/src/roadmap.md:723` says "A strict subset of the next step, usually its modifier, does not abort the wait", and KS-16's suggested fix (`book/src/audit.md:449`) says "when the held set is a strict subset of the expected step, typically its modifiers". The lane spec narrows this to a modifier the step names (or any modifier with `allow_extra_modifiers`), and D2 implements that. The difference is visible on a multi-key step: for `["F13","F14+F15"]`, pressing F14 then F15 still aborts under D2, because F14 is not a modifier. **Recommendation:** implement D2 as the lane spec states, and file the wider rule as **FU-O3** with that example. No acceptance line of this lane covers a non-modifier subset, the narrower rule is today's behaviour for that case (the lane does not make it worse), and widening it would need its own interaction with exact modifiers and with the fed-once rule.
5. **The Breaking change lands in C7.** `allow_extra_modifiers` on `sequence` and exact modifiers on steps change behaviour for existing configs. **Recommendation:** no owner re-ask. The owner decision of 2026-10-25 (exact matching with a per-binding relaxation) and the lane spec cover it; the CHANGELOG entry carries the word **Breaking**.
6. **FU-O1's pre-declared branch (D8).** If `shared_key_groups` turns a property red on the parent, the config leaves `CONFIGS`, the scripted test stays, and FU-O2 is filed. **Recommendation:** accept; it keeps the lane from growing an engine fix.
7. **The "Facts describe commit" sha is C15's (C16).** The merge commit does not exist when the docs commit is written. **Recommendation:** accept. The branch is merged with `--no-ff`, so C15 is an ancestor of the merge commit and its links resolve on GitHub; C16 moves no source line number (its only source edit replaces one rustdoc line by one line in `src/config/schema.rs`), so the source line numbers are the merge commit's.

## Cut readiness checklist

### Spec

- [x] Every cited KS issue has been read in `audit.md`, and its scenario is reproduced as a test or a manual check. KS-15 (`book/src/audit.md:421-435`, the `["F13","F13"]` rollover and the `["g","g"]` example) and KS-16 (`:436-450`, `["F13","Ctrl+S"]` with Ctrl pressed after F13) are read in full; their scenarios are C2/C3 and C4/C5. KS-30 and KS-32 are already fixed and their rows stay. Known issue 19 has no KS id and is C10/C11.
- [x] Every book reference has been re-located to a current `file:line`, or marked gone. Nothing is gone; the tables above carry every anchor.
- [x] Goal, non-goals and later items that depend on this one are stated.

### Design

- [x] Every decision has a rationale and rejected alternatives (D1-D10).
- [x] Owner decisions are respected: exact modifiers with `allow_extra_modifiers` (D1, D3), repeat defaults untouched, RON untouched, `log` plus the file sink untouched, licence untouched.
- [x] The thread is named for every new code path; nothing heavy runs in the low-level callback. Every change is plain data inside `Engine::on_key`, which the hook thread calls for key events; no blocking call, no lock, no allocation, no Win32 call and no process query is added.
- [x] Install, uninstall and timers happen on the main thread or are marshalled there. N/A: the lane adds no hook, no timer and no install; the sequence and chord expiry timers keep going through `Ids::request` to the main thread.
- [x] Every new `SendInput` path carries the sentinel. N/A: the lane adds no input synthesis.
- [x] Sided and unsided modifiers are handled consistently in combo, chord and sequence. D1 uses `is_trigger_key` and `combo_matches`, D2's `names_modifier` is sided, D4 leaves chords as they are, and the two rewritten scenarios cover both sides.
- [x] Reload, `swch off`/`on`, a foreground change and shutdown during a pending gesture are covered. `Engine::reset` rebuilds both tables (`src/engine/mod.rs:761-762`), so no new state survives; the risks section states it.
- [x] Atomic orderings are stated for new shared state; no new `static mut`. N/A: the new fields are engine-local plain data, not shared state.
- [x] No new module cycle; logic sits in `engine` and is reachable by scenario tests. Two pure helpers join `matching.rs` next to `combo_matches`; no new module.

### Win32

- [x] Each API has its `windows` path, a feature-flag check against `Cargo.toml`, threading constraints, error handling and a doc link. Nothing is added; the one read the lane removes from unrelated key-downs is documented with its Learn link and `Cargo.toml:45`.
- [x] Elevation, UIPI, pipe DACL and token inheritance are considered where relevant. N/A: the lane touches no process, no pipe and no token; the manual checks run in the owner's elevated daemon as before.

### Commits and tests

- [x] Red-first: each fix is preceded by a test with an exact predicted red (C2/C3, C4/C5, C6/C7, C8/C9, C10/C11, C12/C13). C1, C14, C15 and C16 declare that they have no red and why. **One exception, stated in Revision 3:** C3's per-arm token has no red on any tree of this plan, because `master` is already correct for that shape; its two tests are pins, and the developer proves the red once with a scratch edit that is never committed: **the scratch diff, the two failure messages verbatim and the clean working tree are recorded in `impl.md`, and the two tests are entered in the lane's ledger as pins, not reds.**
- [x] Tests run through `Engine::on_key`/`on_timer`, `Env` and a fake clock; nothing installs a hook or injects input.
- [x] Every test that needs real Win32 is `#[ignore = "manual: ..."]` and listed under Manual checks (C15, M1-M3).
- [x] Every commit passes fmt, `clippy -D warnings` and `test --locked`, except the declared red commits (C2, C4, C6, C8, C10, C12).
- [x] Commit order lets the branch be bisected; README, default config and CHANGELOG go in the commit that changes the meaning (C7 for the Breaking change, C3/C5/C9/C11/C13 for their prose, C16 for the re-pinning).

### Acceptance

- [x] Every acceptance line in the roadmap item, the lane spec and the two carried lines of item 3.5 maps to a test or a manual check.
- [x] Every question has a recommendation.

### This lane's own rules

- [x] The latency of every addition on the key path is stated, and the bench plan names the rows that measure it (D10, "Latency on the key path").
- [x] No hidden behaviour change: every config-visible change lists its README, `default_config.ron` and `CHANGELOG.md` edits (D9, the touch set).
- [x] No scope creep: neighbouring defects are follow-ups with an id (FU-O2, FU-O3, known issue 15).
- [x] Safety: no agent runs `key-switch-rs.exe` or `swch`, installs a hook, injects input or writes the registry; the manual stubs of C15 are never run, with or without `--ignored`, and are reported as manual checks. The lane never pushes, tags or releases; only its merge step does.

CUT READY
