# CRITIQUE R3: p3-3.4-groundwork - Core groundwork (revision 3)

Lane: Phase 3, lane 2 of roadmap item 3.4. Branch `refactor/core-groundwork`, cut from `master` at
`51ad7d86cc5f17d53909a2f34613b2612d47338b`. This review reads the tree at that sha (clean) and `cut.md`
revision 3 (1222 lines, ends `CUT READY`).

**Verdict: CHANGES_REQUESTED (Critical 0, Important 1, Minor 2)**

Round-3 scope is the delta: the KS-25 oracle (8.3), the red-first ledger (9.4), the commit-map rows the ledger
touches (6), the Revision table, and the two leftovers the orchestrator put in scope. The binding rulings are
"Rulings on the round-2 critique" in `rulings.md`. Everything round 2 recorded as RESOLVED is unchanged and was
not re-opened.

## What was re-read

- `cut.md` "Revision 3" (`:35-53`) and, in full, sections 5, 6, 8.3, 8.4, 9.1, 9.4, 11, 15 and 16.
- Source at `51ad7d8`: `src/engine/gestures.rs` (every fire site, `on_timer`, `fire_closed_windows`,
  `Phase::timer_due`, `into_timer_action`, `other_key_down`), `src/engine/mod.rs` (`Ids`, `next_seq`,
  `on_key_down`, `on_key_up`, `reset`), `src/engine/schedule.rs` (`take_due`), `src/engine/testing.rs`
  (`advance_ms`, `push_step`, `fail`), `src/engine/properties.rs` (`CONFIGS`, `step`),
  `src/data/binding.rs` (`new_auto_blocker`), `src/core/executor/mod.rs` (the Delay deadline test).

## Round-2 findings

| Round-2 finding | Status | Reason |
|---|---|---|
| C1 - the collector's append sites were named at two unconditional removals, and P2's red was not the one predicted | **RESOLVED** | The collector appends only where a fire pushes its action: `press` `:196`/`:199`, `other_key_down` `:346`, `on_timer` `:377`, `fire_closed_windows` `:401`, `release` `:285` (`cut.md:541-549`), and nothing at `:180`, `:205`, `:249`, `:259`, `:273`, `:286`, `:361`, `:368`, `:399` (`:551-554`). Each of the five sites holds in the source: `:196` is `fire.push(double)`, `:199` is `fire.extend(deferred_tap)`, `:346` is `fire.push(tap)`, `:377` is `fire.push(action)`, `:401` is `fire.push(tap)`, `:285` is `released.fired = Some(tap)`. The three removals that can end without a fire are handled as the cut says: `:368` is followed by `timer_due()?` and `into_timer_action()?`, and `:344` and `:399` remove before the pattern decides whether a waiting Tap exists. P2's red is the **unresolved** message at its own key-up step (`:759-766`): the re-arm is not a fire site, so the fire claims nothing, and its candidate is neither already fired nor in `after`. The failure is raised inside `push_step` at that step, so no later timer fire and no `Engine::reset` (`mod.rs:745`) can hide it. P1's still-waits red is unchanged (`:752-758`): the mutation returns before `:285`, so the fire claims nothing and its candidate is in `after` through the due Hold that kept `seq: press.seq` (`gestures.rs:259-264`). |
| C2 - the positional pairing was crossed inside `on_timer` | **RESOLVED** | The pairing is by key and press number: a fire claims the unclaimed identity of `consumed` whose `vk` one of its binding's `KeySpec`s accepts (`:636-640`), and the check is the two clauses the ruling names (`:653-654`). Nothing reads the k-th fire against the k-th identity (`:654`). The three anchors the architect traced hold: `take_due` hands out the earliest timer and breaks ties in start order (`schedule.rs:64-73`), `into_timer_action` returns the Hold's or the deferred Tap's action (`gestures.rs:112-126`), and `Binding::new_auto_blocker` builds an `Immediate` binding (`binding.rs:159`, `:166`, `:168`), so no auto-blocker fires from `Gestures` and every gesture fire of the nine configs carries a marker. The two-key case is pinned green by `two_keys_released_inside_their_windows_fire_once_each` (`:711-728`): its trace matches the engine step by step, and its expected `consumed` `[(0x0014, 4), (0x00A0, 3)]` is right because `Ids` derives `Default` (`mod.rs:351`) and is built as `Ids::default()` (`:537`), so the first `next_seq()` returns 1 (`mod.rs:361-364`). No order of the engine can cross the check, and no reset can hide a defect: a double fire fails at the step where its extra fire happens, before any later reset. |
| I1 - four ledger rows named a tree without the observing test | **RESOLVED for the four rows** | One criterion is stated (`:1028`) and applied: P1/P2/P3/M-REP on the C8 tree (`:1032-1034`), X4 on the C9 tree with its plant at `mod.rs:945` (`:1034`, and `cut.md:818-821`), C10's five plants on the C10 tree in `src/engine/keys.rs` with C10's scan (`:1034-1035`). Each named tree holds both the mutation site and the observing test: C7 and earlier touch neither `gestures.rs` nor `mod.rs`, C9 touches `properties.rs` only, and C10's scan lives in `engine/mod.rs`. C6 and M-FLAG are unchanged. The same criterion exposes one further row, I1 below. |
| M1 - P1's promised second red could not run | **RESOLVED** | The second sentence is dropped and the reason given: `Scenario::fail` diverges at the key-up step (`testing.rs:1096`), so the Hold's timer step never runs (`:757-758`). |
| O2 - the already-fired branch had no owner | **RESOLVED** | Mutation **P3** owns it (`:767-772`): `decision.fire.extend(released.fired)` at `mod.rs:974` extended twice, so the first copy claims the identity `:285` appended and records its press number, and the second copy finds no unclaimed identity of its key while its candidate's press number is now in `fired_presses`. The predicted message is the already-fired one, and the site is exact (`mod.rs:974`). The two defensive paths on a claimed identity are stated as unexercised (`:673-674`). |

