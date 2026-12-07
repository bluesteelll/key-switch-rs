# Critique: p3-3.1-held-modifiers (round 1)

Critical 0 / Important 8 / Minor 12

Examined: `<repo>` = `C:\projects\switch-rs` at `a3eea5a` (master, clean), read-only. No build, no test, no bench,
no git state change, no edit outside this file. Cut: `<orch>/p3-3.1-held-modifiers/cut.md` (1436 lines).
Verdict: **CHANGES_REQUESTED**.

This file is written incrementally. Section A (engine anchors, D1/D2/D5/D10/D11), section B (input module,
hook adapter, executor, paste) and section C (docs and book, acceptance, bench, commit plan, owner decisions,
questions) are complete; the findings table and the counts close it.

---

## A. Findings

### I-1 (Important) - D10's repair rule cannot be implemented from its own text, and its four tests do not cover the stroke the lane adds

**Where.** Cut D10 (`owed_key_ups` doc comment), section 6 C19/C20, section 11 risk 4.

**Problem.** The rule reads "the key-ups the first `sent` strokes of `strokes` still owe Windows: a key-down that
was inserted whose key-up was not". The lane's own wrapped batch ends with strokes that are key-downs with **no
key-up anywhere in the batch**: the restore key-downs of `release` (D3), whose key-up is the user's physical one.
Under the rule as written, a restore key-down that was inserted is "a key-down that was inserted whose key-up was
not", so the repair would send its key-up.

**Consequence (concrete).** `(Left, {LAlt})` is the 8 strokes `E8 d, E8 u, LAlt up, Left d, Left u, LAlt d, E8 d,
E8 u`. `SendInput` inserts 6 of 8. The strict reading reports "LAlt up" as owed and the repair releases LAlt
while the user still holds it: `Alt+J` held, then `J`'s batch cut short, leaves Alt up in Windows for the rest of
the press, so the next `Alt+J` is a plain `j`. The partner-based reading (pair a key-down with a key-up that exists
in the batch) reports nothing, which is right. Both readings satisfy C19's first three cases; the fourth, "a full
batch owes nothing", is green under the stub and would go **red at C20** under the strict reading, because
`[LAlt up, Left down, Left up, LAlt down]` with `sent == 4` has an unpaired `LAlt down`. So C20 either breaks a gate
it declares green or the rule is silently narrowed, and no test covers the case that matters (a short prefix that
*includes* a restore key-down).

**Confidence.** CONFIRMED (traced in the cut; the stroke set is new code, so there is nothing in the tree to check).

**Breaks.** The lane's binding rule "no key may ever stick / never prefer a stuck key over a lost one" (spec
preamble, CLAUDE.md principle 1 context), FU-I1 which this lane closes, checklist item 18.

**What is needed.** State the rule so that it has one reading - a key-down is owed only when a key-up for the same
code exists later in the same `strokes` slice - and add the case that only that reading produces: a batch cut
after its restore key-down owes nothing. The lane-4 lesson "a rule with two terms needs a test per term" applies
verbatim.

### I-2 (Important) - D4's declared residual (b) is false for the restore path: a missed key-up plus a timer decision leaves a modifier down in Windows for good

**Where.** Cut D4 "Residual (declared)" (b) and D1 (the set is computed in `Engine::on_timer` too), D4a
(`on_injected` wrap key-down returns `!holds_in_windows(vk)`), `src/engine/mod.rs:590-602`, `src/engine/mod.rs:578-579`,
`src/engine/mod.rs:1044-1050`, `src/engine/keys.rs:127-143`, `src/engine/keys.rs:214-216`.

**Problem.** Residual (b) says: a key-up the hook never saw leaves the modifier up in Windows while the engine
holds it, "the next key-down's `clear_released_modifiers` drops the flag, and nothing sticks". The second half
does not hold once a restore has been sent. `holds_in_windows` is `active && !key_down_swallowed`
(`keys.rs:214-216`: only `LastDown::Suppressed` counts as swallowed, so `Passed` and `RepeatSuppressed` both
answer "held"). A wrap restore is passed whenever the engine believes the modifier is down, and D4a lets it change
no record. The next key-down's `clear_released_modifiers` then asks the OS (`keys.rs:138`) and finds the modifier
**down**, because the daemon's own restore put it down. The flag is kept, and nothing ever sends the key-up.

The OS check that would have caught the stale flag runs only at a key-down (`mod.rs:578-579`, over
`ModifierSet::ALL`) and, at a key-up, only when the key-up is suppressed and only over `ModifierSet::MENU`
(`mod.rs:1044-1050`). `Engine::on_timer` (`mod.rs:590-602`) reads no OS state and calls no check, and D1 has it
compute `held` all the same.

**Consequence (concrete key sequence).** `LCtrl Hold(300) -> Escape`, the user's `LCtrl` key-up never reaches the
hook (known issue 88, `book/src/config/known-issues.md:156`; or `LowLevelHooksTimeout` drops it), and no reset with
an OS read runs in between. The Hold timer fires: `held` = {LCtrl}, `release` = {LCtrl}, the batch is
`LCtrl up, Escape d, Escape u, LCtrl d`. The guard asks `holds_in_windows(LCtrl)`, which is stale-true, so the
restore passes. `Ctrl` is now down in Windows although nobody holds it, and the engine's record agrees with
Windows, so `clear_released_modifiers` keeps it. Every later `a` is `Ctrl+A` until the user presses and releases
Ctrl. Before this lane the same sequence sent a plain `Escape`: the lane turns a lost state into a stuck one, which
is the trade the owner's rule forbids.

**Confidence.** CONFIRMED for the mechanism (the four code sites are read). PLAUSIBLE for the frequency of the
trigger: it needs a missed key-up that no reset clears, and I could not establish from the tree which resets run on
a session switch versus a hook timeout. The check that would settle it: for each `ResetReason` and for the
no-reset case, whether `active` can be true while `GetAsyncKeyState` says up at the moment `on_timer` runs.

**Breaks.** "No key may ever stick; never prefer a stuck key over a lost one" (spec preamble, HANDOFF owner
answers), D4's own justification, checklist item 10.

**What is needed.** Either the guard must not trust a record that no OS read has confirmed since the modifier's
last key-down on a decision that reads no OS state (a timer decision), or the lane must show that `on_timer` can
never see a stale `active` flag - with the reset paths and the missed-key-up path enumerated - or the residual must
be rewritten to say what actually happens. A direction, not a design: the guard's question and `held`'s source
should be the same question on every path, including the timer.

### M-1 (Minor) - section 1's re-location of `mask_if_swallowed_under_alt_or_win`'s call sites is wrong

**Where.** Cut section 1, row `src/engine/mod.rs:1011-1019`; D5 "runs at the end of `on_key_down` (... after the
call at `:1044`) and of `on_key_up` (`:1005`, after `:1077`)".

**Problem.** The function is at `src/engine/mod.rs:1059-1063` as the table says, but its two call sites are
`src/engine/mod.rs:1001` (end of `on_key_down`, whose signature is at `:794`) and `src/engine/mod.rs:1051` (end
of `on_key_up`, whose signature is at `:1005`). `:1044` is the `if decision.suppress` block of `on_key_up` and
`:1077` is inside `mod tests`.

**Consequence.** `note_mask_window` is specified to run "after the call at `:1044`" / "after `:1077`", which the
developer cannot locate; the right places are `:1001` and `:1051`. No behaviour change.

**Confidence.** CONFIRMED (`src/engine/mod.rs:1001`, `:1051`, `:1044`, `:1077` read).

**Breaks.** nothing; cost is one developer round.

**What is needed.** Correct the two line numbers.

### M-2 (Minor) - D2 says "four" fire sites in `gestures.rs` and lists five

