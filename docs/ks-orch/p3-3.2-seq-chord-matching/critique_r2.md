# Architecture critique: p3-3.2-seq-chord-matching (round 2)

Verdict: CHANGES_REQUESTED (Critical 0, Important 2, Minor 3)

Plan: `C:\projects\tmp\ks-orch\p3-3.2-seq-chord-matching\cut.md` (revision 2, 707 lines, ends `CUT READY`)
Code read at: `ad578082cf0479dab67212c5b1b358ce0ed35e9f` (`master`, `git status --short` empty)
Rulings applied: `<orch>/p3-3.2-seq-chord-matching/rulings.md` (all eleven round-1 findings binding)

## What this round examined

Revision 2 rewrites D1, D2, D5, D6, D7, D8, D9, D10, the latency table, the touch set, C3, C5, C6, C7, C8, C9, C10, C11, C13, C14, C16, the acceptance mapping, the risks and the questions; the sixteen-commit shape is unchanged (cut.md:11-28). I re-read the whole cut, checked each round-1 finding against the code at `ad57808`, and looked for what the revision itself introduced. All eleven round-1 findings are resolved. Two of the three findings below are consequences of the fixes: the context struct that resolved round-1 I2 changed how the expiry token is allocated, and the ruling text that resolved round-1 I4 states a step-level invariant the code does not have.

## Critical

None.

## Important

### I1 (new in revision 2). One `seq` per key-down: the expiry token stops identifying an entry, so the shorter of two deadlines drops both shapes