## Important (must be resolved; options may be discussed)

### I1. M-TICK's ledger row names a tree on which its own predicted red cannot occur

**Where.** `cut.md:1035-1036` ("M-TICK: the C10 tree, because its test predates C11"), `:1025` (the C11 row's predicted
red, "its own lateness message in all three attempts, median 5 ms or more"), `:1028` (the criterion), `:850-853`
and `:865-867` (section 9.1); `src/core/executor/mod.rs:1015-1035`.

**Problem.** The criterion the ruling made binding for every row is "the tree named holds both the mutation site
and the test that observes the red". The test that observes M-TICK's predicted red is C11's: section 9.1 gives
`a_delay_ends_within_a_few_ms_of_its_deadline` a retry, "the whole measurement runs up to three times, and the
test passes if **any** attempt has all three medians below 5 ms" (`:853`), which is what "in all three attempts"
describes. On the C10 tree that test has no attempts: at `51ad7d8` it makes one pass over the three cases and
asserts each median below 5 ms (`executor/mod.rs:1015-1035`). The C11 tree holds both, because C11 does not
change the mutation site - `DelayTimer::arm` already takes `now` (`executor/mod.rs:491`; section 9.1 cites `:714`, which is in the run loop - see M2) - and it
holds the test the acceptance is about.

**Consequence.** The developer plants M-TICK on the C10 tree as the ledger says and runs the test: it fails once,
with a text that cannot be "in all three attempts", so the row's predicted red is not reproducible on the tree it
names. `spec.md:87-88` asks that the Delay test "still fails on a planted tick wait", and that is a property of
the test C11 ships, not of the test C10 holds - and C11's change is exactly the kind that can weaken it, since a
test that passes when *any* of three attempts is under 5 ms is less sensitive than one that must be under 5 ms
every time. As the row stands, the planted-tick half of that acceptance is never demonstrated for the shipped
test, and `impl.md` records a red from a test that no longer exists.

**Confidence.** CONFIRMED (the test at `executor/mod.rs:1015-1035` has one pass; section 9.1 and the ledger row
say three attempts).

**Breaks.** `spec.md:87-88`; the orchestrator's ruling on I1 ("One criterion for every row"); the ledger's own
predicted red for C11.

**What is needed.** Name the C11 tree for M-TICK, or name both trees and say which red each produces: the C10
tree for the pre-C11 test, the C11 tree for the acceptance. If the row moves to the C11 tree, note that M-TICK
also reddens the new pure test `a_delay_plan_arms_the_timer_for_its_deadline`, since that test pins the deadline
`arm` sets - the row's "Red-first test" column should then list it too.

## Minor (improvements, not blockers)

### M1. The coverage sentence names two defensive paths where the cut's own message list names three, and step 3 leaves the third undefined

