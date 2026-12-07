# Critique round 2: p3-3.1-held-modifiers (delta-scoped)

Critical 0 / Important 2 / Minor 6

Examined: `<repo>` = `C:\projects\switch-rs` at `a3eea5a` (master, clean), read-only. No build, no test, no bench,
no git state change, no edit outside this file. Inputs: `<orch>/p3-3.1-held-modifiers/rulings.md` (42 lines),
`critique.md` (793 lines, round 1) and `cut.md` (2074 lines: 37 one-line pointers and `## Revision 2` at
1504-2074).

**Verdict: CHANGES_REQUESTED.** All twenty round-1 findings are closed: every ruling is implemented, and every
fix that touches the tree matches the tree at `a3eea5a`. Two new Important findings and six new Minor findings
are open, all inside the patched regions. Both Important ones concern the same thing: the I-2 fix is designed
correctly and verified against the tree, but it has no commit row, and the test that pins it cannot go red where
the cut puts it.

---

## 1. Closure of the twenty round-1 findings

| ID | Closed | Decisive location | Evidence read | What remains |
|---|---|---|---|---|
| I-1 | yes | Revision 2 I-1 (`cut.md:1516-1560`): the doc comment's one reading, case 5, C20's `sent == 4` and `sent == 6` | the 8-stroke batch `[E8 d, E8 u, LAlt up, Left d, Left up, LAlt d, E8 d, E8 u]` at `sent == 6`: the restore key-down at index 5 has no key-up later in the slice, and `SendInput` inserts a prefix, so nothing is owed | nothing |
| I-2 | yes | Revision 2 I-2 (`cut.md:1562-1690`) | section 2 below | nothing in the design; N-1 and N-2 are about its commit row and its red |
| I-3 | yes | Revision 2 I-3 (`cut.md:1693-1744`): the per-event table and the repeat scenario | `KeyState::is_active` `src/engine/keys.rs:281`; `press` returns the previous flag `:220-225`; `ModifierSet::union` `src/engine/modifiers.rs:113` and `without` `:118`; `on_key_up` clears the record at `src/engine/mod.rs:1007` before `held` is computed | nothing |
| I-4 | yes | Revision 2 I-4 (`cut.md:1745-1756`) | 640 = 16 x 40 (`src/platform/input.rs:753-760`), so 40 x 40 = 1600; `wrap_sentinel()` is a third `injected_sentinel()` code line in `src/core/constants.rs`; `SIDED_MODIFIERS` `src/core/executor/paste.rs:91-100` has one user, `modifier_down` | nothing |
| I-5 | yes | Revision 2 I-5 (`cut.md:1757-1791`): one `SendInput` of 8 strokes, the mask consumed by the first wrapped batch | `carry_out` `src/hook/keyboard_hook_callback.rs:331-351`, `:375`: today one batch of 4 records, so C5's `left: 4` / `right: 8` is the real red | nothing |
| I-6 | yes | Revision 2 I-6 (`cut.md:1792-1805`) | the four lines with their new text and their commits (C16, C16, C6, C18) | nothing |
| I-7 | yes | Revision 2 I-7 (`cut.md:1806-1851`): the harness API moves into C3 | `Step` `src/engine/testing.rs:186-201`; `push_step` `:1087-1093`; its fourteen call sites `:402`, `:470`, `:513`, `:526`, `:557`, `:613`, `:635`, `:656`, `:673`, `:717`, `:728`, `:745`, `:933`, `:1002` - all fourteen exist at those lines | nothing |
| I-8 | yes | Revision 2 I-8 (`cut.md:1852-1896`): `expect_release`, the `check_release_rule` oracle, clause (a) restated | the oracle reads the modelled OS and calls neither `of_keys` nor `intersection` | N-4: the oracle's `own` is a union and can over-expect |
| M-1 | yes | Revision 2 M-1 | `src/engine/mod.rs:1001`, `:1051` | nothing |
| M-2 | yes | Revision 2 M-2 | `src/engine/gestures.rs:201`, `:208`, `:363`, `:407`, `:435` | nothing |
| M-3 | yes | Revision 2 M-3 | `src/engine/modifiers.rs:54` (five codes) against `:41-50` (eight) | N-6: `ALT_AND_WIN` is cited at `src/engine/testing.rs:180`, it is `:183` |
| M-4 | yes | Revision 2 M-4 | `src/engine/keys.rs:74-86`, `:88-297`, `:299-319`, `:127-143`, `:150-159`, `:291-296` | nothing |
| M-5 | yes | Revision 2 M-5 | `src/core/windows_actions.rs:218-234`; `src/core/executor/mod.rs:150-172`, `:164`, `:168-170`; `send_combo` goes through `send_counted`, so the scan's `SendInput(` count stays 1 | nothing |
| M-6 | yes | Revision 2 M-6 | `key_event` `src/hook/keyboard_hook_callback.rs:227-235`; `input::recorded()` `src/platform/input.rs:582`; `send_counted` records under test `:343-349` | nothing; item 3 settles the observability |
| M-7 | yes | Revision 2 M-7 | the boundary is the index of the first payload stroke | nothing |
| M-8 | yes | Revision 2 M-8 | `CHANGELOG.md:365` is `### Changed`; the line goes with C16 | nothing |
| M-9 | yes | Revision 2 M-9 | the ten corrections, each the line read in round 1 | nothing |
| M-10 | yes | Revision 2 M-10 | `src/engine/scenarios.rs:6130-6136`: the repeat is the first swallowed event of the Win press, so it keeps `expect_masked()`; `check_mask_rule()` appears once in the file (`:3084`), so "no third line" holds | nothing |
| M-11 | yes | Revision 2 M-11 | the nine corrections; `architecture.md:26` described; `roadmap.md:1003` excluded | nothing |
| M-12 | yes | Revision 2 M-12 | C1's order unit and C5's one-batch assertion both pin the mask before the payload | nothing |