**Where:** cut.md:118-129 (the `KeyDown` struct, `pub seq: u64`, documented as "The timer token this key-down may arm"), cut.md:143 ("`vk`, `now` and `seq` arrive together in C3"), cut.md:156 ("`Engine::on_key_down` builds the `KeyDown` once, at the top, before the binding loop, and passes it by reference to both arms"), cut.md:199 and cut.md:487 ("the `seq` token discipline of item 2.2 … is kept"), cut.md:469 (C3's invariant: "`max_gap`, the deadline, the `seq` token … are untouched"); `src/engine/mod.rs:878` and `:910` (today every arm allocates its own `self.ids.next_seq()`), `src/engine/mod.rs:584-585` (`on_timer` dispatches `chords.expire(token.seq)` and `sequences.expire(token.seq)`), `src/engine/sequences.rs:140-142` and `src/engine/chords.rs:129-131` (`retain(|p| p.seq != seq)`: the token deletes every entry that carries it), `src/engine/sequences.rs:12-16` (the discipline in words: "Every start and every advance asks for an expiry timer at the new deadline, with a new number"), `src/engine/mod.rs:892` and `:921` (the per-arm `ids.request(TimerSlot::…, seq, due)`).

**Problem:** D1 moves the token out of the arm and into the per-key-down context. Both arms of one table then store the same `seq` in every entry they arm at that key-down, and both `expire` functions delete by token, not by entry. Today the token is unique per arm, so an expiry removes exactly one entry; from C3 on it can remove two, and it removes the one with the later deadline as well. Nothing in D1, D7, C3, C11, the latency table or the risks mentions the change; C3 and C5 state the opposite, and D2 cites the discipline it breaks (`<orch>/p2-2.2-timers/cut.md:52`; the archived copy `docs/ks-orch/p2-2.2-timers/cut.md` reads at `:46` "Chord and Sequence entries expire on their own timers" and at `:52` "3.2 (sequence matching on the seq'd entries)").

**Consequence:** a config with two chords that share their first key and use different windows — `( chord: (keys: ["J","K"], window_ms: 50), action: SwitchLanguage )` and `( chord: (keys: ["J","L"], window_ms: 2000), action: ToggleCapsLock )` — both load today (`src/config/loader.rs:586-609` rejects overlapping keys only inside one chord, and takes `window_ms` per binding). Press J: arm 1 arms `{J,K}` and asks for a timer due at +50 ms, arm 2 arms `{J,L}` and asks for one due at +2000 ms; with one token per key-down both entries carry the same `seq`. At +50 ms the first timer runs `chords.expire(S)` and removes both entries. Press L at +100 ms: arm 2 finds no pending entry for `{J,L}`, starts a fresh attempt with L as its first key, swallows the key-down (`src/engine/mod.rs:917-918`) and fires nothing. On `master` the same script fires `ToggleCapsLock`, because the two arms hold different tokens (`src/engine/mod.rs:910`) and the +50 ms timer removes only `{J,K}`. The same happens for two sequences that share step 0 with different gaps: `["F13","F14"]` with `max_gap_ms: 200` and `["F13","F15"]` with `max_gap_ms: 1000`, no key event between the arming and +200 ms — the first timer drops both, and F15 at +500 ms passes with nothing fired, where `master` completes the second sequence. No test the cut names reaches this shape: the property configs' chords have disjoint key sets (`src/engine/properties.rs:165-173`), their sequences have disjoint step-0 keys and one default gap (`src/engine/properties.rs:174-182`), the new `shared_key_groups` config holds only `keys` bindings (cut.md:314-320), the bench's `BUDGET_CONFIG` has disjoint chords and sequences (`src/bench.rs:381-391`), and C10's reds give no window and no gap (cut.md:530-534), so they run with one deadline.

**Confidence:** CONFIRMED.

**Breaks:** item 2.2's token discipline (`src/engine/sequences.rs:12-16`), C3's and C5's stated invariants (cut.md:469, cut.md:487), and the lane's own rule "No hidden behaviour change" (cut.md:703): a legal config silently loses a binding and a keystroke.

**What is needed:** the expiry token must keep identifying one entry, as it does today — two entries of one table armed by the same key-down must not be dropped by each other's timer. The cut must say where the token is allocated and state the invariant `expire` relies on (the token issued for an entry removes that entry and no other), and it must add a red that fails on `master` for two shapes of one table with different deadlines (two chords sharing a key, two sequences sharing step 0), because no test in the plan reaches that shape.

### I2 (new in revision 2). D8's ruling for FU-O1 rests on a step-level claim the code contradicts, and the scripted assertion cannot see the mis-assignment FU-O1 names

**Where:** cut.md:310 (the ruling: "one step never consumes two identities of the same key … `fire_closed_windows(due)` cannot reach both in one `on_timer` call"), cut.md:326 ("**Rejected.** Adding the binding identity to the claim (the shape is unreachable, …)"), cut.md:322 (the deliverable: the test reaches "a `DueHold` and an `AwaitSecond` record alive on the same key at once, through `advance_ms_stalled`" and "`advance_ms` legitimately runs a `DueHold` timer and an `AwaitSecond` timer in one step"), cut.md:568 (C14's branch); `src/engine/testing.rs:685-702` and `:717` (the loop over every due timer and the single `push_step`), `src/engine/gestures.rs:265-277` (a key-up after the Hold term pushes a `DueHold`), `:279-294` (a key-up before the Tap term pushes an `AwaitSecond` with a deferred Tap), `:374-410` (`on_timer` fires the record and appends its identity), `src/engine/testing.rs:1087-1105` (`take_gesture_fires` fills one step's `consumed`).

**Problem:** the ruling's proof covers one `on_timer` call; the oracle and the scripted assertion work on steps, and one step runs every timer that fell due. The cut says so itself two paragraphs later, so the ruling sentence and the reason for rejecting the binding identity contradict the deliverable in the same section. The assertion the test adds — "no `(key, press number)` pair is consumed twice, and each step's `consumed.len()` equals the number of marker fires in that step" — is satisfied by a swap of the two identities, which is the mis-assignment FU-O1 names (`<orch>/phase-3/follow-ups.md:10`, `notes-from-lane-2.md:5-15`). Nothing in the test asserts that the shape was reached at all.

**Consequence:** with D8's own config (`keys: "Ctrl+CapsLock", trigger: Hold(200)`; `keys: "CapsLock", trigger: Tap(200)`; `keys: "CapsLock", trigger: DoubleTap(300)`): hold Ctrl, press CapsLock (press 1 wins the multi-key group, `src/engine/gestures.rs:229-244`), release it after the 200 ms term (a `DueHold` `(CapsLock, seq₁)` with its key-down timer still queued, `src/engine/gestures.rs:265-277`), release Ctrl, press and release CapsLock within 200 ms (an `AwaitSecond` `(CapsLock, seq₂)` with a deferred Tap and its own key-up timer, `src/engine/gestures.rs:279-294`, `src/engine/mod.rs:986-994`), stall the clock past both deadlines and advance once. The step then carries `SwitchLanguage` and `ToggleCapsLock` and `consumed` holds `(CapsLock, seq₁)` and `(CapsLock, seq₂)` — two identities of one key in one step, which cut.md:310 says cannot happen and cut.md:326 calls unreachable. A developer who trusts the ruling can drop the config or the scripted test as unnecessary and close FU-O1 with nothing exercised; a developer who keeps both gets a green test that passes whether the oracle paired the Hold with press 1 or with press 2, so the follow-up is closed on evidence that does not test the risk it names.

**Confidence:** CONFIRMED.

**Breaks:** FU-O1, which this lane owns (`<orch>/phase-3/follow-ups.md:10`: "state whether the oracle needs the binding identity in the claim"), and the ruling on round-1 I4 ("assert the oracle's real invariant").

**What is needed:** D8's ruling must rest on what holds for a step, not for one `on_timer` call, and the "unreachable" reason for rejecting the binding identity must go. The scripted test must assert that it reached the shape it claims (a step with two marker fires whose two consumed identities name the same key with different press numbers), so that a green run is evidence and not silence, and D8 must say what it concludes about the pairing — either an assertion that each fire pairs with the identity its own record names, or an explicit statement that a swap is harmless because each press still fires exactly once.

## Minor

### M1 (new in revision 2). The argument count is stated as six; the final signature has seven including `self`, which is exactly clippy's threshold

**Where:** cut.md:132-140 (the signature: `&mut self`, `key_down`, `held`, `action`, `steps`, `max_gap`, `allow_extra_modifiers`), cut.md:143 ("It never exceeds six arguments"), cut.md:469 ("no signature carries more than six arguments"), cut.md:638 ("report them, do not silence them with `#[allow]`").

**Problem:** counted the way clippy counts — `self` is an input of the method — the final signature has seven parameters. The conclusion the cut draws (no lint, no `#[allow]`) holds only because clippy's default `too-many-arguments-threshold` is 7 and the lint fires above it: the margin is zero, and the cut states a margin of one. The tree has no `clippy.toml`, no `[lints]` table and no `#[allow(clippy::too_many_arguments)]` anywhere under `src/`, so nothing in the repository lowers the threshold.

**Consequence:** a developer who counts the signature and reads "six" sees the plan as violated. The only two ways out the plan offers are an `#[allow]`, which its own risks section forbids (cut.md:638), or a restructure of `Sequences::on_key_down` that no decision asks for. The count is also load-bearing now: the cut routes `event` into the struct at C11 precisely to avoid an eighth parameter (cut.md:126-128), so any later argument breaks gate 2 at C7 with no sanctioned fix.

**Confidence:** CONFIRMED for the count in the plan; the threshold is clippy's documented default, which I did not re-verify against the toolchain in this round.

**Breaks:** gate 2 (`cargo clippy --all-targets --locked -- -D warnings`); the resolution of round-1 I2.

**What is needed:** state the real count (seven including `self`), the threshold it relies on and that the signature sits on it, so that a green gate is not read as a plan violation and a later argument is recognised as a gate break before it is written.

### M2 (new in revision 2). After C7 the coverage scenario `an_unnamed_modifier_breaks_a_later_step` no longer pins what C6 says it pins

**Where:** cut.md:497 ("It pins D2's abort of an unnamed modifier — a wait widened to every modifier would make S complete and fire"), cut.md:604 ("coverage, green on every tree"); `src/engine/matching.rs:74-83` (`combo_matches` compares modifier families), `src/engine/sequences.rs:108-110` (the abort on a mismatch).

**Problem:** the claim holds on the C5 tree, whose step test is `is_trigger_key && keys_down`. From C7 the test is `combo_matches(&steps[1], S, {Ctrl, Shift, S}, false)`, which is false because Shift is an extra family. With a wait widened to every modifier the entry would survive the Shift press and then fail to match at S: S passes, nothing fires, and the scenario stays green.

**Consequence:** the cut tells the reviewer and the phase that this scenario guards D2's sided wait, and in the merged tree it does not, so a later widening of the wait passes it unnoticed. The relabelling itself is right: the scenario is green on `master`, on the C5 tree and after C7, and it is not counted in C6's gate.

**Confidence:** CONFIRMED.

**Breaks:** the resolution of round-1 I3 (the relabelling is correct, the stated purpose is not).

**What is needed:** the coverage note must say what the scenario pins in the merged tree — the observable outcome "S passes and nothing fires", which after C7 follows from exact modifiers as much as from the abort — and the cut must name what does pin D2's sided wait there (C5's `a_key_of_a_modifier_only_step_waits` and the second case of `sided_shift_in_a_sequence_step_matches_only_its_side`, `src/engine/scenarios.rs:1413`), or drop the claim.