**Where.** `cut.md:673-674` ("Two paths are defensive and unexercised by any mutation this lane plants: a
*claimed* identity that is still in `after`, and a claimed identity whose press number already fired"),
`:662-664` (the unresolved message: "... or a claimed identity that `records_seen` does not hold"), `:636-644`
(step 3's claim and its two post-claim checks).

**Problem.** The unresolved message is defined for a third situation on a claimed identity: one that
`records_seen` does not hold. Step 3 does not state it, and the claim's tie-break - "the smallest press number
and then the smallest `seq`" - has no value for such an identity, because the press number is what `press_no`
supplies. The coverage sentence the ruling asked for names two paths, not three.

**Consequence.** A developer implementing step 3 literally has no defined behaviour when a claimed identity has
no press number - the tie-break and the "press number must not be in `fired_presses`" check both read it - while
the message list says that case yields `unresolved`; and the coverage note `impl.md` is asked to carry would omit
the path. The case is unreachable on a correct engine (a record is created at a key-down or by a re-arm and is
consumed no earlier than the next step), so nothing fails today.

**Confidence.** CONFIRMED (textual).

**Breaks.** The orchestrator's ruling on O2, which asked that an unexercised branch be marked unexercised and
said so.

**What is needed.** Add the third path to the coverage sentence, and say in step 3 that a claimed identity
`records_seen` does not hold fails with the unresolved message - which the message list already says - so that
the tie-break never reads a missing press number.

### M2. Section 9.1 anchors `DelayTimer::arm` at a line in the run loop

**Where.** `cut.md:857-858` ("`arm` already takes `now` (`executor/mod.rs:714`)");
`src/core/executor/mod.rs:486-491` (`impl DelayTimer`, `fn arm(&mut self, next: Next, now: Instant) -> Arming`),
`:715-716` (the run loop's `Arming` match: `Arming::Due => continue,`, `Arming::Failed(error) => {`).

**Problem.** `arm` is at `executor/mod.rs:491` and does take `now: Instant`, so the cut's claim holds; the anchor
does not. `:714` is inside the run loop, where the loop matches on the `Arming` that `arm` returned. The anchor
was already wrong in revision 2 and I did not check it in rounds 1 or 2; it is in scope now because I1 makes the
C11 tree load-bearing for M-TICK, and the new pure test
`a_delay_plan_arms_the_timer_for_its_deadline` is the second test that goes red under M-TICK.

**Consequence.** The developer writing that pure test follows `:714` and lands in the run loop instead of `arm`,
and has to find `:491` by search; with I1 fixed, the same wrong anchor also misdirects the M-TICK plant, which
is in `DelayTimer::arm` (`cut.md:865`).

**Confidence.** CONFIRMED.

**Breaks.** `cut.md`'s own anchor discipline (every `path:line` is at `51ad7d8`, section 4); the ruling on I1,
whose point is that the developer does not look for a line that is not there.

**What is needed.** Change the anchor to `executor/mod.rs:491` (and `plan` at `:474`, `Arming` at `:450`, if the
pure test pins them).


## Open questions

- **O1 (r3). The claim rule's key ambiguity.** A fire claims the unclaimed identity of `consumed` whose key its
  binding names, taking the smallest press number. When a fire's binding names two keys - a multi-key gesture
  group such as `Ctrl+Shift` Hold in `gestures` and `mixed`, or `Ctrl+F14` Tap in `winners` - and another fire in
  the same step comes from a binding that names only one of those keys, the first fire can claim the second
  fire's identity and leave it with nothing (a false red), and a fire duplicated by a mutation could claim a
  second press's identity and pass (a missed double fire). I traced all nine configs (`properties.rs:126-218`):
  those three are the only bindings that name two keys and carry a gesture, and in each the other key's gesture
  binding has no Tap, so its record has no deferred Tap and no timer and cannot fire in the same timer step. The
  shape is therefore unreachable in this lane. The check that settles it: one synthetic config with a multi-key
  gesture group and a single-key gesture binding on one of its keys, both able to fire in one timer step, run
  under the check. Not a blocker - the cut's claim that no order of the engine can cross the check is true as
  stated, and this is a key ambiguity, not an order.
- **O2 (r3).** None. The 8-fires bound is unchanged and self-checking: the cut asks the developer to record the
  largest `fires`, `consumed`, surplus and `gone` observed (`:656-658`).

## Absent topics (walked, no consequence)

- **The two leftovers.** Section 11's cell reads `C6, C7, C8 (P1, P2, P3, M-REP), C9 (X4)` (`:1106`); section 5's
  row says "a few `#[cfg(test)]` lines per site, no production path" (`:150`), 8.3.1 says the same (`:560`) and
  section 15's Q1 says the same (`:1181`). No "twenty lines" claim survives anywhere in the cut.
- **Stale cross-references.** The index pairing survives only as a negation (`:654`), as the reason `on_timer` was
  the unsound site (`:677`), and inside the fenced reproduction note (`:728`, "Under revision 2's rule - append
  at the removal, pair by index"); the `key not named` text survives only inside that note. The Revision 2
  table's M4 row (`:24`) is the historical record of revision 2 and is superseded by the Revision 3 table. No old
  ledger tree and no dropped second red remains.
- **The Revision 3 table's C1 parenthetical** calls `:205`, `:259` and `:273` removals although they are the
  hand-off and re-arm pushes that follow the removals at `:180` and `:249`; 8.3.1 (`:551-553`) states it
  precisely, and the prohibition is the same either way.
- **C2's row** names its tree in section 6 ("two new scans, red on the parent"), not in the ledger paragraph; the
  information is in the cut.
- **Key path, thread ownership, the injected-event sentinel, elevation, the IPC boundary and config semantics:**
  untouched by the delta.
- **`src/engine` purity:** the collector, `record_ids` and the three locals are `#[cfg(test)]`, with no production
  path.
- **Test hygiene:** no ignored test is added and the manual checks are unchanged.

## Verdict

**CHANGES_REQUESTED (Critical 0, Important 1, Minor 2)**

One ledger row, one coverage sentence and one wrong anchor. The oracle of C8 - the collector's five append sites, the
key-and-press-number pairing, and the three reds P1, P2 and P3 - is sound as revision 3 delivers it, and the
two-key case that was red on a correct engine in revision 2 is now pinned green with expectations that match
the engine.