**Where.** Cut D2, "the four `fire.push`/`fire.extend` sites in `gestures.rs` (:201, :208, :363, :407, :435)".

**Problem.** Five sites are listed. All five exist and are fire sites (`src/engine/gestures.rs:201` `fire.push(double)`,
`:208` `fire.extend(deferred_tap)`, `:363` `fire.push(tap)`, `:407` `fire.push(action)`, `:435` `fire.push(tap)`).

**Consequence.** None beyond the count; the storage plan (`Press.own`, `DueHold.own`, `Released.fired`) does cover
all five, since `:201`/ `:208` read `earlier`, `:363`/ `:435` read a removed `Press` and `:407` reads a
`DueHold` or a `Press`.

**Confidence.** CONFIRMED.

**What is needed.** Say five.

### M-3 (Minor) - `ModifierSet::MENU` includes the generic `VK_MENU`, and D1/D5/D12 lean on it without saying so

**Where.** Cut D1 (`sided_down_in_windows` "generalised from `ModifierSet::MENU` to `ModifierSet::SIDED`"), D5
(`alt_or_win_down_in_windows` keeps its callers), D12 (`check_mask_rule`'s oracle "the modelled OS has an Alt or Win
down"), `src/engine/modifiers.rs:54`.

**Problem.** `MENU` is `{VK_LMENU, VK_RMENU, VK_MENU, VK_LWIN, VK_RWIN}` - five codes, the generic Alt among them -
while `SIDED` is eight codes and `RELEASE_ORDER`/`ReleaseSet` (D3) are eight. `alt_or_win_down_in_windows` therefore
answers true for an injector's generic `VK_MENU` with no sided Alt down, while `held`/`release` can be empty.

**Consequence (concrete).** A third-party injector holds generic `VK_MENU`; a swallowed event asks for the mask
(`suppress && window && alt_or_win_down_in_windows()` is true), while the wrapped action's `release` is empty, so
D3's "leading pair when `mask` is set **or** `release` holds an Alt or Win" still sends one pair - the two halves
agree here. The divergence is in the other direction: D6's Hold rule and D12's oracle both read
`alt_or_win_down_in_windows()`, which is the five-code predicate, so a Hold on a passed `LAlt` under a generic
`VK_MENU` injector behaves differently from `held`. Nothing sticks; the risk is a mask the model and the code
disagree about.

**Confidence.** CONFIRMED for the set contents (`src/engine/modifiers.rs:41-54`); PLAUSIBLE for the consequence,
which I did not trace through `check_mask_rule`.

**What is needed.** One sentence in D5 or D12 saying which predicate the oracle models, and that `held` (eight
codes) and the mask rule (five codes) are deliberately different sets.

### M-4 (Minor) - D11's `KeyState` range and D1's `clear_released_modifiers` range are off

**Where.** Cut D11 "`KeyState` (`src/engine/keys.rs:79-330`)"; D1 "Why" and D4 "Why", `clear_released_modifiers`
(`src/engine/keys.rs:123-143`); D4a, `track_injected` (`src/engine/keys.rs:150-163`); D1, `alt_or_win_down_in_windows`
(`src/engine/keys.rs:291-298`).

**Problem.** `KeyState` is `src/engine/keys.rs:74-86` with its inherent impl at `:88-297` and the `HeldKeys` impl at
`:299-319`; `:330` is in `mod tests`. `clear_released_modifiers` is `:127-143` (`:123-126` is its doc comment).
`track_injected` is `:150-159`. `alt_or_win_down_in_windows` is `:291-296`.

**Consequence.** None; the symbols are unambiguous. `src/engine/keys.rs:682` (the test D1 cites) is right: it is
`alt_or_win_down_in_windows_counts_held_keys_whose_key_down_was_not_swallowed`.

**Confidence.** CONFIRMED.

**What is needed.** Tighten the four ranges.

---

## Anchors checked so far (section A)

Read and compared against the cut's claim: `src/engine/mod.rs:290-320` (KeyEvent at `:299`, confirmed),
`:400-425` (`Decision` `:405-420`, `fire: Vec<BindAction>` at `:410`, "Always `false` for a timer" at `:418`,
confirmed), `:550-610` (`on_key` `:558`, `on_timer` `:590`, `gestures.on_timer` at `:596`, confirmed),
`:765-800` (`reset` `:773`, `on_key_down` `:794`, confirmed), `:875-965` (fire sites `:884`, `:928`, `:957`,
confirmed), `:995-1090` (mask calls `:1001`/ `:1051`, mask fn `:1059-1063`, `on_key_up` `:1005`,
`fire.extend(released.fired)` `:1018`, confirmed), `src/engine/keys.rs:40-169` (`LastDown` `:55-71`, `KeyState`
`:74-86`, `resync_modifiers` `:104`, `clear_released_modifiers` `:127`, `track_injected` `:150`, confirmed),
`:170-229` (`resync_from_os` `:181`, `release_all` `:209`, `key_down_swallowed` `:214`, `press` `:220`,
`release` `:228`, confirmed), `:225-344` (`mark_blocked` `:235-239`, `alt_or_win_down_in_windows` `:291-296`,
confirmed), `:670-699` (test at `:682`, confirmed), `src/engine/modifiers.rs:1-80` (`SIDED` `:41-50` in the order
LShift, RShift, LCtrl, RCtrl, LAlt, RAlt, LWin, RWin; `MENU` `:54`; `of` is a private `const fn` at `:61`,
confirmed), `src/engine/winner.rs:70-114` (`GroupArming` `:94-102`, `keys: &'a KeyCombination` at `:95`, confirmed),
`src/engine/gestures.rs:60-159` (`Press` `:64-70`, `Phase` `:72-91`, `DueHold` `:129-134`, `Released`
`:138-147` with `fired: Option<BindAction>` at `:140`, confirmed), `:165-274` (`press` `:174`, fire sites `:201`,
`:208`, confirmed), `:350-449` (`on_timer` `:374`, fire sites `:363`, `:407`, `:435`, `fire_closed_windows`
`:413`, confirmed), `src/data/key_spec.rs:100-159` (`KeySpec` `:124-129`, `AnySide` `:126`, confirmed),
`src/data/key_combination.rs:1-60` (`keys: Vec<KeySpec>` at `:13`, confirmed), `src/data/binding.rs` (whole file:
`BindingKind::Combo/Sequence{steps: Vec<KeyCombination>}/Chord{keys: Vec<KeySpec>}` `:22-32`,
`Binding::combination() -> Option<&KeyCombination>` `:193`, confirmed).

Wrong so far: 2 call-site lines in M-1 (`:1044`, `:1077`), 4 loose ranges in M-4, 1 miscount in M-2.

---

## B. Findings (input module, hook adapter, executor, paste)

### I-3 (Important) - D1's own-key adjustment has no auto-repeat case, so a passing modifier's repeats fire wrapped output with that modifier down

**Where.** Cut D1 ("with the event's own key adjusted as the scope's T2 says: a key-down that passes is left
out ... a key-up that passes is put in"), `src/engine/mod.rs:558` (`on_key`), `:796` (`was_repeat`),
`:964-992` (the repeat branch), `:999` (`mark_passed`), `src/engine/keys.rs:220-225`, `:291-296`.

**Problem.** The exclusion is right for the *first* key-down of a key that passes: Windows applies it after the
hook returns (`src/hook/keyboard_hook_callback.rs:117-118`). It is wrong for an auto-repeat of that key: by then
Windows has had the modifier down since the first event, and the engine's own records say so
(`active` true from `press`, `last_down == Passed` from `:986-987`/ `:991`). D1 states the rule without
the distinction, so a wrapped action fired on such a repeat computes `held` without the modifier. `on_key`
does not even have `was_repeat` in scope - it is computed inside `on_key_down` at `:796` - so the adjustment
cannot be made at the site D1 names (`on_key`, after the decision is built) without surfacing it.

**Consequence (concrete key sequence).** `LAlt -> PressKey("Escape")` with `block_default: false` (the loader
allows it; `src/data/binding.rs:183-188` only defaults it to `false` for a deferred modifier-only combo) and
`repeat` at its default `true` for `PressKey`. The first `Escape` goes out before Windows applies LAlt.
Every auto-repeat then fires `PressKey("Escape")` with LAlt down in Windows: `own` = {LAlt}, `held` = {} under
the rule as written, `release` = {}, nothing is released, and the application receives `Alt+Escape` at the
repeat rate. That is KS-19 left unfixed on the repeat path of the very rule the lane adds, and the cut presents
D1 as complete.

**Confidence.** CONFIRMED (rule text, record state and the `was_repeat` scope read).

**Breaks.** The lane's goal ("on every path"), KS-19, known issue 30's shape, the acceptance line "an output no
longer combines with the held modifiers".

**What is needed.** State the adjustment per event kind - a first key-down that passes is left out; an
auto-repeat of a key-down that passed is put in; a key-up that passes is put in - and name the scenario that
pins the repeat, with the config that reaches it.

### I-4 (Important) - three tests break in commits the cut declares green, and none of them is named

**Where.** Cut D3 (`BATCH_CAPACITY` 16 to 40), D4 (`wrap_sentinel`), D9 (`modifier_down` removed), section 5's
touch-set row for `src/platform/input.rs` ("the size pin"), section 6 C2 and C22.

**Problem and evidence.**

(a) `a_record_and_its_buffer_have_the_size_the_build_assumes` (`src/platform/input.rs:753-760`) asserts
`size_of::<[MaybeUninit<INPUT>; BATCH_CAPACITY]>() == 640` with `assert_eq!`. At 40 it is 1600. The cut names only
`a_stroke_and_a_batch_stay_small` (`:738-748`), which it does change to `<= 256`.

(b) `the_input_module_is_the_only_injection_site` (`src/platform/input.rs:641-700`) pins `injected_sentinel()` to
exactly 2 production lines in `src/core/constants.rs` and 1 in `src/platform/input.rs`. `src/core/constants.rs`
has 2 today (`:15` the definition, `:31` inside `is_injected_event`). D4's `wrap_sentinel()` is
`injected_sentinel() ^ WRAP_BIT`, which makes it 3. `code_lines` and `production_lines`
(`src/scan.rs:118-213`, `:296-302`) count code and drop comments, so a doc comment does not absorb it.

(c) `SIDED_MODIFIERS` (`src/core/executor/paste.rs:91-100`, inside `#[cfg(not(test))] mod win32` at `:70-71`)
has exactly one user, `modifier_down` (`:157`), which D9 removes. D9's list of what goes names `MODIFIER_POLL`,
`MODIFIER_LIMIT`, the wait, its warn line and `Attempt::modifiers_since` - not this const. An unused const in
the lib target fails `clippy --all-targets -- -D warnings`.

**Consequence.** Three red gates in C2 (twice) and C22, each a one-line fix the plan did not schedule, in
commits the cut's checklist item 18 declares green; the touch-set row for `src/platform/input.rs` is incomplete.

**Confidence.** CONFIRMED (all three sites read).

**Breaks.** Checklist items 18 and 19, section 6's red-first convention.

**What is needed.** Name all three in the touch set and in C2/C22 with their new expected values: 1600 for the
buffer pin, 3 for `src/core/constants.rs` (or a new `wrap_sentinel()` token row in the scan), and the const
deleted or reused by `held_modifiers`.

### I-5 (Important) - C6 does not say whether a masked decision that fires one wrapped action is one `SendInput` of 8 strokes or two of 2 + 8

**Where.** Cut D3 (`wrap_into`: "the leading menu mask key pair when `mask` is set **or** `release` holds an Alt
or Win"; "one `SendInput` per wrapped action"), section 6 C5 (predicted red `left: 2 / right: 8`, "the batch of
(Left, {LAlt}) is 8 strokes") and C6 ("The decision's `mask` joins the first batch the decision sends, as lane 4
does"), section 8 R22m, `src/hook/keyboard_hook_callback.rs:331-338` and `:341-351`.

**Problem.** Lane 4's `carry_out` pushes the decision's mask into the shared batch first (`:331-338`) and then
appends each action (`:341-351`). C6 says a wrapped action "flushes the pending batch, builds its own with
`Batch::push_wrapped(payload, release, mask)`". With the mask already in the pending batch, the flush sends a
2-stroke mask batch, and the wrapped batch is then built with `mask` either true (a second leading pair: 10
strokes in two calls) or false (8 strokes in two calls). Nothing in the cut says which. `wrap_into` writes a
leading pair for `release` holding an Alt or Win regardless of `mask`, so `(Left, {LAlt})` is 8 strokes either
way and the unit test cannot tell the two shapes apart.

**Consequence.** C5's predicted red and R22m's definition (`Decision { mask: true, held: {LAlt}, fire: [Fired {
PressKey(VK_LEFT), release: {LAlt} }] }`, gated `H R22m p50 <= H R22 p50 + H R21m p50`) both depend on the
answer: a two-call decision makes R22m time two `send_counted` calls and makes `input::recorded()` hold two
batches, so the C5 assertion "the batch ... is 8 strokes" is either about the second batch or wrong. D3's
justification for one call is about the release/payload/restore unit, which survives both shapes, so the
choice is free - it just has to be made.

**Confidence.** CONFIRMED (the ambiguity is in the text; lane 4's order is read).

**Breaks.** C5's predicted red, R22m's gate, D3's "one `SendInput`" claim as written, checklist item 15.

**What is needed.** One sentence fixing the shape - whether `Decision.mask` is consumed by the first wrapped
batch or by a leading mask-only batch - and the recorded stroke count and batch count C5 asserts.

### M-5 (Minor) - D7's list of arms that need a new match arm omits two exhaustive matches

**Where.** Cut D7, "New arms, all in the same commit: the manual `Debug` (`:62`), the manual `PartialEq`
(`:135-166`), `as_fast` (`:257`), `to_system_function` (`:282`, covered by its `_ => None`),
`repeats_by_default` (`:303`, `true` like `PressKey`), `Display` (`:369`)".

**Problem.** `FastAction::run` (`src/core/windows_actions.rs:218-234`) and `Win32Runner::action`
(`src/core/executor/mod.rs:150-172`, with `BindAction::PressKey(_)` at `:164`) are exhaustive matches with no
`_`. `FastAction::PressCombo` needs an arm in the first and `BindAction::PressCombo` in the second; the second
reaches `fast.run()` (`:168-170`), so the first's new arm must also decide what a `PressCombo` does when it
runs outside `carry_out`.

**Consequence.** Two compile errors the cut did not schedule and one undecided behaviour.

**Confidence.** CONFIRMED.

**What is needed.** Add both matches to the list and say what `FastAction::PressCombo` does in `run`.

### M-6 (Minor) - the adapter's `scanCode` copy has no test, and Q9 depends on it

**Where.** Cut D11, section 6 C23, `src/hook/keyboard_hook_callback.rs:227-235` (`key_event`), `:245-284`
(`decide_event`), `:292-301` (`track_injected`), `:407-409` (the SAFETY comment), `:415` (the call).

**Problem.** D11's acceptance is three engine scenarios, and D12's `down_with_scan`/`up_with_scan` call the
engine, not the adapter (`src/engine/testing.rs:950`). The one line that delivers the scan code -
`decide_event(hook, wparam, event.vkCode, event.dwExtraInfo)` gaining `event.scanCode` - is not pinned by any
test the cut names, and the adapter's own helper `call_keyboard_callback` (used at `:955`, `:976-977`) passes
no scan code.

**Consequence.** If the argument is forgotten, every automated test stays green and Q9 - a Breaking owner
decision - is a no-op on the owner's machine; only manual check M7 would show it.

**Confidence.** CONFIRMED for the absence; the change itself is named in C23.

**What is needed.** A unit test on `key_event` or `decide_event` asserting the `KeyEvent::scan_code` built
from a `KBDLLHOOKSTRUCT` with `scanCode: 0x21D`.

### M-7 (Minor) - D9's re-expressed "nothing was pasted" rule is wrong when the wrapped batch has a leading mask pair

**Where.** Cut D9 ("`sent` at or below the number of leading release strokes means no keystroke went out"),
`src/core/executor/paste.rs:684-695` (today `sent <= modifiers`, the modifier key-downs at the front of the
payload).

**Problem.** With the wrap the strokes before the payload are `[E8 down, E8 up]? + [release key-ups]`, so the
boundary is `sent <= leading`, not `sent <= k`. D9's wording leaves the mask pair out.

**Consequence.** `sent == 2 + k` (the mask pair and every release inserted, no payload) is judged "a keystroke
went out", so the paste schedules a clipboard restore it does not need. The wrong branch is the safe one: the
clipboard is put back either way.

**Confidence.** CONFIRMED.

**What is needed.** "at or below the number of strokes before the payload".

### M-8 (Minor) - D18's compatibility claim is one-directional

**Where.** Cut D18 ("every config that loads today still loads, because a name without `'+'` takes the old path
(D7)"), D7's table, `src/config/loader.rs:681-684`, `src/config/parsing.rs:23-32`.

**Problem.** `PressKey("Shift+A")` is a load error today (`PressKey: unknown key "Shift+A"`); after the lane it
loads as `PressCombo([VK_SHIFT, VK_A])`. The cut documents the new accepted form but not that a config which
used to be rejected now loads.

**Consequence.** A config the owner left in place after a load error starts producing output after the update,
possibly not as intended. No config that loads today changes meaning.

**Confidence.** CONFIRMED.

**What is needed.** One CHANGELOG line under Changed.

### M-9 (Minor) - anchor drift in D3, D4, D4a, D5, D6, D9, D11, D15, D17 (same class as M-4)

- D11: "the SAFETY comment at `:415-425`" - it is `src/hook/keyboard_hook_callback.rs:407-409`; `:415` is the
  `decide_event` call. (The spec's own `:425-430` is wrong too.)
- D4 and D4a: "the adapter's injected branch (`src/hook/keyboard_hook_callback.rs:245-250`)" - the branch is
  `:251-254`; `:245-250` is `decide_event`'s signature. `track_injected` is `:292-301`, not `:292-310`.
- D3: `send_counted` `src/platform/input.rs:335-362` - the fn is `:335-360`.
- D6: `a_hold_timer_never_masks` `src/engine/scenarios.rs:6358` - the fn is at `:6360` (section 1 has it right).
- D9: the `Desk` test impl `src/core/executor/paste.rs:186-202` - it is `:184-205`.
- D2 and D15: `repeats_by_default` `src/core/windows_actions.rs:303-320` - the fn is `:303-325`.
- D2: "a reload resets the engine, `src/hook/main_thread.rs:346-352`" - `reset_engine` is `:348-357`, called
  from `reload` at `:344`.
- D17: `with_main` `src/hook/main_thread.rs:295-316` - the fn is `:295-309`.

**Consequence.** None; every symbol is unambiguous.

**Confidence.** CONFIRMED.

**What is needed.** Tighten the ranges.

---

## Anchors checked (section B)

**`src/platform/input.rs`:** `BATCH_CAPACITY` `:20` (= 16), `Stroke` `:25-28`, `Batch` `:44-51`, `input_of`
`:241-282` writing `injected_sentinel()` at `:278`, `fill_records` `:285`, `records_prefix` `:294`,
`build_records` `:310`, `call_send_input` `:317-330`, `send_counted` `:335-360`, `send_strokes` `:364-382`,
`combo_events` `:458-472`, `unreleased_keys` `:478-493`, `prefix_of` `:612`, the injection scan `:641-700`,
the import pin `:705-733`, `a_stroke_and_a_batch_stay_small` `:737-749`,
`a_record_and_its_buffer_have_the_size_the_build_assumes` `:753-760`, the scan-code table's documented list
`:777-794`. All as cited except the ranges in M-9.

**`src/core/constants.rs`:** `injected_sentinel` `:15-28`, `is_injected_event` `:30-32`, `MENU_MASK_VK` `:48`.
As cited.

**`src/hook/keyboard_hook_callback.rs`:** the re-entry doc `:99-122` (Windows applies an event only after its
hook calls return, `:117-118`), `key_event` `:227-235`, `decide_event` `:245-284` with the injected branch
`:251-254` and the borrow `:266-277`, `track_injected` `:292-301`, `carry_out` `:313` with the destructure
without `..` at `:318-323`, the mask loop `:334-336`, `fast.strokes()` `:341`, `fast.run()` `:357`,
`hook.submit` `:369`, the SAFETY comment `:407-409`, the `decide_event` call `:415`, the injected test
helper `:957-974`. As cited except M-9.

**`src/core/windows_actions.rs`:** `BindAction` `:16-60`, `Debug` `:62`, `PartialEq` `:135-165`,
`FastAction` `:175-188`, `strokes` `:194-204`, `run` `:214-235` (the exhaustive match `:218-234`),
`as_fast` `:257-280`, `to_system_function` `:282-289` (`_ => None` at `:287`),
`get_system_combination` `:293-296`, `repeats_by_default` `:303-325`, `Display` `:369-395`, the
`strokes` test `:424`. As cited except M-5 and M-9.

**`src/data/sequence.rs`:** `run_step` `:115-132` with the `Media` step at `:130`, `type_text` `:144-152`,
`press_key` `:156-160`, `press_combo` `:168-180`, `release_unreleased` `:187-196`, `send_or_warn`
`:201-205`. As cited.

**`src/core/executor/mod.rs`:** `Runner` `:131-140`, `Win32Runner` `:144`, `action` `:147-173` with the
`Text` arm at `:154`, `step` `:175-177`, `paste` `:179-184`. As cited except M-5.

**`src/core/executor/paste.rs`:** `Desk` `:25-39`, `#[cfg(not(test))] mod win32` `:70-71`,
`SIDED_MODIFIERS` `:91-100`, `modifier_down` `:32`/ `:156-164`/ `:194-196`, `press` `:35`/ `:166-168`/
`:198-200`, `release_after` `:38`/ `:170-172`/ `:202-204`, `MODIFIER_POLL` `:210`, `MODIFIER_LIMIT`
`:212`, `Attempt::modifiers_since` `:262` initialised at `:276`, the wait `:549-557` with the warn at
`:553`, the post-clipboard check `:671`, the `press` call `:678`, the short-batch branch `:685`, the
enumeration row `:1099-1100`. As cited except M-4 (c) and M-9.

**`src/core/executor/testing.rs`:** `DeskState.modifiers` `:218`, `FakeDesk` `:233`, `with_modifiers` `:274`,
`hold_modifiers` `:292`, `modifier_down` `:390`, `press` `:396`, `release_after` `:410`,
`unreleased_keys` at `:415`, uses at `:453` and `:505`. As cited; `:469-470` not read.

**`src/core/executor/runs.rs`:** `:166` (`ctx.runner.action(&action)`) and `:392`
(`ctx.runner.step(step, target)`) are the trait call sites, so the touch set's "not changed" claim holds.

**`src/engine/testing.rs`:** `FakeEnv` `:122`, `Step` `:186`, `Scenario` `:204`, `check_nothing_stuck`
`:330`, `check_mask_rule` `:347`, `advance_ms` `:680` with `assert!(!decision.mask, "a timer has no event to
mask")` at `:693`, `expect_masked` `:763`, `expect_fired` `:775`, `expect_total_fired` `:795`,
`daemon_injects_down` `:910`, `daemon_injects_up` `:917`, `daemon_injects` `:922`, `key_event_of` `:950`,
`check_mask_of` `:1023`, `push_step` `:1087`, `fail_if_stuck` `:1124`, `fail` `:1194`. All as cited.

**`src/engine/scenarios.rs`:** `a_waiting_tap_of_a_passing_ctrl_shift_double_tap_fires_with_ctrl_down_in_windows`
`:5421` with `expect_down_in_windows("LCtrl")` at `:5448`,
`swallowed_repeats_and_key_up_while_win_is_held_are_masked` `:6118`, `a_hold_timer_never_masks` `:6360`.

**`src/bench.rs`:** the row list `:20-30` (R1 `:22-24`, R2 `:25-26`, R3 `:27`), R17a and R18 `:93-99`,
`r12m_key_down_with_injected_modifiers` `:772`, `r17a_async_key_state` `:815`, `r21_build_records`
`:830-844`, `r22_carry_out` `:862-879` with the `Decision` literal at `:865-869`. As cited.

**`src/config/loader.rs`:** `raw_action_to_bind_action` `:674-...` with the `PressKey` arm `:681-684` and its
error text at `:682`. **`src/config/parsing.rs`:** `parse_combo` `:15`, `parse_key_list` `:23-32` (its doc
`:19-22` says `"Win"` is the left Win key and `"Shift"` the generic code), `parse_segments` `:35`, the
empty-segment error `:45`, the unknown-key error `:48`. **`src/config/schema.rs`:** `PressKey(String)` `:184`
with its doc at `:183`. **`src/logging/counters.rs`:** `MenuMaskShort` `:29`, `KeyPressShort` `:31`.
**`src/logging/mod.rs`:** `the_functions_on_the_hook_path_log_nothing` `:375` with `src/platform/input.rs`
listed at `:383`. **`src/hook/main_thread.rs`:** `with_main` `:295-309`, `reload` `:342-345`,
`reset_engine` `:348-357`, `drain` `:836-858` with `carry_out` at `:850` and `resync_if_due` at `:857`.
**`src/engine/properties.rs`:** the `.fired` reads at `:646`, `:694`, `:720`, `:730`, `:844`, `:846`,
`:850`. All as cited except M-9.

**`src/scan.rs`:** `code_lines` `:118-213` and `production_lines` `:296-302` read code and drop comments
and the tests module, which is what makes I-4 (b) hold.

---

## C. Findings (docs and book, acceptance, bench, commit plan, owner decisions)

### I-6 (Important) - section 9's table omits the four `actions.md` lines that state the old behaviour, so the published config reference would contradict the shipped daemon on the lane's headline feature

**Where.** Cut section 9, rows `book/src/config/actions.md:165` (13.5 `PressKey`), `:176`, `:177` and
`:462` (14.7 `Combo`), `:469-474`, `:485`; C16 and C18.

**Problem.** The table cites the section anchors and the bullets that gain a sentence, but not the lines that
state what the lane changes:

- `book/src/config/actions.md:173` - "The argument is **one** key name, following the rules of [§6]". Q2 makes
  it a key name or a combination.
- `book/src/config/actions.md:174` - "Combinations are not accepted: `PressKey("Ctrl+C")` →
  `PressKey: unknown key "Ctrl+C"`. A combination is sent like this: `Sequence([Combo("Ctrl+C")])`." After
  C16 that error text no longer exists for `PressKey`.
- `book/src/config/actions.md:175` - "One `SendInput` call with two events: the press and the release of the
  VK". After D3 the call carries the release and restore records as well.
- `book/src/config/actions.md:487` - "Held modifiers that are not in the combination are added to it: with
  Shift held, `Combo("Ctrl+S")` turns into Ctrl+Shift+S". That is KS-19's symptom stated as the rule; C18
  makes `Combo` release every held modifier first.

The rows do cite `:485` (the KS-19 warning, which becomes a fixed note) and `:469-474` (the press order), so
the surrounding text is handled; these four lines are not.

**Consequence (concrete).** After the lane the owner reads, on the published page for `PressKey`, that
`PressKey("Ctrl+C")` is a load error while the daemon accepts it and sends Ctrl+C; and on the page for the
`Combo` step, that `Combo("Ctrl+S")` with Shift held sends Ctrl+Shift+S while the daemon now sends Ctrl+S.
`book/src/config/errors.md` rule 11 is updated in the same lane with the two new `PressKey` texts (section 9's
row `:165`), so two pages of the same book disagree with each other as well as with the binary. CLAUDE.md
requires the matching `book/src/config/*.md` page in the lane that alters config semantics.

**Confidence.** CONFIRMED (all four lines read at `a3eea5a`; the table's rows read).

**Breaks.** CLAUDE.md "Docs and the book", checklist item 19, section 9's own claim that it lists "every change
visible in the config or to users".

**What is needed.** Add the four lines to the two rows with the commit that carries each (C16 for 13.5, C18 for
14.7), and say what each line becomes.

### I-7 (Important) - C3 adds the eight acceptance scenarios, but the harness API they read arrives in C7, so the lane's central red cannot appear where the cut puts it

**Where.** Cut C3 (`cut.md:942-957`), C7 (`cut.md:997-1005`), section 7 row 1 (`cut.md:1217`), D12
(`cut.md:725-729`), `src/engine/testing.rs:186-201` (`Step`), `:1087-1093` (`push_step`),
`:950-1002` (`key_event_of`), `:1194` (`fail`).

**Problem.** Section 7 row 1 pins the held and release sets for eight named cases to "eight scenarios reading
`decision.held.codes()` and `fired.release.codes()` through `expect_held`", and C3 "adds the acceptance
scenarios of section 7, rows 1 to 6, each reading `decision.held.codes()` and `fired.release.codes()`". At C3
the harness records neither value: `Step` (`src/engine/testing.rs:186-201`) has `fired: Vec<BindAction>` and
no `held` field, and C3 keeps it that way ("`push_step` mapping `Fired` to its action"). `Step.fired:
Vec<Fired>`, `Step.held` and `expect_held(&[VIRTUAL_KEY])` are added by C7, three commits after the
implementation commits C4, C5 and C6.

A scenario can only assert through the step the harness recorded - `key_event_of`
(`src/engine/testing.rs:950-1002`) hands `fire` to `push_step` and keeps no decision - so at C3 no scenario
can read either set. C3's predicted red is also in the wrong shape for a harness scenario: `fail`
(`src/engine/testing.rs:1194`) panics with `scenario: {message}` plus the transcript, while C3 predicts a bare
`assertion \`left == right\` failed: the held set of an Alt+J key-down with LAlt down in Windows` with
`left:` / `right:` lines. That is the shape of a plain `assert_eq!` on a `Decision` a test built itself,
which is not what section 7 row 1 describes and not what CLAUDE.md principle 9 asks for ("Decision logic is
pinned by scenario tests in `engine::scenarios`").

**Consequence (concrete).** Either C3 does not compile - it adds scenarios that read `Step.held` and a
`Fired::release` that do not exist yet - which breaks the convention checklist item 18 states for a `Tests:`
commit ("leaves the tree compiling, with only its own new failures"); or the eight scenarios move to C7, which
lands after C4, C5 and C6, so the lane's central acceptance line has no red before the code it pins. The
developer meets this at C3, with a red that is neither of the two shapes the cut predicts.

**Confidence.** CONFIRMED (`Step`'s fields, `push_step`'s signature, `key_event_of`'s tail and the C3/C7
text read).

**Breaks.** Checklist items 15 (red-first with an exact predicted red), 18 (a `Tests:` commit compiles) and 20;
CLAUDE.md principle 9.

**What is needed.** One place where the eight scenarios can read `held` and each `Fired::release`: say whether
`Step.held`, `Step.fired: Vec<Fired>` and the assertion move into C3 (and C7 keeps only the isolation check
and the two wrap steps), or whether the scenarios move to C7 and C4-C6 are ordered after them - and give the red
in the shape that commit's harness produces.

### I-8 (Important) - the release set has no assertion of its own, and `check_output_isolation` cannot stand in for one because its expectation is derived from `Fired::release`

**Where.** Cut D12's `check_output_isolation` (`cut.md:736-739`) and its Rejected bullet (`cut.md:752-754`),
section 7 row 1 (`cut.md:1217`), C7 (`cut.md:1000`), the touch-set row for `src/engine/testing.rs`
(`cut.md:894`).

**Problem.** Acceptance row 1 requires the held **and release** set for eight named cases. The only assertion the
cut names is `expect_held(&[VIRTUAL_KEY])` (C7), which takes one slice; there is no `expect_release` or
`expect_released` in D12, in C7 or in the touch set, and a step may fire several actions with different release
sets (C5's `carry_out_sends_each_wrapped_action_in_its_own_batch`). D12 also rejects the obvious substitute:
"Asserting on `Fired::release` instead of on the modelled OS: that tests the intention, not the outcome."

The isolation check does not close the gap, because clause (a) is written in terms of the value under test: "at
each payload key-down no sided modifier is down that the payload does not press itself **and that
`Fired::release` did not keep**". The check reads the modelled OS for the actual state and `Fired::release` for
the expectation, so it verifies that the batch did what `Fired::release` said - not that `Fired::release` is
Q1 (b)'s set. An over-release is invisible to it: the batch releases the extra modifier, the payload key-down
sees it up, and clause (b) sees it restored.

**Consequence (concrete).** `Alt+J -> PressKey("Left")` with `allow_extra_modifiers: true` and Shift held. Q1
(b) says the output releases only the trigger's own modifiers, so `release` = {LAlt} and Shift stays. If
`intersection`/`of_keys` (C4) returned `held` instead of `own ∩ held`, `release` = {LAlt, LShift}: the batch
is `LShift up, LAlt up, Left, LAlt down, LShift down`, the isolation check passes both clauses, and the whole
suite is green while the owner's rule "extras that `allow_extra_modifiers` let in stay" is broken and Shift is
dropped around every output. The acceptance line that names this case ("`allow_extra_modifiers` with Shift held
keeping Shift") is pinned only through `expect_held`, which asserts the held set and not the release set.

**Confidence.** CONFIRMED for the absence of a release assertion and for clause (a)'s wording; CONFIRMED that an
over-release satisfies both clauses as written (the forbidden set is `SIDED` minus what `Fired::release` kept,
and the batch releases exactly what `Fired::release` names).

**Breaks.** Owner decision Q1 (b) as the lane verifies it, spec acceptance line 1, checklist item 20, and the
lane-4 note "a pin checks values, not tokens" that D12 itself cites.

**What is needed.** An assertion on the release set itself for the eight named cases, independent of the
isolation check, and clause (a) of `check_output_isolation` stated in terms of the payload and the modelled OS
rather than in terms of `Fired::release`.

### M-10 (Minor) - C11's predicted red needs an expectation change its prose does not name, and lists two failures for one test

**Where.** Cut C11 (`cut.md:1043-1057`), `src/engine/scenarios.rs:6118-6140`, `src/engine/testing.rs:1182-1191`
(`expect_mask`), `:1194` (`fail`).

**Problem.** The prose says C11 "turns its `up("Q")` expectation into `expect_unmasked()`". The predicted red
also lists `scenario: repeat Q at +500 ms: expected no menu mask, got one`, which requires changing the
`repeat("Q").expect_masked()` at `src/engine/scenarios.rs:6131-6133` - a step the prose does not mention. Both
steps follow `advance_ms(500)` (`src/engine/scenarios.rs:6130`), so both labels are at +500 ms, as predicted,
and both messages are `expect_mask`'s (`src/engine/testing.rs:1186-1188`). The two `scenario:` lines cannot
both come from that test: `fail` (`src/engine/testing.rs:1194`) returns `!` and panics on the first failure,
so one test yields one line, and the cut does not say which test produces the second.

**Consequence.** A developer who follows the prose gets one red line (`up Q at +500 ms`), not the two the cut
predicts; checklist item 15's "exact predicted red" does not match, and the repeat step's new expectation is
left to be inferred.

**Confidence.** CONFIRMED (the scenario, `expect_mask`'s messages and `fail` read).

**Breaks.** Checklist item 15; nothing else.

**What is needed.** Name both expectation changes, or drop the `repeat` line, and say which test produces which
line.

### M-11 (Minor) - wrong, loose and undescribed anchors in D1, D5, D12, section 8 and section 9

- D1 and section 8: "R3 times the F13 `DoNothing` `Hold` (`src/bench.rs:585-620`)" - `:585-605` is
  `r2_gestures` (R2); R3 is `r3_timers` at `src/bench.rs:609`.
- Section 9: `book/src/config/actions.md:427`, `:436` for "the `Text` step's one-`SendInput` bullet" - the
  bullet is `:431`; `:427` is blank and `:436` is the "programs that do not handle `VK_PACKET`" bullet.
- Section 9: `book/src/config/actions.md:448` for "the `Paste` step's 'waits for a released modifier'
  wording" - the wording is `:454`; `:448` is the RON example.
- Section 9: `book/src/audit.md:379` for "KS-12's 'Not covered' sentence and KS-19's status line" - `:379` is
  KS-12's status line and does carry the "Not covered:" sentence, but KS-19's status line is
  `book/src/audit.md:484` and its summary row is `:42`; neither is cited.
- Section 9: `book/src/roadmap.md:999-1003` holds five Follow-ups rows and the text names four; the fifth,
  `:1003` ("The menu mask key is sent with scan code 0 and no extended flag", candidate 3.1), is neither named
  nor given a commit.
- Section 9: `book/src/config/triggers-conditions.md:112-113` - the note's text is `:112` with its
  `> [!NOTE]` marker at `:111`; `:113` is blank.
- Section 9: `book/src/architecture.md:24`, `:26`, `:30` - the row's description covers `constants.rs` and
  `input.rs`; what changes in the `engine` row at `:26` is not said.
- D12: `key_event_of` (`src/engine/testing.rs:950-1010`) - the fn runs past `:1015`.
- D5: `mask_if_swallowed_under_alt_or_win` (`src/engine/mod.rs:1059-1065`) - the fn is `:1059-1063`.

**Consequence.** Two of these point at lines that must not be edited (`:436` is a real bullet about
`VK_PACKET`, `:448` a code block), and the KS-19 status line - the one audit update CLAUDE.md asks for - has
no anchor at all.

**Confidence.** CONFIRMED (every line read).

**Breaks.** nothing; the cost is developer rounds, and one audit status line that may be missed.

**What is needed.** Correct the anchors, say what changes at `architecture.md:26`, and name the fifth roadmap row
or narrow the range.

### M-12 (Minor) - the "mask before the actions" follow-up is marked closed without a test that pins the order

**Where.** Cut section 9's row `book/src/roadmap.md:999-1003` ("the mask-before-actions row are closed", commits
C6, C12, C14), C1, C2, C5, C6; `book/src/roadmap.md:1002`.

**Problem.** The row reads "No test pins that the mask is sent before the actions of the same decision; that
needs a test seam for actions". The lane adds the seam (`input::recorded()` in C5, the modelled OS in C8) but
names no test that pins the order: C1/C2's unit pins the order inside `wrap_into` (E8, release, payload,
restore, E8), and C5's `carry_out_sends_each_wrapped_action_in_its_own_batch` pins the batch count. Whether the
decision's mask precedes the first wrapped batch is pinned by nothing the cut names - and I-5 shows that the
shape itself (one batch of 8, or 2 + 8) is still open.

**Consequence.** The roadmap row is closed on paper with no pin; a later change that sends the mask after the
payload would open the Start menu with every test green.

**Confidence.** CONFIRMED for the absence of a named order test.

**Breaks.** The roadmap's Follow-ups row at `book/src/roadmap.md:1002`, which the lane declares closed.

**What is needed.** Name the test that pins the mask before the actions in the per-action shape, or leave the
row open.

---

## Anchors checked (section C)

**Docs.** `book/src/config/actions.md:158-190` (13.5: the heading at `:165`, the four lines of I-6 at `:173`,
`:174`, `:175`, and `:176`, `:177`, `:178` as cited), `:420-492` (14.4 at `:424`, the blank `:427`, the
one-`SendInput` bullet `:431`, the `VK_PACKET` bullet `:436`; 14.5 at `:444`, the RON block `:448`, `:452`,
`:453`, the "for a released modifier" wording `:454`; 14.6 at `:457` and `:460`; 14.7 at `:462`, `:465`,
`:467`, the press order `:469-474`, the examples `:478-482`, the KS-19 warning `:485`, the held-modifiers line
`:487`), `book/src/audit.md:35-50` (KS-12's row `:35`, KS-19's row `:42` "Open: item 3.1"), `:368-388`
(KS-12's status line at `:379` with its "Not covered:" sentence), `:470-500` (KS-19's section from `:480`, its
status line at `:484`), `book/src/config/triggers-conditions.md:105-120` (the note at `:111-112`, and `:125`,
`:141` as cited), `book/src/roadmap.md:994-1009` (the five rows `:999` to `:1003`).

**Harness, bench and input.** `src/engine/testing.rs:178-201` (`Step`'s seven fields, no `held`), `:405-438`
(`down`, `repeat`, `up`), `:684-713` (`advance_ms`, the mask assert at `:693`, the label at `:708`),
`:936-1015` (`key_event` at `:938`, `key_event_of` at `:950`, the label at `:990`, `push_step` at `:1002`),
`:1016-1054` (`check_mask_of`, `check_repeat_fire`, `check_press`), `:1156-1191` (`expect_suppression`,
`expect_mask`), `src/engine/scenarios.rs:5421` with `:5448`, `:6110-6165`, `src/engine/modifiers.rs:28-69`
(`ALL` is eleven codes, `SIDED` `:41-50`, `MENU` `:54`, `of` `:61`) and `:128` (`codes`),
`src/platform/input.rs:330-366` (`send_counted`'s short check at `:350`, `send_strokes` at `:364`),
`src/logging/counters.rs:16-39` (`MenuMaskShort` `:29`, `KeyPressShort` `:31`), `src/logging/mod.rs:368-391`
(`:375`, `:383`), `src/bench.rs:16-35`, `:88-105`, `:583-622`, `:766-781`, `:826-879`.

**Cut.** D1 (`cut.md:73-130`), D5 (`355-414`), D10 (`644-676`), D12 (`722-761`), D16 (`813-827`), the commit
headers C1 to C25 (`904-1209`), section 7 (`1211-1232`), section 8 (`1234-1285`), section 9 (`1286-1338`),
section 10 (`1340-1358`), section 11 (`1360-1387`), section 12 (`1388-1398`), section 13 (`1400-1427`).

Wrong in this section: 5 (M-11's first five bullets). Loose or undescribed: 4 (the rest).

---

## What was verified sound

- **The hook path (D16).** `held` is computed from the engine's own records with no OS read (D1's "Why" and
  "Cost"), the mask window is one `bool` read and write (D5), the wrap marker is a constant derived from the
  sentinel (D4), and the repair runs only after a short count that `send_counted` already detects
  (`src/platform/input.rs:350`). "No allocation, no lock, no `log::`, no Win32 call, no timer and no wake-up"
  holds as written, and the scan anchors are right: `src/logging/mod.rs:375` is
  `the_functions_on_the_hook_path_log_nothing` and `:383` is its `src/platform/input.rs` entry.
- **R1, R2 and R3.** D1 fills `held` only when a fired action wraps, which none of the three rows does, so the
  only added work on their paths is D5's one branch; the gate "must not move, within the bench's 0.1 us quantum"
  is stated and justified.
- **The new bench rows' internal consistency.** `(Left, {LAlt})` with the mask is 8 strokes, which matches
  R21m's "eight `input_of` writes" and C1/C2's unit; R22h's `release: EMPTY` with `mask: true` still writes
  the leading pair (D3), so "the batch is R22's four records" is right; R22m's gate inherits I-5's open shape and
  nothing else.
- **The predicted reds' formats.** The step label is `"{what} {key}{generic} at {clock}{later}"`
  (`src/engine/testing.rs:990`) and `advance_ms`'s is `"advance {ms} ms to {clock}"` (`:708`), so
  `down J at +0 ms`, `up Q at +500 ms` and `advance 250 ms to +250 ms` are the real labels. `expect_mask`'s
  three messages (`src/engine/testing.rs:1186-1188`) match C11's and C13's lines exactly, including "not a key
  event, nothing to mask" for a step that is not a key event. The `windows` newtype prints `VIRTUAL_KEY(164)`,
  `VIRTUAL_KEY(162)` and `VIRTUAL_KEY(27)` as the cut predicts, and C15's two strings are the loader's real
  error texts.
- **C13's predicted red is self-consistent.** Before C14 the Hold timer asks for no mask, so `advance_ms`
  leaves `masked: None` (C13 records `Some(true)` only when a timer decision asks), and `expect_masked()`
  reports "not a key event, nothing to mask" - the second line of C13's red, from the second scenario.
- **C19's and C20's sender tests** use the `force_sent` seam that exists (`src/platform/input.rs:589`, `:594`,
  used at `:321`).
- **The commit list.** C1 to C25 are all present, in order, each with its touch set; the docs rows that change
  meaning are assigned to C6, C14, C16, C18, C22 and C24, which matches checklist item 19.
- **Owner decisions.** Q1 (b) is implemented as `own ∩ held` with the extras kept (D2) and named in acceptance
  row 1 - subject to I-8, which is about its pin, not its rule. Q2's combination form keeps
  `repeats_by_default => true` like `PressKey` (checklist item 5). Q3's `Tap` and `Hold` cases are pinned by
  C13 and C14, and the `DoubleTap`'s first tap stays a real lone tap. Q9's Breaking change is carried in C24
  with its CHANGELOG and README rows. No owner decision is reopened.
- **Q-A to Q-E.** Q-A's reading is right: the waiting-Tap scenario is at `src/engine/scenarios.rs:5421` and its
  `expect_down_in_windows("LCtrl")` at `:5448` survives, because the batch releases LCtrl, sends Escape and
  restores LCtrl before the step ends. Q-B's 8-key cap is what `BATCH_CAPACITY = 40` pays for and FU-H3 ties the
  two. Q-C's ruling follows D5. Q-D's H-internal gates are forced: the new rows call `wrap_into`, which P does
  not have. Q-E leaves CLAUDE.md to the orchestrator, as CLAUDE.md asks. None of the five rulings is unsound.
- **The doc anchors that are right.** `CHANGELOG.md:12`, `:14`, `:365`, `:656`, `:832` (the whole file above
  `## [0.1.0]` at `:1302` is `[Unreleased]`), all seven `known-issues.md` rows (30 at `:74`, 35 at `:79`, 66
  at `:134`, 68 at `:136`, 75 at `:143`, 98 at `:166`), `roadmap.md:405`, `:423`, `:425`, `:703`,
  `:709-719`, `:872`, `:1045`, `keys.md:186-187`, `:216`, `:229`, `triggers-conditions.md:125`, `:141`,
  `errors.md:165`, `:272`, `architecture.md:24`, `:30`, `:236`, `:251`, `default_config.ron:261-262` and
  every README row.

## What could not be verified

- **Whether a missed key-up can reach `on_timer` with a stale `active` flag** (I-2's trigger frequency): the
  tree does not say which `ResetReason`s run on a session switch or a hook timeout. The check that settles it:
  for each `ResetReason` and for the no-reset case, whether `active` can be true while the OS says up at the
  moment `on_timer` runs.
- **Whether `check_mask_rule`'s oracle and D6's rule agree under a generic `VK_MENU` injector** (M-3's
  consequence): I read the sets, not the oracle's use.
- **The real frequency of every residual** (risks 1 to 7): each is declared with a manual check, and no agent
  can run one.
- **Whether `wrap_into`'s stroke order matches Windows' insertion order** for a 40-record batch: only M1, M2,
  M6 and M8 on the owner's machine can show it.
- **The bench numbers themselves**: no build and no bench was run, as the brief requires. The gates are checked
  for internal consistency only.
- **The 13.11 row's step numbers** (section 9's `book/src/config/actions.md:292`, `:318`, `:323`, `:324`,
  `:332`, `:353`): I read those ranges but did not check each cited step number against the row's description.
- **`src/core/executor/testing.rs:469-470`** (noted in section B): not read.

---

## Findings table

One line each; the prose above carries the consequence, the confidence and the breaks.

| ID | Sev | Where in the cut | What is wrong | Evidence | What would close it |
|---|---|---|---|---|---|
| I-1 | Important | D10, C19, C20, risk 4 | the repair rule has two readings; the strict one sends the key-up of a restore key-down | `cut.md:652-655`, `:1139-1141` | one reading, plus the case only that reading produces |
| I-2 | Important | D4 residual (b), D1, D4a | a missed key-up plus a timer decision leaves the modifier down for good | `src/engine/keys.rs:214-216`, `:127-143`; `src/engine/mod.rs:590-602`, `:1044-1050` | the guard and `held` ask the same question on the timer path, or an enumerated proof |
| I-3 | Important | D1 (the T2 own-key adjustment) | no auto-repeat case: a passing modifier's repeats fire wrapped output with it down | `src/engine/mod.rs:558`, `:796`, `:964-992`; `src/data/binding.rs:183-188` | the adjustment per event kind, and the scenario that pins the repeat |
| I-4 | Important | D3, D4, D9, C2, C22, the touch set | three tests break in commits declared green: the 640-byte pin, the sentinel count of 2, a dead const | `src/platform/input.rs:753-760`, `:641-700`; `src/core/constants.rs:15-31`; `src/core/executor/paste.rs:91-100`, `:157` | all three named with their new values |
| I-5 | Important | D3, C5, C6, R22m | one `SendInput` of 8 strokes or two of 2 + 8 is undecided | `src/hook/keyboard_hook_callback.rs:331-351` | one sentence fixing the shape, and the counts C5 asserts |
| I-6 | Important | section 9's rows for 13.5 and 14.7, C16, C18 | four `actions.md` lines that state the old behaviour are not in the table | `book/src/config/actions.md:173`, `:174`, `:175`, `:487` | the four lines, their commits and their new text |
| I-7 | Important | C3, C7, section 7 row 1, D12 | the eight acceptance scenarios are added before the harness API they read | `src/engine/testing.rs:186-201`, `:1087-1093`, `:950-1002` | one place where they can read `held` and `Fired::release`, and that commit's red |
| I-8 | Important | D12, section 7 row 1, C7, the touch set | the release set has no assertion, and the isolation check derives its expectation from `Fired::release` | `cut.md:736-739`, `:752-754`, `:894`, `:1000` | an assertion on the release set itself; clause (a) in terms of the payload and the modelled OS |
| M-1 | Minor | section 1, D5 | the mask function's call sites are cited as `:1044` and `:1077` | `src/engine/mod.rs:1001`, `:1051` | the two right line numbers |
| M-2 | Minor | D2 | "four" fire sites, five listed | `src/engine/gestures.rs:201`, `:208`, `:363`, `:407`, `:435` | say five |
| M-3 | Minor | D1, D5, D12 | `MENU` is five codes with the generic Alt; `held` is eight | `src/engine/modifiers.rs:41-54` | one sentence on which predicate the oracle models |
| M-4 | Minor | D1, D4, D4a, D11 | four loose ranges in `keys.rs` | `src/engine/keys.rs:74-86`, `:127-143`, `:150-159`, `:291-296` | tighten the ranges |
| M-5 | Minor | D7 | two exhaustive matches need a new arm and are not listed | `src/core/windows_actions.rs:218-234`; `src/core/executor/mod.rs:150-172` | both matches, and what `FastAction::PressCombo` does in `run` |
| M-6 | Minor | D11, C23 | the adapter's `scanCode` copy has no test, so Q9 could be a no-op | `src/hook/keyboard_hook_callback.rs:227-235`, `:415` | a unit test on `key_event` or `decide_event` with `scanCode: 0x21D` |
| M-7 | Minor | D9 | the "nothing was pasted" boundary omits the leading mask pair | `src/core/executor/paste.rs:684-695` | "at or below the number of strokes before the payload" |
| M-8 | Minor | D18, D7 | the compatibility claim is one-directional | `src/config/loader.rs:681-684` | one CHANGELOG line under Changed |
| M-9 | Minor | D2, D3, D4, D4a, D5, D6, D9, D11, D15, D17 | four wrong anchors and five loose ranges | listed in the finding | tighten the ranges |
| M-10 | Minor | C11 | the predicted red needs an expectation change the prose omits, and lists two lines for one test | `src/engine/scenarios.rs:6130-6136`; `src/engine/testing.rs:1186-1188`, `:1194` | name both changes; say which test produces which line |
| M-11 | Minor | D1, D5, D12, sections 8 and 9 | five wrong anchors, three loose ranges, one undescribed row change | listed in the finding | correct them; say what changes at `architecture.md:26` |
| M-12 | Minor | section 9, C1, C2, C5, C6 | the mask-before-actions follow-up is closed without a pin | `book/src/roadmap.md:1002` | name the order test, or leave the row open |

## Counts and verdict

**Critical 0 / Important 8 / Minor 12.**

**Verdict: CHANGES_REQUESTED.** Eight Important findings are open: the repair rule (I-1), the restore path's
stale record (I-2), the auto-repeat case of the own-key adjustment (I-3), three gate breaks in commits declared
green (I-4), the undecided batch shape (I-5), the four `actions.md` lines the docs table omits (I-6), the
acceptance scenarios added before the harness API they read (I-7), and the release set with no assertion of its
own (I-8). No Critical finding: nothing here breaks the owner's desktop as it stands, because no code exists
yet.

Anchors read and compared: about 260 (section A 55, section B 120, section C 87). Wrong: 11 (M-1's 2, M-9's 4,
M-11's 5). Loose ranges: 13 (M-4's 4, M-9's 5, M-11's 4). Miscounted: 1 (M-2). Doc lines the table should cite
and does not: 4 (I-6).

The report ends here.