### M3 (new in revision 2). The latency table counts the fed-once rules once per consulted arm; D7 evaluates them twice

**Where:** cut.md:408 (the row for a key-down that consults a shape: "one extra scan of a few `KeySpec`s"), cut.md:409 (the row for a key-down that feeds: "one `u64` compare plus one shape compare per consulted shape"), cut.md:261 (`would_consult` is true when "the shape was not already fed by this key-down (`key_down.event`, D7)"), cut.md:289-296 (rules 1 and 2 in `on_key_down`, rule 6 in `would_consult`); `src/engine/sequences.rs:89` (the pending lookup compares the whole step list), `src/engine/chords.rs:91-94`.

**Problem:** rule 6 makes `would_consult` evaluate rules 1 and 2 — the `done` scan and the pending entry's `fed_event` — and `on_key_down` evaluates them again after the condition. The pending lookup compares the whole step list, not "a few `KeySpec`s".

**Consequence:** the stated cost of a consulted key-down on the key-to-action path is understated by one `done` scan, one `fed_event` compare and one step-list comparison per consulted binding. The owner decision of 2026-10-19 makes an unstated addition on that path a defect unless the cut justifies it, and the rows the cut names cannot show it: R19w's key-down mean and R20 run configs with no two shapes of one table.

**Confidence:** CONFIRMED.

