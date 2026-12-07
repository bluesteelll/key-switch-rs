CHANGES REQUESTED (Critical 0, Important 2, Minor 4)

# Code review: p3-3.2-seq-chord-matching @ 9a75363

Examined: `C:\projects\switch-rs`, branch `fix/sequence-chord-matching`, HEAD
`9a753637b7448c158dad60f7078b65b5b610231b`, base `master` = `ad57808`, 16 commits,
diff 20 files +1682/-392, working tree clean. Read through git and through the files on
disk (identical, the tree is clean). Reports live in `C:\projects\tmp\ks-orch\p3-3.2-seq-chord-matching`.

## Gate

| Gate | Result |
|---|---|
| `cargo fmt --check` | exit 0 |
| `cargo clippy --all-targets --locked -- -D warnings` | exit 0 |
| `cargo test --locked` | not run: it is the tester's |
| `cargo test --release` (the bench) | not run: forbidden here |

## Per-commit table

| # | sha | Verdict | Why |
|---|---|---|---|
| C1 | `e2ddae7` | OK | Bench only. `Row::key_down`, `key_down_samples` (`step_by(2)`), the writer's second line, `r19_row`, `r19w_row`, `r20_sequence` and the R20 row. `r19_unbound_key` still cycles `[WM_KEYDOWN, WM_KEYUP]` from index 0, so the even indices are the key-down half; `TYPING_CONFIG` really carries `["F13","F16"]`. One stale sentence left behind: R1-M1. |
| C2 | `e58e4bc` | OK | Tests only (`sequences.rs`, `scenarios.rs`). The five named tests exist; the predicted reds are recorded verbatim in `impl.md`. |
| C3 | `1252626` | OK | The interim predicate `is_trigger_key && keys_down` at both call sites, the `KeyDown { vk, now }` context, the per-arm token stored through `set_token`, `Advanced { due, entry }` / `Started { due, entry }`, the two deadline pins. No chord behaviour change. |
| C4 | `ad1b262` | OK | Tests only. The two unit tests arm the number themselves through `set_token`, as the cut requires after C3. |
| C5 | `be347e2` | OK | `SequenceOutcome::Waiting`, `matching::names_modifier`, the `super::modifiers::ModifierSet` import with the comment that says which set it is, the sided-wait pin. |
| C6 | `f9b975a` | OK | Tests only: four reds plus the coverage scenario `an_unnamed_modifier_breaks_a_later_step`. |
| C7 | `4a15fe6` | OK in code, loader and five documents | `combo_matches` with the flag at both call sites, the loader's chord-only rejection and its message, the two rustdoc comments, `README.md`, `default_config.ron`, `CHANGELOG.md` (Breaking), `kinds.md`, `structure.md`, `errors.md` row 17. Three statements elsewhere were not updated: R1-I1, R1-I2. |
| C8 | `33502cb` | OK | Tests only: the two F1 scenarios, including the M1 pin with its mask assertion. |
| C9 | `49c0203` | OK | Exactly the six deletions of D5 and nothing in their place; the module docs of `sequences.rs`, `chords.rs` and rule 5 of `mod.rs` follow. |
| C10 | `6b079c8` | OK | Tests only: six reds, including the two three-binding cases that a single fed-once slot could not hold. |
| C11 | `548d6ef` | OK | `Ids::last_event` / `next_event`, `KeyDown::event`, `fed_event`, `done`, `begin_key_down`, the six rules of D7; the completed entry is moved into `done`, not copied. |
| C12 | `fd01e9a` | OK | One test in `engine::mod::tests` with `ForegroundForbiddenEnv`, next to the `keys` and blocker twins. |
| C13 | `a8d370f` | OK | `matching::chord_contains`, `Sequences::would_consult`, the shared private `already_fed`, the two reordered arms, rule 4 of the module doc, the pin. |
| C14 | `f60319a` | OK | The tenth config appended last (the other nine keep their seeds) and the scripted test with all three assertions of D8, including the pairing that fails on a swap. |
| C15 | `00b68d9` | OK | Three `#[ignore = "manual: ..."]` stubs in a `#[cfg(test)] mod manual_checks` at the end of `scenarios.rs`; each body only loads its RON through `config::from_ron_str`. |
| C16 | `9a75363` | OK | 42 links re-pinned to `00b68d9` with labels that match their anchors, the six facts lines, the two rustdoc examples; the only source edit replaces one line by one line in `schema.rs`, so no source line number moves. |