## 2. The I-2 fix, verified against the tree

**The reset enumeration is right, and it settles the round-1 unverified point.**

| Event | What the tree does | Read at |
|---|---|---|
| keyboard input left this desktop | `answer_input_signals` -> `reset_transient_state(hook, InputLeft)` -> `Engine::reset` -> `keys.release_all()`: `active = [false; 256]`, no OS read | `src/hook/main_thread.rs:896-899`, `:332-335`, `:348-357`; `src/engine/mod.rs:786-789`; `src/engine/keys.rs:209-211` |
| the watchdog reinstalled the hook | `hook_reinstalled` -> `reset_engine(HookReinstalled)` -> `keys.resync_from_os(env)` and `resync.read_everything()` | `src/hook/main_thread.rs:398-400`; `src/engine/mod.rs:779-782`; `src/engine/keys.rs:181-202` |
| `swch on` / `swch off` | `set_enabled` -> `RemappingSwitched` -> the same `resync_from_os` | `src/hook/main_thread.rs:319-325`; `src/engine/mod.rs:779-782` |
| a reload | `Reloaded` -> `{}`: no key record changes | `src/hook/main_thread.rs:342-345`; `src/engine/mod.rs:783-785` |
| nothing (known issue 88) | no reset; `on_timer` takes no `Env` and reads no OS state | `src/engine/mod.rs:590-602` |

So the first three paths cannot leave a stale `active` flag, and the missed-key-up path does reach `on_timer`.
The architect's claim is confirmed, the first branch of the ruling applies, and the cut says so.

**The new design cannot leave a key down.** `confirm_sided_modifiers` is `clear_released_modifiers(env,
VIRTUAL_KEY(0), ModifierSet::SIDED)` (`src/engine/keys.rs:127-143`), which for each of the eight sided codes
clears `active` when the engine holds it, its key-down was not swallowed and `env.os_key_down` says up. It
never sets a flag and changes no `last_down`. When the read says "up" while the engine holds the key:
`active` becomes false, `holds_in_windows` (`active && !key_down_swallowed`, `src/engine/keys.rs:214-216`)
answers false, `held` and every `Fired::release` exclude the modifier, and the batch is the plain payload
with no release and no restore - nothing is left down, and the batch that would have restored it is never
written. The reverse cannot happen: the read only clears, so it can only lose a release, never add one.
`VIRTUAL_KEY(0)` is no modifier, so `modifier != own` never skips a code, and a swallowed key-down is left
alone (KS-14).