**Breaks:** the owner decision "Binds run with the lowest possible latency" (2026-10-19); the lane's own rule that every cut states its effect on that path (cut.md:702).

**What is needed:** the table must count what the arm does — the fed-once lookup in `would_consult` and in `on_key_down` — or the arm must be arranged so that the rules are evaluated once per consulted binding; either way the number in the table must be the number the code does.

## Previous findings (round 1)

| Round-1 finding | Status | Why |
|---|---|---|
| I1 — the single `completed` slot | RESOLVED | D7 keeps a per-table `done: Vec<PendingX>` cleared by `begin_key_down()` on both tables at the top of `on_key_down` (cut.md:280-287); rule 4 moves the completed entry into it (`:294`) and rule 2 refuses a pending entry this key-down already fed (`:292`). I traced both three-binding reds on `master`: the chord case (cut.md:533) fires `PressKey("F15")` at the further J, and the sequence case (cut.md:534) fires `SwitchLanguage` on the first press and again on the third; both are red on a single slot too, because the second completion overwrites the first. The record covers every shape a key-down feeds: start, advance, wait (rule 3) and completion (rule 4); a bare abort marks nothing (rule 5), so a later binding may still start the shape. |
| I2 — the lint | RESOLVED, and the fix introduced I1 and M1 above | The context struct brings `Sequences::on_key_down` to seven parameters including `self` and `Chords::on_key_down` to five (cut.md:132-154); no `#[allow]` and no `clippy.toml` appear in the plan or in the tree; C3 carries the restructure and `event` joins the struct as a field at C11, so no signature changes there (cut.md:543). |
| I3 — C6's false red | RESOLVED, with M2 above | The relabelled test is coverage and is not counted in C6's gate (cut.md:497). The four reds each fail on `master` with the predicted message: the step-0 unit (`keys_down` alone starts the entry, `src/engine/sequences.rs:114`), the loader unit (`src/config/loader.rs:499-504` rejects the flag on a sequence today), the new step-0 scenario and the `allow_extra_modifiers` scenario (the config does not load). The two rewritten scenarios are evidence, not reds (cut.md:506). |
| I4 — D8's assertion | RESOLVED in the assertion, with I2 above | The per-step "one key" assertion is gone (cut.md:322); FU-O2 is reserved for a red property, and a red scripted test stops at C14 (cut.md:324, cut.md:568). The invariant the test asserts is a real one in collector terms, and the oracle checks the rest (`src/engine/testing.rs:1277-1417`). |
| I5 — the commit map | RESOLVED | Every D9 row names a commit (cut.md:342-368) and each matches a commit body: known-issues rows 17/18/19 → C3/C5/C11; `kinds.md` §8.2 items 2/5/6/10 → C3/C9/C5/C13; §8.3 and §9.2 item 8 → C11; §9.3 → C9 reads and leaves; `triggers-conditions.md` §12.4 and `matching.md` §16.2 → C13; `errors.md` row 17 → C7, §18.7 → C11, §18.6 read and left; `structure.md` `:151`/`:185` → C7; the README lines → C7 with the Emacs example → C5; `default_config.ron` → C7; the two `schema.rs` rustdoc examples → C16; `sequences.rs` `:6-8`/`:8-10`/`:18-23` → C3/C11/C9; `mod.rs:202-204`/`:215-217`/`:247-249` → C13/C9/C3+C5; CHANGELOG → C3, C5, C7, C9, C11, C13. |
| M1 — the `RepeatSuppressed` premise | RESOLVED | D5 states the three observable consequences (cut.md:251) and C8 pins them with `a_completed_chord_does_not_swallow_the_repeat_of_a_swallowed_repeat` (cut.md:514). |
| M2 — lane-wide monotonicity | RESOLVED | Scoped to D1 (cut.md:166) and to C7 (cut.md:507), with the lane-level safety argument in the risks (cut.md:636). |
| M3 — the sided wait | RESOLVED | Stated in D2 (cut.md:195) and carried into `kinds.md` §8.2 at C5 (cut.md:486). |
| M4 — bench aggregation | RESOLVED | D10 states the median-of-three-means value, the `max − min` spread and the rerun / `NOT MEASURED` rule (cut.md:382). |
| M5 — FU-O3 | RESOLVED | Filed in the follow-ups table with the `["F13","F14+F15"]` example (cut.md:645) and as question 4 (cut.md:657). |
| M6 — anchors and the `AppEquals` clause | RESOLVED | The anchors I re-checked hold: the repeat tail at `src/engine/mod.rs:955-956`, `roadmap.md:729` and `:764`, `src/engine/properties.rs:136-229`, `:174-182` (the `sequences` config), `:492` (the seed), `:814-822` (the 10 000-script assertion), `#![forbid(unsafe_code)]` at `src/engine/mod.rs:251`; D6's allocation clause now matches `src/data/condition.rs:63` and `:80-86` (cut.md:267). |