Order and separation: every test commit precedes the commit that makes it green (C2/C3,
C4/C5, C6/C7, C8/C9, C10/C11, C12/C13); no commit mixes an unrelated item; every message ends
with a blank line and a `Co-Authored-By` trailer. The trailer names `MiniMax-M4`, which is what
`master`'s own recent commits name (`ad57808`, `79335bc`, `cfd2c5e`), so it follows the
repository's practice rather than the literal `Opus` of CLAUDE.md; not a finding.

## Findings

### R1-I1 (Important) - two statements about `allow_extra_modifiers` in the error reference contradict the code after C7

**Commit**: C7 (`4a15fe6`), left standing by C11 and C16  
**Where**: `book/src/config/errors.md:148` and `book/src/config/errors.md:195` (at HEAD)  
**Confidence**: CONFIRMED (both lines read; the loader and `Binding::duplicates` read)

**Problem.** `:148` lists the loader's check order as "... a deferred trigger on
`sequence`/`chord`, `allow_extra_modifiers` on `sequence`/`chord`, and `repeat: true`
outside `keys` + `Immediate`". Since C7 the loader rejects the flag for `chord` only
(`src/config/loader.rs:499`, the message at `:501`). `:195`, the row of the duplicate
warning, says the later binding repeats an earlier one when it has "the same `when` as
written and, for `keys`, the same `allow_extra_modifiers`". `Binding::duplicates` compares
the flag for every kind (`src/data/binding.rs:207-214`: the comparison sits on the `Binding`,
not on the kind), and since C7 a `sequence` can set it, so the restriction to `keys` is false.
`README.md:748-749` already words the rule correctly.

**Why it matters.** Ruling I5 of this lane requires that a Breaking change never merges with
the book or the README contradicting it. The cut's D9 table told the developer to check
`:195` at C11 and leave it, on the premise that "the loader's warning condition does not
change"; that is true of the code and false of the page, because C7 made the flag legal on
`sequence` and so made the page's "for `keys`" wrong. The lane edited this very page (row 17
at C7, the new bullet of section 18.7 at C11) and re-pinned it at C16.

**Failure.** A reader writes two `sequence` bindings with the same steps and different
`allow_extra_modifiers` and expects the `[WARN] ... duplicates ...` line that `:195`
describes; the loader prints nothing (the developer's own `cfgcheck` run
`ex/two_sequences_same_steps_diff_flag.ron` reports `OK: 2 bindings`, no `[WARN]`). Or a
reader of `:148` concludes that `allow_extra_modifiers: true` on a `sequence` is a load
error, which is the opposite of the Breaking change.

**What to do.** Two clause edits, no code change. `:148`: `allow_extra_modifiers` on
`chord`. `:195`: "and the same `allow_extra_modifiers` (only `keys` and `sequence` bindings
can set it)", as `README.md:748-749` already says.

### R1-I2 (Important) - the configuration reference's field summary still says the flag is `keys` only

**Commit**: C7 (`4a15fe6`); the page is not in the cut's D9 list  
**Where**: `book/src/config/README.md:43` (at HEAD)  
**Confidence**: CONFIRMED (line read; `src/config/loader.rs:499` read)

**Problem.** The field summary of the configuration reference reads
`allow_extra_modifiers: true | false,   // = false; keys only: fire with other modifiers
held too (section 7)`. After C7 the flag loads on `keys` and `sequence` and is an error on
`chord`. The cut enumerated six config pages and this one is not among them, so this is a gap
in the plan's list rather than a developer deviation; the sentence was true on `master` and
is false at HEAD.

**Why it matters.** The same ruling I5. This page is the entry point of the configuration
reference, so it is the first place a reader looks for what a field may be set on.