**The cost is stated, bounded and off the hook path.** `take_due_timer` runs inside `with_main`
(`src/hook/main_thread.rs:847`), so the read is under the borrow on the main thread, and `carry_out` - the
`SendInput` - runs after the borrow is released (`:850`). `clear_released_modifiers` asks the OS only for a
code the engine holds (`src/engine/keys.rs:135-138`), so the bound is eight `GetAsyncKeyState` calls for a
wrapped timer decision and none otherwise; the production read is `HookEnv::os_key_down`
(`src/hook/keyboard_hook_callback.rs:207-213`). The gate is "at least one fired action
`releases_held_modifiers()`", and R3's F13 Hold is `DoNothing` (`src/bench.rs:338`), so R3 asks nothing;
R1, R2, R22m and R22h never call `on_timer` (`src/bench.rs:622` is R3's only bench call). D16's claim is
unchanged. The ten `on_timer` call sites the cut lists are the ten that exist:
`src/bench.rs:622`, `src/hook/keyboard_hook.rs:528`, `src/hook/main_thread.rs:910`,
`src/engine/testing.rs:691` and `src/engine/mod.rs:1207`, `:1252`, `:1266`, `:1271`, `:1297`, `:1333`,
`:1385`, `:2056`, `:2100`.

**One doubt, not a finding.** The read asks about every held sided modifier, including one whose key-down was
decided microseconds earlier in the same drain pass, and Windows applies an event only after the hook returns
(`src/hook/keyboard_hook_callback.rs:117-118`). Every engine timer is armed for at least its gesture's term,
so the state has settled by then; whether the loader accepts a term short enough to break that is the check
under "What I could not verify".

## 3. Contradictions in the patched regions (brief item 2)

I walked the patched regions for statements that contradict each other, the commit plan or the tree: the 37
one-line pointers, the whole `## Revision 2` section (`cut.md:1504-2074`), and every commit row, touch-set
row and section pointer those entries name. Two contradictions are Important, and both concern the same
thing - the I-2 confirm read, the closure of the round-1 Important I-2. Six further findings are Minor
(section 4).

### N-1 (Important) - the I-2 fix is named in two entries and scheduled in none

**Where.** `cut.md:944` (section 6's pointer: "C2, C3, C5, C6, C7, C11, C16, C19, C20, C22 and C23 change
as section `Revision 2` states; every other commit is unchanged"); `cut.md:1003-1008` (C4's row, which
carries no Revision 2 pointer); `cut.md:1564-1565` (I-2's "Changes": "C3, C4, C7"); `cut.md:1657` (I-2:
"New test (C3; red at C3, green after C4)"); `cut.md:1693` and `cut.md:1715` (I-3's heading
"(D1, C3, C4)" and its "red at C3, green after C4"); `cut.md:912` (section 5's pointer); `cut.md:916-940`
(the touch-set table); `cut.md:984-985` (C3's file list); `cut.md:1161-1165` (C16 adds
`releases_held_modifiers`); `cut.md:1597-1598` (the gate); `cut.md:1613-1617` (the call sites);
`cut.md:1685-1691` (I-2's "Sections touched").

**Problem.** Four gaps, all in the scheduling of one fix.

1. **C4 is the commit that must carry the fix, and section 6 declares it unchanged.** I-2 and I-3 both say
   their test is "red at C3, green after C4", so `on_timer`'s confirm read (`confirm_sided_modifiers`,
   `cut.md:1600-1611`) and I-3's `own_was_held` read in `on_key` belong to C4. C4's row implements
   `sided_down_in_windows`, `holds_in_windows`, `intersection`, `of_keys`, `own` in `Press` and
   `DueHold`, `Released::fired: Option<Fired>`, "the T2 own-key adjustment" and the per-fire-site
   `release` - none of them the read - and it carries no Revision 2 pointer.
2. **The gate the design names does not exist at that commit.** I-2 runs the read "only when at least one
   fired action `releases_held_modifiers()` (D15)" (`cut.md:1597-1598`); that method is added by C16
   (`cut.md:1161-1165`), twelve commits after C4.
3. **C3's file list omits three files the parameter change breaks.** C3 is the commit that adds
   `on_timer`'s `env` parameter (`cut.md:989`), and its file list is `src/engine/mod.rs`,
   `keys.rs`, `modifiers.rs`, `gestures.rs`, `src/hook/keyboard_hook_callback.rs`,
   `src/engine/testing.rs` (`cut.md:984-985`). The parameter also breaks `src/hook/main_thread.rs:910`,
   `src/bench.rs:622` and `src/hook/keyboard_hook.rs:528` - the three call sites I-2 lists at
   `cut.md:1613-1617` that are not in `src/engine`. `src/hook/keyboard_hook.rs` appears in no row of the
   touch-set table and in neither section 5's pointer nor I-2's "Sections touched".
4. **Section 5's pointer omits two files I-2's "Sections touched" names.** The pointer (`cut.md:912`)
   lists `src/hook/main_thread.rs`, `src/engine/testing.rs`, `src/platform/input.rs` and
   `src/core/executor/paste.rs`, but not `src/engine/keys.rs` (which gains `confirm_sided_modifiers`)
   and not `src/bench.rs` (which gains the `on_timer` argument).

**Consequence.** A developer who follows section 6 literally writes C3 and then C4 as its row stands. At
C3 `cargo check --all-targets` fails in three files the commit does not list, one of which
(`src/hook/keyboard_hook.rs`) no row of the touch set names, so the first thing the lane meets is a
compile error with no row to update. If those call sites are patched and C4 is then written as its row
says, the confirm read never lands: `LCtrl Hold(300) -> PressKey("Escape")`, with the `LCtrl` key-up
never seen and no reset in between, computes `held = {LCtrl}` from the stale record, wraps the batch and
restores `LCtrl` down - the stuck modifier the lane exists to prevent, in the one case I-2 was written
for. If the developer instead adds the read at C4, they must write it ungated (the method arrives at C16)
or add `releases_held_modifiers` early in `src/core/windows_actions.rs`, which C4's touch set does not
contain; ungated, a timer decision that fires a non-key action while a sided modifier is held pays up to
eight `GetAsyncKeyState` calls that I-2's cost paragraph says it does not pay.

**Confidence.** CONFIRMED for 1, 3 and 4 (C4's row and both pointers read; the touch-set table read in
full; the call sites read at `src/hook/main_thread.rs:910`, `src/bench.rs:622` and
`src/hook/keyboard_hook.rs:527-529`). CONFIRMED for 2 as a fact of the commit order; the cost of an
ungated read is bounded, because the read asks only for codes the engine holds.

**Breaks.** Round-1 finding I-2 (the read is its closure), `rulings.md`'s acceptance of I-2 as a
requirement, and the cut's own red-first convention (`cut.md:947-949`).

**What is needed.** Every change I-2 and I-3 name must be reachable from the commit plan: the commit that
carries the confirm read and the `own_was_held` read must say so in its own row and be listed in section
6's pointer; every file whose `on_timer` call site changes must appear in the touch set and in the file
list of the commit that changes the signature; and the gate the read uses must exist at the commit that
writes the read, or the read must be specified without it. Which commit carries what is the architect's
to decide.

### N-2 (Important) - C3's predicted red for the I-2 scenario cannot appear

**Where.** `cut.md:1674-1678` (I-2: "Predicted red at C3 (the stub ignores `env`)" and the text
`scenario: advance 300 ms to +300 ms: expected the held set [], got [VIRTUAL_KEY(162)]`);
`cut.md:1829-1837` (I-7's three predicted C3 lines, the second being that text); `cut.md:984-996` (C3's
row: "Mechanical adaptation, no rule", the stubs `intersection` and `of_keys` "both returning
`EMPTY`"); `cut.md:1738` (I-3: "Predicted red at C3 (the stub fills `held` and `release` with
`EMPTY`, so ...)"); `cut.md:1826-1827` (I-7: "`Step.held` ... `ModifierSet::EMPTY` when none
did"); `cut.md:1821-1822` (`expect_release` "requires the step to have fired exactly one action");
`cut.md:1662-1670` (the scenario).

**Problem.** The three predicted reds of C3 cannot all appear. Lines 1 and 3 of I-7's block are
`expect_held` failures that need `held` to be **empty** at C3 ("expected the held set
[VIRTUAL_KEY(164)], got []"), and I-3 states outright that at C3 the stub fills `held` with `EMPTY`.
Line 2 - the I-2 scenario - needs `held` to be **non-empty** at C3 ("expected the held set [], got
[VIRTUAL_KEY(162)]"). One stub cannot be both. Under C3 as the cut describes it (no rule; `held` empty
on every decision; `release` empty on every `Fired`), both of the I-2 scenario's assertions pass:
`expect_held(&[])` sees `EMPTY`, and `expect_release(&[])` sees `EMPTY` with exactly one fired
action, the `PressKey("Escape")` of the `Hold(300)`. The scenario is green at C3.

**Consequence.** The lane's central new test - the one that closes round-1 I-2 - never fails before its
fix, so CLAUDE.md principle 9 ("a regression test fails for the right reason before the fix lands") is not
met for it, and the first half of the cut's own "red at C3, green after C4" is false. Running
`cargo test` at C3 shows the acceptance and I-3 reds and nothing from the I-2 scenario, so a fix that is
simply omitted is not caught there. If the fix is also missing from C4 (N-1), the scenario turns red only
after C4, in a commit whose row does not mention it, and the cut's other promise - that C7's
`a_missed_key_up_before_a_hold_timer_leaves_nothing_down` "is green at C7" (`cut.md:1680-1683`) - is
then false as well. Either way one of the cut's two statements is wrong and no text tells the developer
which.

**Confidence.** CONFIRMED. C3's stub state is stated three times (C3's row, I-7's `Step.held` rule, I-3's
sentence); the scenario's two assertions and the `Hold(300)` fire are read from `cut.md:1662-1670`;
`expect_release`'s one-action rule is read from `cut.md:1821-1822`.

**Breaks.** CLAUDE.md principle 9; round-1 I-2's closure (a test that cannot fail cannot pin it); the
cut's red-first convention.

**What is needed.** The I-2 test must fail at C3 for the reason the fix addresses, and the cut must say
which stub state produces that failure. The direction is the architect's: either the C3 stub fills
`held` from the engine's records without the confirm read - which contradicts C3's "no rule" and I-3's
sentence and must then be reconciled with both - or the scenario asserts on something already wrong at
C3; in either case the red must come from an assertion the fix changes.

## 4. Other new findings

### N-3 (Minor) - two predicted reds are missing or misattributed

**Where.** (a) `cut.md:1856-1858` (the oracle: "After every step that fired a wrapped action it asserts
..."); `cut.md:1849-1850` (section 7 row 1's "Pinned by" cell now names `check_release_rule`);
`src/engine/testing.rs:1084-1085` and `:1087-1093` (`push_step`: "Records a step, then runs the
gesture check if it is on and the stuck check if it is on"); `src/engine/testing.rs:1023-1036`
(`check_mask_of`, which M-10 says runs inside `key_event_of`, `cut.md:1993-1994`);
`cut.md:1875-1880` (the only predicted oracle line, for the over-release case). (b) `cut.md:1243-1261`
(C23's row and its one predicted red) and `cut.md:1939-1947` (M-6's second adapter test, "Red at C23",
with no text).

**Problem.** (a) The cut never says where in a step `check_release_rule` runs, nor which scenarios turn
it on. Both harness precedents run an oracle before the step's own assertion: `check_mask_of` inside
`key_event_of`, and the stuck check inside `push_step`. If the release oracle follows either, it fails
at C3 before `expect_held` does - at C3 `fired.release` is `ModifierSet::EMPTY` while the oracle
computes `{LAlt}` for `Alt+J -> PressKey("Left")` with LAlt down in Windows - so C3's predicted line 1
("expected the held set [VIRTUAL_KEY(164)], got []") is replaced by a release-set line in every scenario
that turns the oracle on, and the cut does not say how many of the eight do. If it runs after the step's
own assertion, the predicted texts stand but the oracle's own red is predicted nowhere: I-8 predicts only
the over-release case, which is a different scenario (`allow_extra_modifiers: true` with Shift held).
(b) C23 has two red tests and one predicted line. M-6's `the_callback_hands_the_scan_code_to_the_engine`
is "Red at C23, because the stub `is_fake` is always `false` and the binding fires", but no text is
given for it, while the red-first convention requires the first failing assertion of every red commit to
be listed with its exact text.

**Consequence.** (a) At C3 the developer sees a release-set line where the cut predicts a held-set line,
in an unknown number of scenarios, and must decide the placement the cut leaves open before they can tell
whether the red is the expected one. (b) At C23 the developer sees a second failure - the adapter test's
assertion that `input::recorded()` is empty - with no text to match it against, and cannot tell from the
cut whether it is the intended red or a broken test.

**Confidence.** CONFIRMED that the placement, the set of scenarios that turn the oracle on, and C23's
second red text are all absent from the cut, and that both harness precedents run before the step's own
assertion; the preemption in (a) follows if the oracle follows either precedent.

**Breaks.** The cut's red-first convention (`cut.md:947-949`); I-7's and C3's predicted reds; I-8's
oracle.

**What is needed.** The cut must say where in a step `check_release_rule` runs and which scenarios turn
it on, and every red C3, C7 and C23 can produce must be predicted with its text.

### N-4 (Minor) - the release oracle's `own` is a union over bindings, and over-expects for a legitimate config

**Where.** `cut.md:1869-1873` ("`own` is read from the fired binding in `self.bindings`
(`Binding::combination()`, `src/data/binding.rs:193`), unioned over the bindings that carry that
action"); `cut.md:1882-1887` (clause (a): "minus the sided codes the fired binding's trigger names").

**Problem.** The oracle's `own` is the union of the trigger keys of every binding that carries the fired
action, while the engine's release set is the fired binding's own codes intersected with what Windows has
down (Q1 (b), and the owner decision that extras `allow_extra_modifiers` let in stay). With two bindings
that share an action and differ in their modifiers, the union is larger than the fired binding's own set.
Clause (a) has the same ambiguity: it says "the fired binding's trigger" without saying how the harness
identifies which binding fired when several carry the action.

**Consequence.** A config with `Alt+J -> PressKey("Left")` (exact) and `Shift+J -> PressKey("Left")`
with `allow_extra_modifiers: true`: with LAlt and LShift held, only the second binding matches, the
engine releases `{LShift}` and leaves LAlt down, and the oracle expects `{LAlt, LShift}` - it fails a
correct engine with "scenario: down J at +0 ms: expected the release set [VIRTUAL_KEY(160),
VIRTUAL_KEY(164)], got [VIRTUAL_KEY(160)]". No scenario in the lane is stated to use such a config, so
nothing in this lane's suite is known to go red today; the oracle is wrong for the first scenario that
does.

**Confidence.** CONFIRMED for the oracle's union (the text is explicit) and for the engine's rule (Q1 (b)
and the owner decision); PLAUSIBLE for clause (a), whose resolution of "the fired binding" the cut does
not state.

**Breaks.** I-8's oracle; the owner decision that `PressKey` releases only its trigger's own modifiers.

**What is needed.** The oracle must compute the release set of the binding that actually fired, and clause
(a) must say how the fired binding is identified when several bindings carry the action.

### N-5 (Minor) - the `on_timer` call site in `keyboard_hook.rs` is written with a name that is not in scope

**Where.** `cut.md:1613-1617` (I-2: "Call sites, all mechanical ... and `src/hook/keyboard_hook.rs:528`
(`&QuietEnv(t0 + at)`)"); `src/hook/keyboard_hook.rs:520-526` (the `key` closure takes
`(event, at)`) and `:527-529` (the `timer` closure takes only `token`); `:491-499`
(`QuietEnv`, whose `os_key_down` returns `false`).

**Problem.** `at` is a parameter of the `key` closure, not of the `timer` closure, so the text as
written does not compile. And the env it names answers `false` to every `os_key_down`, so if the clock
is substituted the confirm read sees every held sided modifier as up.

**Consequence.** The developer writes the call site as the cut gives it and gets "cannot find value `at`
in this scope" at C3, one of the compile errors the lane meets before any test runs. If they then pass the
closure's own clock, any test in that module that fires a wrapped action from a timer sees an empty
`held` and no restore - a pass or a failure for a reason that has nothing to do with the code under
test.

**Confidence.** CONFIRMED for the scope error and for `QuietEnv::os_key_down` returning `false`; the
second consequence depends on what that module's timer tests assert, which the cut does not say.

**Breaks.** I-2's "Call sites, all mechanical".

**What is needed.** The call-site text must name an env that compiles in that closure and that answers
`os_key_down` for the codes the module's timer tests hold - or the cut must say that those tests do not
exercise the confirm read.

### N-6 (Minor) - fourteen anchors in the Revision 2 text do not point at the line they name

**Where.** The Revision 2 section and its pointers; the tree anchors are in the right-hand column.

| Cited in Revision 2 | Actual |
|---|---|
| `ALT_AND_WIN`, `src/engine/testing.rs:180` (`cut.md:1913`) | `:183` |
| `FakeEnv::os_down`, `src/engine/testing.rs:145-160` (`cut.md:1869-1870`) | `:140-142`; `:145-157` is `impl Env for FakeEnv` |
| `release_unseen`, `src/engine/testing.rs:457-476` (`cut.md:1658`) | `:457-472` |
| `push_step`, `src/engine/testing.rs:1087-1096` (`cut.md:1814`) | the signature is `:1087-1093`; `:1094-1096` is its body |
| `check_mask_of`, `src/engine/testing.rs:1023-1041` (`cut.md:1994`) | `:1023-1036` |
| `fail_if_stuck`, `src/engine/testing.rs:1124-1133` (`cut.md:1683`) | `:1124-1134` |
| `Binding::combination()`, `src/data/binding.rs:193` (`cut.md:1872`) | the signature is `:192`; `:193` is its `match` |
| `Engine::on_timer`, `src/engine/mod.rs:590-606` (`cut.md:1576`) | `:590-602` |
| `resync_from_os`, `src/engine/keys.rs:181-207` (`cut.md:1573`) | `:181-202` |
| `release_all`, `src/engine/keys.rs:209-212` (`cut.md:1572`) | `:209-211` |
| the `InputLeft` arm of `reset`, `src/engine/mod.rs:787-790` (`cut.md:1572`) | `:786-789` |
| the `Reloaded` arm of `reset`, `src/engine/mod.rs:786` (`cut.md:1575`) | `:785`; `:786` is `ResetReason::InputLeft => {` |
| `answer_input_signals`, `src/hook/main_thread.rs:877-905` (`cut.md:1572`) | `:883-904` (the reset at `:896-899` is right) |
| `HookEnv::new` in `reset_engine`, `src/hook/main_thread.rs:352` (`cut.md:1614`) | `:354` |

**Problem.** Three of the fourteen (`check_mask_of` `:1023`, `push_step` `:1087`, `fail_if_stuck`
`:1124`) are the anchors the cut's own section-1 table already gives correctly (`cut.md:35`), so the
revision contradicts its own table. Two mislead rather than merely run long: the `Reloaded` anchor lands
on `ResetReason::InputLeft => {`, the arm that clears every key flag, and `FakeEnv::os_down` lands on
the `Env` impl instead of the reader the oracle calls.

**Consequence.** A developer checking "a reload changes no key record" follows `src/engine/mod.rs:786` and
reads the `InputLeft` arm, which does the opposite of what the table says. Each of the other thirteen
costs a search for the line the cut names. Round 1 raised this class twice (M-9, M-11, ten and nine
anchors), and the text that carries those corrections introduces fourteen more.

**Confidence.** CONFIRMED; all fourteen pairs were read in the tree at `a3eea5a`.

**Breaks.** Round-1 M-9 and M-11 (the same class, in the text that carries their corrections); the cut's
own section-1 anchor table for three of the fourteen.

**What is needed.** Every anchor in the Revision 2 text must point at the line it names.

### N-7 (Minor) - three commit rows still carry predicted reds the revision replaced

**Where.** (a) `cut.md:1103-1109` (C11's row) against `cut.md:1976-1997` (M-10); the scenario at
`src/engine/scenarios.rs:6118-6140`; `expect_mask` at `src/engine/testing.rs:1182-1191`.
(b) `cut.md:998-1004` (C3's row) against `cut.md:1829-1837` (I-7). (c) `cut.md:1020-1026` (C5's row)
against `cut.md:1777-1783` (I-5).

**Problem.** (a) C11's row carries the Revision 2 pointer and says "the red attributes each line to its
test", but its predicted red block was not updated. Its second line, `scenario: repeat Q at +500 ms:
expected no menu mask, got one`, is a step M-10 keeps green: `repeat("Q").expect_masked()` at
`src/engine/scenarios.rs:6131-6133` does not change, and in the new test the repeat at +500 ms is the
masked one. No test C11 leaves behind can produce that line. The row's trailing clause - "in every
scenario that turns `check_mask_rule` on and masks twice in one press" - is answered by M-10's "There is
no third line" (`cut.md:1995`), which names the only other scenario that turns the oracle on and shows it
stays green. (b) C3's row still shows its red in the `assertion left == right failed` shape with
`left: []` and `right: [VIRTUAL_KEY(164)]`, while its own pointer (`cut.md:989`) says the red is in the
harness's shape and I-7 gives `scenario: down J at +0 ms: expected the held set [VIRTUAL_KEY(164)], got
[]`. The harness fails through `fail` (`src/engine/testing.rs:1194`), which panics with
"scenario: {message}", so the row's text cannot appear either. (c) C5's row still shows `left: 2` for the batch of
`(Left, {LAlt})`, while I-5 says "same shape, new numbers" and gives `left: 4` (`cut.md:1777-1783`):
lane 4's `carry_out` puts the mask pair and the press in the shared batch, which is four strokes once the
decision is masked. C5's own pointer (`cut.md:1015`) points at I-5, so the row and the entry disagree.

**Consequence.** (a) At C11 the developer sees two lines - `up Q at +500 ms` from the renamed test and
`repeat Q at +1000 ms` from the oracle - and the row tells them to expect `repeat Q at +500 ms`. The
natural repair is to flip `repeat("Q").expect_masked()` at `src/engine/scenarios.rs:6131-6133` to
`expect_unmasked()`, the change M-10 forbids; that test then fails at C12, when the per-press rule lands
and the first swallowed event of a press is still masked, so the mistake costs a red in a commit that
should be green. (b) At C3 the developer reading the row without the pointer expects an `assert_eq` panic
and gets a `scenario:` line. (c) At C5 the developer sees `left: 4, right: 8` while the row says `left: 2, right: 8`, and cannot
tell from the row whether the extra mask pair is a defect. Nothing reaches the owner in any of the three
cases.

**Confidence.** CONFIRMED (all three rows and their revision entries read; the scenario's steps read at
`src/engine/scenarios.rs:6118-6140`; `expect_mask`'s message and `fail` read at
`src/engine/testing.rs:1182-1194`).

**Breaks.** The cut's red-first convention (`cut.md:947-949`); M-10 and I-7; section 6's pointer's claim
that C3 and C11 "change as section `Revision 2` states" (`cut.md:944`).

**What is needed.** Each commit row and its revision entry must state the same red, and every predicted
line must be producible by a test the commit leaves behind.

### N-8 (Minor) - D9 cites 13.11's steps 3 and 8 at the headings of two other sections

**Where.** `cut.md:648-649` (D9: "Known issue 98 (`book/src/config/known-issues.md:166`) and steps 3 and 8
of `actions.md` section 13.11 (`book/src/config/actions.md:424`, `:444`) change with it (section 9)")
against `cut.md:1384` (section 9's 13.11 row, which cites "steps `:318`, `:323`, `:324`, `:332`,
`:353`").

**Problem.** The two anchors do not point at steps 3 and 8 of section 13.11. `book/src/config/actions.md:424`
is `### 14.4` (`Text("...")`) and `:444` is `### 14.5` (`Paste("...")`); 13.11's steps 3 and 8 are at
`:318` and `:323`, which is what the cut's own section-9 row cites and what section 5(c) of this report
checked. D9 carries a Revision 2 pointer (`cut.md:618`), but this sentence was not rewritten by the
revision.

**Consequence.** A developer who follows D9's sentence to make the C22 doc edit lands on the heading of
section 14.4 or 14.5 instead of on step 3 (the wait) or step 8 (the check) of 13.11, so the doc change for
the removed modifier wait is made in the wrong place or not at all - while the correct lines sit in the
same cut, in a row the developer has no reason to open.

**Confidence.** CONFIRMED (`actions.md:424`, `:444`, `:318` and `:323` read; the section-9 row read).

**Breaks.** The cut's own section-9 row (`cut.md:1384`); the C22 doc edit for the removed wait.

**What is needed.** D9's sentence must cite the same lines as section 9's row, or say what it means. The
sentence was not rewritten by Revision 2; I raise it because it contradicts a row of the same cut and
because the architect's own unverified list flags the 13.11 step numbers.

The rest of the Revision 2 text was read in full and is consistent with the tree at `a3eea5a`; the only
contradictions I found are N-1, N-2, N-7 and N-8.

## 5. The items the brief asks me to settle (brief item 3)

### (a) Does the I-2 scenario's RON load? - Yes

The scenario (`cut.md:1662-1670`) is
`( bindings: [ (keys: "LCtrl", action: PressKey("Escape"), trigger: Hold(300), block_default: false) ] )`.

| Part | Checked against | Result |
|---|---|---|
| `block_default: false` | `src/config/schema.rs:53` (`pub block_default: Option<bool>`), the resolution at `src/config/loader.rs:517-521`, and the loader test `an_explicit_block_default_wins_over_its_default` (`src/config/loader.rs:907-918`) | accepted: an explicit value on a modifier-only binding wins over its default |
| the default it overrides | `src/data/binding.rs:183-188` (`blocks_by_default`, false for a modifier-only combo under a deferred trigger) | for `LCtrl` under `Hold(300)` the default is already `false`, so the explicit field is redundant and harmless, and the `LCtrl` key-down reaches Windows as `expect_passed()` needs |
| `PressKey("Escape")` | `src/data/vk_name.rs:290-291` (`parse_vk("Esc")` and `parse_vk("Escape")` both give `VK_ESCAPE`) | parses today, before C16's combination branch exists, so the scenario does not depend on this lane's own loader change |
| `Hold(300)` | the loader's trigger syntax, as its own tests use it | parses |

So the scenario loads at C3, the commit that adds it. One clarification, not a finding: the cut writes
`block_default: false` explicitly "because the loader resolves a missing field to `true` for every binding
but a deferred modifier-only combo" - for this binding the missing field would already resolve to `false`,
so the explicit value is belt and braces. The scenario is correct either way.

### (b) Can M-6's adapter test observe `input::recorded()`? - Yes, and the "empty" assertion is sound

| Step | Checked against | Result |
|---|---|---|
| a fast `PressKey` reaches the recorder | `src/hook/keyboard_hook_callback.rs:341-351` (`fast.strokes()` into the batch) and `:375` (`input::send_counted(&mut batch)`) | yes, on the calling thread |
| `send_counted` records under test | `src/platform/input.rs:343-349` (`#[cfg(test)] record(Recorded::Batch{..})`) | yes |
| the recorder's scope | `src/platform/input.rs:566-571` (`thread_local!` `static RING: RefCell<Ring>`) | per thread, so batches other tests send cannot pollute the assertion |
| what `recorded()` does | `src/platform/input.rs:582-584` (it calls `take()` on the ring) | it drains the ring and returns `(Vec<Recorded>, u32)`, the second element being the dropped count; no reset call is needed, and a twin that runs after the empty assertion sees only its own block |
| the fake-`LCtrl` twin records nothing | `src/hook/keyboard_hook_callback.rs:325-327` (the early return before any batch) | yes |
| the test must not read `FastAction::run` | `src/core/windows_actions.rs:214-216` (under `#[cfg(test)]` `run` only pushes into `FAST_ACTIONS_RUN`) | the assertion must be on `input::recorded()`, which is what M-6 says |

So the pin works as M-6 describes: at C23 the stub `is_fake` lets the binding fire, one batch is recorded and
the "empty" assertion fails; after C24 nothing is recorded and it passes. The test reads `.0` of the tuple.

### (c) A third item the cut declares unchecked: the 13.11 step numbers - all six are right

The cut's fifth unverified item (`cut.md:2033-2034`) asks whether `book/src/config/actions.md:292`,
`:318`, `:323`, `:324`, `:332`, `:353` are the lines section 9's row (`cut.md:1384`) says they are.
They are:

| Cited | What is there |
|---|---|
| `:292` | `<a id="s13-11"></a>`, the section's anchor; the heading `### 13.11` is `:293` |
| `:318` | step 3, the wait for the eight modifiers - "step 3 (the wait) goes" |
| `:323` | step 8, the check before the keystroke - "step 8 loses the modifier term" |
| `:324` | step 9, the keystroke batch - "step 9 sends the wrapped keystroke" |
| `:332` | the "Key to keystroke, worst case" row, which names "3 s of held modifiers" - "the worst case at `:332` loses its 3 s" |
| `:353` | the held-modifiers warning, whose `> [!WARNING]` marker is `:352` - "the held-modifiers note at `:353` becomes the new rule" |

That item is closed. The same two steps are cited wrongly in D9; that is N-8.

## 6. The readiness checklist spot-check (brief item 4)

The checklist (`cut.md:2037-2065`) ticks twenty items, marks item 7 N/A and says fourteen changed. Both
counts are right: 21 rows, fourteen "changed" (1, 2, 4, 6, 8, 9, 10, 13, 15, 16, 17, 18, 19, 20) and seven
unchanged (3, 5, 7, 11, 12, 14, 21). I checked each of the fourteen claims against the text it names.

| # | Claim in the "What Revision 2 changes" cell | My check |
|---|---|---|
| 1 | KS-19's repeat path gains a scenario (I-3); the missed key-up gains a scenario and M13 (I-2) | real: I-3's scenario at `cut.md:1715`, I-2's at `:1657-1680`, M13 at `:1687-1691` |
| 2 | Four `actions.md` lines added (I-6); seven doc anchors corrected; KS-19's status line named (M-11) | real: I-6's table (`cut.md:1794-1799`) names `:173`, `:174`, `:175`, `:487`; M-11 names `book/src/audit.md:484` |
| 4 | I-2 adds five rejected alternatives; I-1, I-3, I-5, I-7, I-8 carry their reason | real: five bullets at `cut.md:1633-1641` |
| 6 | The timer read runs on the main thread in the drain, at most eight `GetAsyncKeyState`, never in the callback | real (`cut.md:1643-1649`), but the bound holds only if the read is gated, which N-1 puts in doubt |
| 8 | The repair rule has one reading (I-1); the shape of a masked decision is fixed (I-5) | real: I-5 at `cut.md:1759-1787` |
| 9 | M-3's sentence names the five-code mask predicate against the eight-code held set | real (`cut.md:1909-1915`) |
| 10 | I-2's reset enumeration replaces the round-1 claim | real (`cut.md:1567-1580`), and it matches `src/engine/mod.rs:773-792` |
| 13 | Section 4's `GetAsyncKeyState` row gains the timer path's use of `Env::os_key_down` | real (`cut.md:1645-1646`, pointer at `:890`) |
| 15 | C3's red in the harness's shape (I-7); C5's numbers 4 and 8 (I-5); C11's two lines attributed (M-10); C23 gains a red adapter pin (M-6) | the cell is real, the verdict is **not justified**: the I-2 red cannot appear (N-2), C11's row contradicts M-10 (N-7), C23's adapter red has no text (N-3) |
| 16 | `on_timer` takes `Env` and the harness passes its own; `up_unnoticed` models the missed key-up | real (`cut.md:1586-1595`, `:1657-1660`) |
| 17 | M13 is added to section 10 | real (`cut.md:1687-1691`) |
| 18 | The three pins of I-4 are named with their new values in C2 and C22 | real: I-4's table (`cut.md:1747-1751`) gives (a) `1600` and (b) the token counts to C2 and (c) the `SIDED_MODIFIERS` deletion to C22 |
| 19 | I-6's four lines carry their commits; M-8's CHANGELOG line goes with C16 | the cell is real, the verdict is **not justified**: the I-2 fix is in no commit row (N-1), so the branch cannot be bisected to it |
| 20 | The release-set oracle (I-8) and the missed-key-up row (I-2) | real: I-8 at `cut.md:1852-1894`, section 7's pointer at `:1273` |
| 3, 5, 7, 11, 12, 14, 21 | unchanged | not re-walked this round; nothing in the revision touches them |

All fourteen "changed" cells describe real changes; what does not hold is two of the verdicts. The closing
line "No item is unticked, and the verdict stays **CUT READY**" is not justified while N-1 and N-2 are open.

## 7. What I could not verify

1. **The confirm read's timing.** Whether a key-down decided microseconds earlier in the same drain pass is
   already applied by Windows when `confirm_sided_modifiers` asks (section 2's one doubt). Every engine
   timer is armed for at least its gesture's term, so the state should have settled; the check that settles
   it is the smallest term the loader accepts for `Hold`, `Tap` and `DoubleTrip` in
   `src/config/loader.rs`. Not read this round.
2. **Whether D9 deletes `FakeDesk::modifier_down`.** The cut's own unverified item (`cut.md:2035`) is now
   read: `src/core/executor/testing.rs:469-470` are `assert!(ports.desk.modifier_down());` and
   `assert!(!ports.desk.modifier_down());` in a `runner.paste()` test. D9 removes the modifier wait
   (`cut.md:618` and section 5's row for `src/core/executor/paste.rs`), and the touch-set row for
   `src/core/executor/testing.rs` names only three additions (`with_held_modifiers`, `press_calls`,
   `last_release`). If the wait's `modifier_down` goes, these two assertions and the method they call go
   with it, and C22 will not compile until they do. The check that settles it: read the `Desk` trait in
   `src/core/executor/paste.rs` and `FakeDesk`'s `modifier_down` and see whether D9 deletes them. I did
   not raise it as a finding because both the row and the sentence lie outside the patched regions.
3. **`check_mask_rule` under a generic `VK_MENU` injector** (the cut's first unverified item,
   `cut.md:2024-2026`): partly settled. `check_mask_of` (`src/engine/testing.rs:1023-1036`) asks the
   modelled OS only for the four codes of `ALT_AND_WIN` (`:183`), so a scenario that injects a generic
   `VK_MENU` and asserts a mask parts company with the oracle. Whether any scenario in the lane does that
   is the remaining check: search `src/engine/scenarios.rs` for `VK_MENU`, `down("Menu")` and
   `down("Alt")`.
4. **The real frequency of every residual** (risks 1 to 7) and **`wrap_into`'s stroke order** for a
   40-record batch: only the manual checks M1, M2, M6, M8 and M13 on the owner's machine can show them, and
   no agent may run one.
5. **The bench numbers.** No build and no bench was run, as the brief requires; the gates were checked for
   internal consistency only.
6. **The round-1 verified-sound list.** Not re-walked: this round is delta-scoped, and nothing in the
   revision touches the decisions it covers.

## 8. Findings table and counts

| ID | Severity | Where | Consequence in one line |
|---|---|---|---|
| N-1 | Important | `cut.md:944`, `:1003-1008`, `:1564-1565`, `:1657`, `:1693`, `:1715`, `:912`, `:916-940`, `:984-985`, `:1161-1165`, `:1597-1598`, `:1613-1617`, `:1685-1691` | the I-2 read is in no commit row, C3 breaks three unscheduled files, and without the read the missed-key-up sequence sticks `LCtrl` down |
| N-2 | Important | `cut.md:1674-1678`, `:1829-1837`, `:984-996`, `:1738`, `:1826-1827`, `:1821-1822`, `:1662-1670` | the I-2 scenario is green at C3, so the fix has no red before it |
| N-3 | Minor | `cut.md:1856-1858`, `:1849-1850`, `:1875-1880`, `:1243-1261`, `:1939-1947` | the release oracle's place in a step is unstated, and C23's second red has no text |
| N-4 | Minor | `cut.md:1869-1873`, `:1882-1887` | the oracle's union over-expects when two bindings carry one action |
| N-5 | Minor | `cut.md:1613-1617`, `src/hook/keyboard_hook.rs:491-529` | `at` is not in scope in the `timer` closure, and `QuietEnv` answers every key up |
| N-6 | Minor | fourteen anchors in Revision 2 (table in section 4) | each costs a search, and two land on the wrong arm or the wrong function |
| N-7 | Minor | `cut.md:1103-1109`, `:998-1004`, `:1020-1026` against `:1976-1997`, `:1829-1837`, `:1777-1783` | three commit rows still predict reds the revision replaced |
| N-8 | Minor | `cut.md:648-649` against `cut.md:1384` | D9 cites 13.11's steps 3 and 8 at the headings of 14.4 and 14.5 |

**Critical 0 / Important 2 / Minor 6 - CHANGES_REQUESTED.** All twenty round-1 findings are closed (section
1). The two open Important findings both concern the I-2 fix, so the lane's central new behaviour is
designed but neither scheduled nor red-first. Two Important findings are open, which is the case the
rulings allow a third round for.

**Anchors.** The 37 pointers, the whole `## Revision 2` section and every tree anchor this report cites
were read at `a3eea5a`. Fourteen Revision 2 anchors do not point at the line they name (N-6), and two more
contradict the cut's own row (N-8).