## Strengths to keep

- The `done` list and its two three-binding reds: both are real reds on `master` and on a single slot, and each rejected alternative (the slot, a per-key-down `Vec` of copies, a `HashSet`, the "cannot complete two shapes" proof) is rejected for a reason that holds (cut.md:298-300).
- C6's four reds each fail on `master` with a message that names the mechanism, and the test that cannot fail is labelled coverage and kept out of the gate (cut.md:492-499).
- D9's per-item commit table is complete, each row lands in the commit that changes the meaning, and the two "read and left" rows carry their reason (cut.md:342-368).
- The M1, M2, M4 and M6 corrections change the claim rather than the wording: the `RepeatSuppressed` consequences are stated and pinned, monotonicity is scoped to D1, the bench value is a median with a rerun rule, and the anchors are re-located.
- C14's pre-declared branch keeps FU-O2 for a red property and stops the lane for a red scripted test instead of weakening an assertion (cut.md:324, cut.md:568).
- D2 rejects a family-wide wait from behaviour (`["F13","LShift+F14"]` with RShift) rather than from symmetry (cut.md:195).

## Open questions for the architect

1. Where does `KeyDown.seq` come from relative to the gesture press's `next_seq()` (`src/engine/mod.rs:806`)? If the context is built before the gesture block, a Gesture token and a Chord or Sequence token share the number; the slots differ, so `expire` and `is_live` stay per table, but the cut should say which number the context carries and where it is allocated. Check: the final `on_key_down` head — whether `next_seq` runs once or twice per key-down.
2. Does rule 3's "advance" include the chord's `Pending` outcome (`src/engine/chords.rs:97-112`, which adds a key to `seen` without completing)? If the developer maps rule 3 only to `Started` and to the sequence outcomes, a second binding with the same chord returns `Pending` instead of being refused; nothing observable changes, because the key is already in `seen`, but the cut should say which outcome carries the `fed_event` store. Check: the chord arm's rule-3 line in C11.
3. Does the C7 pass over `README.md:390-431` also touch the Emacs example at `:414-416`, which D9's table gives to C5 (cut.md:361-362)? After C7 a step matches only with no extra modifier held, so "Ctrl held throughout" is no longer the whole condition. Check: after C7, read `README.md:414-416` and confirm the comment still states a true condition.
4. What does "after the first completion of a run" mean for `done`'s capacity (cut.md:306, cut.md:409)? `Engine::reset` rebuilds both tables (`src/engine/mod.rs:761-762`), so the first completion after every reset allocates again: one allocation per reset, not one per process. Check: the `reset` body against the cost sentence in D7.