**Failure.** A reader who wants `["F13","Ctrl+S"]` to fire with Shift held reads "keys only"
and does not add `allow_extra_modifiers: true` to the sequence; or adds it and expects a load
error, and so removes it.

**What to do.** One clause: `keys and sequence; a load error on chord`. If the orchestrator
prefers to keep this lane's touch set as the cut fixed it, assign the page to the phase book
sync; it must not merge with the sentence as it stands.

### R1-M1 (Minor) - `src/bench.rs` describes this lane's gate twice, and the older sentence is the one D10 replaced

**Commit**: C1 (`e2ddae7`)  
**Where**: `src/bench.rs:849-851`, against the paragraph the lane added at `src/bench.rs:146-150`  
**Confidence**: CONFIRMED (both read)

**Problem.** The doc comment of `r19_unbound_key` still says "The two rows are built the same
way, so that the gate of p3-3.2-seq-chord-matching (R19w's p50 against R19's) compares like
with like". D10 replaced that gate with the key-down mean, and the paragraph the lane added at
`:146-150` says so. The file now contradicts itself about what this lane measures.

**Failure.** The tester, or a later lane, reads `:849-851` and applies the p50 comparison that
`notes-from-lane-1.md` showed to be vacuous, and reports the gate as passed on a key-up number.

**What to do.** Change `R19w's p50 against R19's` to `R19w's key-down mean against R19's`. One
phrase, no code.

### R1-M2 (Minor) - two `sequence` bindings with identical steps and different `allow_extra_modifiers` load without a warning, and the second one can never fire

**Commit**: C7 (`4a15fe6`), which made the shape expressible; recorded by the developer in
`impl.md` section 5.1  
**Where**: `src/data/binding.rs:207-214` (`duplicates`), `src/config/loader.rs:311-327`
(`duplicate_warnings`), `src/engine/sequences.rs:106-116` (`would_consult`), `:143` (the pending
entry is keyed by steps), `:177-179` (the abort); undocumented at `book/src/config/errors.md:294`
and `book/src/config/kinds.md:91`, which list only the different-`when` case  
**Confidence**: CONFIRMED (traced in the engine; the loader's rule read; the developer's
`cfgcheck` output for the same shape read)

**Problem.** `duplicates` compares `allow_extra_modifiers` for every kind, so two sequences
with the same steps and different flags are not duplicates and load without a warning. They then
share one pending entry, because the entry is keyed by steps alone and records neither the flag
nor which binding owns it. The developer's observation says the first binding in check order
whose step matches under its own flag feeds it; the trace below is the worse half of the same
shape: when the first binding's step does not match under its own flag, its abort destroys the
shared entry and the second binding is not even consulted.