## Absent topics (walked, no finding)

- **Hook-thread budget (R1, KS-08).** The lane adds no Win32 call, lock, timer, wake-up or blocking call; the additions on the key path are plain-data scans and two `clear()` calls, and the one thing it removes from unrelated key-downs is the condition with its live title read (cut.md:403-414). Nothing beyond M3's accounting.
- **Thread affinity (KS-01).** No hook, timer or install is added; the sequence and chord expiry timers keep going through `Ids::request` to the main thread (cut.md:675).
- **Input synthesis and the sentinel (R2, KS-36).** No `SendInput` path is added or changed (cut.md:676).
- **Process boundary, elevation, pipe (KS-02, KS-09, KS-20, KS-26).** Untouched; the manual checks run in the owner's elevated daemon as before (cut.md:685).
- **Shared state and atomics.** The new fields are engine-local plain data: no `static mut`, no lock, no new atomic (cut.md:679).
- **Config and hot reload (KS-17, KS-18, KS-21..KS-24).** The only schema change is `allow_extra_modifiers` on `sequence`, RON stays, and `Engine::reset` rebuilds both tables, so no fed-once record and no `done` entry survives a reload, `swch off`/`on`, a foreground change or a desktop switch (cut.md:634).
- **Purity of `src/engine`.** `KeyDown` is plain data (`VIRTUAL_KEY`, `Instant`, two `u64`); no clock read, no Win32 call, no thread, no lock.
- **Suppression lifetime (KS-06, KS-10, KS-12).** D5's deletion is argued from the per-key record and the witness, and C8's two scenarios pin the repeat and key-up outcomes.
- **Gesture timing (KS-11, KS-25, KS-31).** The lane adds no gesture record and changes no timer generation, beyond the token question of I1.

## How this was checked

No build, test or bench was run: on this loop nothing arbitrates between the plan and the code, and the safety rules forbid running the daemon, installing a hook or injecting input. Every statement about behaviour is traced in the cut and in the tree at `ad57808`. The three manual checks M1-M3 and the ignored stubs of C15 are unchanged from revision 1 and were not re-litigated.

I1 and I2 must be resolved before the developer starts; M1-M3 do not block the lane.