**Failure.** With
```ron
(sequence: (steps: ["F13", "Ctrl+S"]), action: A),
(sequence: (steps: ["F13", "Ctrl+S"], allow_extra_modifiers: true), action: B),
```
`down F13` starts the entry under A and B is refused by `already_fed`; `up F13`; `down LCtrl`
waits (A's step names Ctrl, B is refused); `down LShift` is a modifier A's next step does not
name, so A removes the entry and A's own step-0 test fails; `down S` with Ctrl and Shift held
then finds no pending entry and `S` is not a trigger key of step 0, so `would_consult` is false
for B and B is skipped. B never fires, with or without extra modifiers held, and nothing was
printed at load time.

**Why Minor and not Important.** The shape needs two sequences with identical steps and
different flags, which is a redundant pair (the flag does not partition the key space), and the
engine's behaviour is a consistent consequence of the one-shape-one-feed rule. It is reported
because the lane created the shape and the loader's duplicate warning is exactly the mechanism
that would have caught it.

**What to do.** Either a loader warning for two `sequence` bindings with the same steps that
differ only in `allow_extra_modifiers`, or one bullet in `book/src/config/errors.md` section 18.7
next to the different-`when` bullet and one sentence in `book/src/config/kinds.md` section 8.3.
No engine change.

### R1-M3 (Minor) - the three rows the lane closed name a branch where the page's legend promises a merge commit

**Commit**: C16 (`9a75363`); the rows themselves were closed by C3, C5 and C11  
**Where**: `book/src/config/known-issues.md:49-51`, against the legend at `book/src/config/known-issues.md:11`  
**Confidence**: CONFIRMED

**Problem.** Rows 17, 18 and 19 are now **Fixed** with `fix/sequence-chord-matching` in the
**Where** column. The legend says "**Fixed**: the problem is gone; **Where** links the merge
commit that fixed it", and every other Fixed row links a sha. The merge commit does not exist
yet, so nothing else could have been written at C16; the page contradicts its own legend until
the lane merges.

**Failure.** After the merge the page keeps a branch name that will be deleted, and a reader who
follows the row's **Where** column gets nothing.

**What to do.** The lane's merge step replaces the three branch names with the merge commit's
link. Nothing to change in this lane.

### R1-M4 (Minor) - three non-config pages that the Breaking change and the F1 deletion made false

**Commits**: C7 (`4a15fe6`), C9 (`49c0203`)  
**Where**: `book/src/glossary.md:55`, `book/src/overview.md:24`, `book/src/roadmap.md:1029`  
**Confidence**: CONFIRMED (all three lines read)

**Problem.** The glossary entry says "A per-binding flag for `keys` bindings ... `true` on a
`sequence` or `chord` binding is a load error"; `overview.md:24` says "`allow_extra_modifiers`
(default `false`, `keys` only)"; the roadmap's F1 row still describes `KeyState::mark_completed`
as the mechanism. All three were true on `master` and are false at HEAD. The cut and the brief
put the non-config pages out of this lane's scope (D9, "Not this lane"), so this is not a
developer deviation; it is recorded because the lane made them worse.

**Failure.** A reader of the glossary or the overview concludes that the flag on a `sequence` is
a load error; a reader of the roadmap's F1 row looks for a function that no longer exists.

**What to do.** The phase book sync, which already owns `architecture.md`, the roadmap and audit
status lines and `gaps.md`. One clause in each of the three lines.

## Checked and found correct

Each item below is something I traced or ran, with the result. An item that is absent from
this list was not examined.

### The suppression invariant (brief item 3)

A key-up is suppressed if and only if its key-down was, unless Windows has the key down.
The lane touches it in three places and I traced all three at HEAD.

- `src/engine/mod.rs:963-1000` (the repeat tail) reads `is_blocked` / `is_passed` and otherwise
  records `RepeatSuppressed` or `Passed`; `src/engine/mod.rs:1005-1032` (`on_key_up`) takes the
  record with `take_blocked`, which is true for `Suppressed` and `RepeatSuppressed`, and the
  witness `env.os_key_down(vk)` still lets a key-up through when Windows has the key down.
- F1 (C9) removes `mark_completed`, which used to turn `Unknown` into `Suppressed` and to
  upgrade `RepeatSuppressed` to `Suppressed`. After the deletion: a key with an `Unknown` record
  (found held by the main thread's read, its key-down never seen) has its repeats decided by the
  bindings; if one passes it is marked `Passed` and its key-up passes, which is right because
  Windows has that key down; if one is swallowed it is marked `RepeatSuppressed` and its key-up
  asks the witness. A key whose record is `RepeatSuppressed` now keeps it: its later repeats
  follow the bindings and it counts for the menu mask (`src/engine/keys.rs:291`), where master
  swallowed both. Both new behaviours are pinned by the two C8 scenarios, which I read and traced
  (`scenarios.rs:3976`, `:4006`). No key can stick on either path.
- D2 adds suppressions (the completing key-down of a step that master aborted), and the record
  follows: the completing key-down is marked blocked, so its repeats and its key-up are
  suppressed, and under a held Alt or Win the mask is asked. The property net's press-symmetry
  and nothing-stuck invariants are stated in terms of those records.
- I found no path that leaks a key-up or swallows a key-down that should pass. The fed-once rule
  cannot change a suppression decision: within one key-down at least one binding suppresses
  whenever any does, because the arm only calls a shape module when the key can change the shape
  and a second binding with the same shape is refused only after the first one fed it.

### The fed-once rule (brief item 2)

- `already_fed` (`sequences.rs:93-99`, `chords.rs:100-110`) is checked before the expiry
  `retain` in both tables. That order is load-bearing: with `max_gap_ms: 0` the entry a first
  binding pushes already has `expires_at == now`, and a second binding with the same steps must
  still be refused rather than find it dropped.
- `done` lives in `Sequences` (`sequences.rs:60`) and `Chords` (`chords.rs:56`) and is cleared
  once per key-down by `begin_key_down`, called from `mod.rs:805-806` for every key-down,
  repeats included. `begin_key_down` has no other caller outside two unit tests, and
  `sequences.on_key_down` / `chords.on_key_down` have no other caller than the two arms, so no
  path can read a stale record.
- A completed entry is moved into `done` (`sequences.rs:157`, `chords.rs:138`): `pending.remove`,
  `mem::replace` on the action, `done.push`. No copy of the steps, no allocation beyond the
  outer vector's first growth.
- Rules 3 to 5 of D7 hold as written: start, advance and wait store `fed_event = key_down.event`;
  a bare abort stores nothing, so a later binding with the same shape may still start it
  (`sequences.rs:177-179` then the step-0 test).
- I re-derived the two three-binding scenarios by hand against the code at HEAD
  (`scenarios.rs:4157` chords `["J","K"]`, `["K","L"]`, `["J","K"]`; `:4192` sequences
  `["F13","F13"]`, `["F13","F13+F14"]`, `["F13","F13"]`) and both produce exactly the
  asserted fires. They are the case a single fed-once slot could not hold, as the cut says.

### The expiry token per arming (brief item 3)

- `Ids::next_seq` is taken per consulted arm (`mod.rs:908`, `:941`), after the `when:` passed and
  immediately before the shape call, and stored by the engine with `set_token(entry, seq)` in the
  same arm, before anything else touches the table. A freshly pushed entry carries the
  placeholder `seq: 0` (`sequences.rs:198`, `chords.rs:154`) and is always overwritten, because
  both arming outcomes reach their `set_token` call.
- `expire` deletes by number (`sequences.rs:217-219`, `chords.rs:169-171`), so the number issued
  for an entry removes that entry and no other. The two deadline pins
  (`scenarios.rs:1541`, `:1567`) are real pins: I traced the chord case (`["J","K"]` 50 ms and
  `["J","L"]` 2000 ms) and the sequence case (`["F13","F14"]` 200 ms and `["F13","F15"]`
  2000 ms) and both keep the long-deadline entry alive past the short one's timer. Under the
  revision-2 shape (one number per key-down) both would fail, which is what the recorded scratch
  edit shows.
- A `Waiting` arms nothing: it returns before the arm's `set_token` and no timer is requested
  (`mod.rs:918`). The number the arm took is consumed and unused, exactly as master consumed one
  number per consulted arm.
- `set_token` indexes `self.pending[entry]`, the same panic class as the `self.pending[index]`
  master already had. The index is valid: it is either a `position` result or `len - 1` after a
  push, and nothing removes an entry between the shape call and the store.

### The `when:` ordering of C12-C13 (brief item 5)

- The sequence arm asks `would_consult` first, then the condition, then the feed
  (`mod.rs:895-931`); the chord arm asks `matching::chord_contains` first, the same expression
  `Chords::on_key_down` uses as its own first guard (`mod.rs:932-960`).
- I checked that no mutation is lost when `would_consult` returns false. The mutations of
  `Sequences::on_key_down` are the expiry drop (a clean-up, unobservable), the pending branch
  (needs a pending entry for these steps) and the fresh start (needs
  `combo_matches(&steps[0], vk, ..)`, which contains `is_trigger_key(&steps[0], vk)`). So a
  key-down for which `may_change` is false can only have produced `NotMatching` or an expiry
  drop, and a key-down for which `already_fed` is true would have returned `NotMatching` at the
  top of `on_key_down`. No state change is skipped. The same argument holds for the chord arm,
  where the guard and the module's first guard are literally the same function.
- The pin `a_false_when_neither_advances_nor_aborts_a_pending_sequence` (`scenarios.rs:4095`) is
  traced: with the entry pending and the foreground switched, `down F14` consults (a pending
  entry exists), the condition is false, the arm `continue`s before any mutation, so the entry
  neither advances nor resets, and the later `down F14` under the true condition completes it.
  It is a pin against a future reordering, not a red: the cut says so and `impl.md` records that
  it stayed green under the pre-C13 arms.
- The C12 test (`mod.rs:1142`) really forbids the foreground: `ForegroundForbiddenEnv` panics in
  both `foreground_app` and `foreground_title`, and the config puts a title `when:` on one
  sequence and one chord while the key pressed belongs to neither.
- Consequence the cut states and I confirmed: the expired-entry drop now runs only when a shape
  is consulted. An entry no key-down consults is dropped by its own timer, and a later key-down
  that does consult drops it before matching, so no outcome changes.

### The hot path (brief item 4)

For every change on the per-key-down path:

| Change | Allocation | Lock | Win32 call | Timer | Extra pass |
|---|---|---|---|---|---|
| `Ids::next_event` (`mod.rs:801`) | none | none | none | none | one `wrapping_add` |
| `begin_key_down` x2 (`mod.rs:805-806`) | none on the push; `clear()` frees the buffers of what the previous key-down moved into `done` | none | none | none | two length stores |
| `would_consult` (`sequences.rs:106-116`) | none | none | none | none | one `is_trigger_key` scan and one pending lookup per `sequence` binding; on a consulted shape the fed-once rules then run a second time inside `on_key_down` |
| `chord_contains` (`matching.rs:73-75`) | none | none | none | none | one scan per `chord` binding; the chord's own rules run once |
| `set_token` (`sequences.rs:211-213`, `chords.rs:164-166`) | none | none | none | none | one indexed store, replacing `entry.seq = seq` |
| the move into `done` (`sequences.rs:157`, `chords.rs:138`) | the outer `Vec` keeps its capacity, so only the first completion of a run allocates | none | none | none | one `remove` and one `push` |

- Removed from the unrelated key-down: the `when:` evaluation and, for a title condition, the
  live `GetWindowTextW` read through the foreground cache, plus the whole feed of the shape.
  Removed from every completion: one `Vec` per completion (`last_step_keys`, chord `keys`) and
  the two `mark_completed` loops.
- The free in `begin_key_down` is the one heap operation the cut's "no allocation" sentence does
  not mention. It is strictly less work than master's allocate-and-drop per completion, so it is
  not a defect; it is recorded so the latency claim is read as written.
- No new atomic, no `Mutex` or `RwLock`, no `static mut`, no `SendInput` and therefore no new
  sentinel path, no timer and no wake-up. `src/engine` is `#![forbid(unsafe_code)]` and the diff
  adds no `unsafe`. The only new atomic in the diff is a test-only `AtomicU64` counter
  (`sequences.rs`, `chords.rs`) that publishes nothing, for which `Relaxed` is correct.
- Parameter counts, read from the signatures at HEAD: `Sequences::on_key_down` 7 including
  `self` (clippy's default threshold, zero margin), `Chords::on_key_down` 5, `set_token` 3,
  `would_consult` 3, `already_fed` 3, `combo_matches` 4, `names_modifier` 2, `chord_contains` 2,
  `begin_key_down` 1, `next_event` 1, `key_down_samples` 1, `r19_row` 2, `r19w_row` 2,
  `r20_sequence` 2. No `#[allow]` in the diff, no `clippy.toml`, no `[lints]` table in
  `Cargo.toml`; gate 2 passes, which is the authoritative check.
- Not measured by me: the bench needs `cargo test --release`, which this role may not run. The
  R19w key-down mean gate, the probe on P and the R20 evidence row are therefore unverified
  here; the row code was read, not executed.

### C7, the Breaking change (brief item 6)

- Code: `src/config/loader.rs:499` rejects the flag for `BindingKind::Chord { .. }` only, the
  message at `:501` names `keys` and `sequence`, the flag reaches the binding at `:525`.
  `src/config/schema.rs:74-79` and `src/data/binding.rs:115-120` say the same. The renamed loader
  test (`loader.rs:2361-2384`) asserts all three things: it loads on `keys`, it loads on
  `sequence`, it is an error on `chord` whose text names the field.
- Documents that agree: `README.md:314-317`, `:401`, `:430`, `:657`, `:982`;
  `src/config/default_config.ron:19-21`, `:40-43`, `:223-227`, `:361-363`; `CHANGELOG.md:371-384`
  (Changed, with the word Breaking); `book/src/config/kinds.md:28`, `:66`, `:75`;
  `book/src/config/structure.md:151`, `:185`; `book/src/config/errors.md:171` (row 17).
- The duplicate rule, which the brief asks about: `Binding::duplicates` compares
  `allow_extra_modifiers` for **every** kind, because the comparison is on the `Binding` and not
  on the kind, and `duplicate_warnings` (`loader.rs:311-327`) calls it for every later binding.
  The developer's claim is confirmed. The two pages that describe the rule got it wrong: R1-I1.
- The engine applies the flag to both step tests through `combo_matches`
  (`sequences.rs:146`, `:183`), and `Chords::on_key_down` gained no flag and no modifier rule
  (D4 kept), so a chord still matches whatever modifiers are held.

### C16, the re-pin (brief item 7)

- I scanned all 154 anchored permalinks of the six config pages at HEAD: 42 point at `00b68d9`,
  111 at `f4c1fb6`, one at `1dfd80a`. No anchor points past the end of its file at its sha, and
  no range is inverted.
- Nine links have a visible label that is not exactly `file:line` (styles such as `L147-L151` or
  a bare `:179`). All nine are links the lane did not re-pin, at `f4c1fb6`; none is a defect the
  lane introduced.
- The six facts lines name `00b68d9` (`kinds.md:3`, `known-issues.md:6`,
  `triggers-conditions.md:3`, `matching.md:3`, `structure.md:8`, `errors.md:3`), and
  `known-issues.md`'s heading says "as of `00b68d9`".
- C16's only source edit replaces one line by one line in `src/config/schema.rs` (`:123`, `:134`),
  so the permalinks that span those lines keep their numbers on the merge commit, as the cut's
  invariant requires.
- Pages the lane made false and did not fix: R1-I1, R1-I2, R1-M4. The twelve permalinks that were
  already stale on `master` are untouched and out of scope; the lane did not make them worse.

### House rules (brief item 8)

- No `#[allow(...)]` anywhere in the diff; no new dependency (`Cargo.toml` and `Cargo.lock` are
  unchanged); no `unsafe`; no `SendInput`, `dwExtraInfo`, `Ordering::`, `Mutex`, `RwLock` or
  `static mut` outside the test-only counter named above.
- No `unwrap()`; the five new `expect`s carry a message, four of them `invariant: ...` and one
  `config parses` / `the loader accepts the config of a manual check`, which is the style
  `master` already uses (`loader.rs:826`, `bench.rs:1362`).
- No print macro anywhere in the diff. Tests live in `#[cfg(test)]` modules at the bottom of
  their file with real `VK_*` constants; C15's module is named `manual_checks` because the cut
  prescribed that name, and its placement is the one the rule asks for.
- `git ls-files --eol` reports `i/lf w/crlf` for every changed file, `src/engine/chords.rs`
  included. One added line carries a non-ASCII byte: an em dash in
  `src/config/default_config.ron:20`, on a line the lane edited and that already had the dash;
  the file has 37 such lines on `master`, so the lane introduced no new violation.
- No new enum variant without a `Display` arm: the two outcome enums gained `Waiting` and the
  `entry` field, and neither is printed by `Display`.

## The developer's recorded deviations (`impl.md`)

| # | Claim | Verdict |
|---|---|---|
| 1 | C7 also updated `kinds.md` sections 7 and 8.2, `README.md:743-744`, the module docs of `sequences.rs` and `matching.rs`, and `default_config.ron` | Accept. Every one of those stated something C7 made false, and the README's duplicate-rule sentence is the correct wording that `errors.md:195` lacks (R1-I1). |
| 2 | C9 also updated the suppression paragraph of the `chords.rs` module doc | Accept. The paragraph named the deleted completion mark. |
| 3 | C11 left the degenerate length-1 sequence completion as it was | Accept. `sequences.rs:184-190` returns `Completed` without touching `done`, the loader requires at least two steps, and the branch is unreachable in production. |
| 4 | C11 rewrote `kinds.md` section 8.3 from a warning into a note | Accept. The note states the new rule and keeps its permalink. |
| 5 | C13 added one sentence to `matching.md` section 16.2 | Accept. The cut listed the line as touched without saying what to write. |
| 6 | C14 added one module-doc sentence to `properties.rs` | Accept. |
| 7 | C16 set the visible label of each of the 42 re-pinned links to its anchor | Accept, and verified: 0 of the 154 anchored links of the six pages has a label that disagrees with its anchor in the two styles the pages use. |
| 8 | C16 corrected the `matching.md` anchor of `src/data/binding.rs` back to 156-171 | Accept. The region did not move; the lane's only hunk in that file is a three-line replacement at line 115. |
| 9 | C16 left the links the lane did not move at `f4c1fb6`, twelve of which were already stale | Accept. Out of scope, and the lane did not make them worse. |
| 10 | C16 widened the header link of `triggers-conditions.md` section 12.4 to both arms | Accept. Both arms changed, so one arm alone would have been wrong. |
| obs. | Two sequences with the same steps and different flags: no warning, one shared entry | Confirmed as described, and the worse half of it is R1-M2. |
| obs. | `src/engine/chords.rs` had LF endings in the working copy | Accept. `git ls-files --eol` reports `i/lf w/crlf` for it at HEAD, and the committed blob is the same either way. |

## Not examined

- `cargo test --locked` and the mutation re-run of item 1.1: the tester's. I did not run a test,
  and I did not replay the red-first ledger or the two scratch-edit proofs (C3's per-arm token,
  C13's pin); I read the recorded output and looked up all 31 named tests in the tree.
- The bench: not run, so no latency number is verified here.
- `src/hook/*`, `src/core/*`, `src/platform/*`, `src/logging/*`, `src/ipc.rs`, `src/system/*`,
  `src/data/sequence.rs`, `src/engine/gestures.rs`, `src/engine/winner.rs`,
  `src/engine/resync.rs`, `src/engine/modifiers.rs`: untouched by the lane and not audited.
  `winner.rs` and `resync.rs` were read only as far as the arms' behaviour depends on them.
- The `cfgcheck` harness and the `mdbook build`: not run; the developer's results are quoted in
  `impl.md` and I checked only that the examples the lane changed are consistent with the code.
- `book/src/architecture.md`, `book/src/roadmap.md`, `book/src/audit.md`, `book/src/gaps.md` in
  full: out of scope. I read the three lines named in R1-M4 and the anchors `impl.md` lists.
- The tester's worktrees under the lane folder: not touched, not inspected.
- `docs/ks-orch/p3-3.2-seq-chord-matching/critique.md` and `critique_r2.md` in full: I read
  `rulings.md` and `critique_r3.md`, which carry every accepted requirement.

## Open questions

1. R1-I2 and R1-M4 are pages the cut did not list. If the orchestrator keeps the lane's touch
   set as D9 fixed it, both go to the phase book sync; what must not happen is a merge with the
   sentences as they stand. The fact that would settle the routing is the orchestrator's decision,
   not a code fact.
2. R1-M2's engine behaviour is defensible as the one-shape-one-feed rule applied to a shape that
   records no flag. The fact that would settle whether a loader warning is wanted is whether the
   owner considers two sequences with identical steps and different flags a config mistake; my
   reading is that it is, because the flags do not partition the key space.
3. The clippy threshold of 7 is confirmed by gate 2 on HEAD, which is the tree that matters.
   C3's tree was not built by me; the signature has not gained a parameter since C7, so the
   margin is the same.

REVIEW DONE
