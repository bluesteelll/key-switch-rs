# Cut: p3-3.1-held-modifiers - Output without the user's modifiers (roadmap item 3.1, part 2 of 2; KS-19)

## Verdict

CUT READY

**Revision 2:** the verdict is unchanged; the twenty findings of `critique.md` are answered in section `Revision 2`, which also re-runs the readiness checklist.

**Revision 3:** the verdict is unchanged; the rulings of `rulings_r2.md` (N-1 to N-8 and the three unverified items) are answered in section `Revision 3`, which also re-justifies the checklist's items 15 and 19.

Facts this cut was written on: `<repo>` = `C:\projects\switch-rs`, HEAD `a3eea5a` (master, clean, pushed;
lane 4 merged as `4f90245`, follow-up `a3eea5a`). Every `path:line` below was read at `a3eea5a`.
Branch: `fix/held-modifiers`, cut from `master`. Nothing in the repository was changed by this cut.

Owner answers that bind the lane (`docs/HANDOFF.md:183`, `:189-190`; `<orch>/OWNER-DECISIONS.md`): Q1 = (b),
Q2 = yes, Q3 = yes, Q9 = yes (Breaking). The uiAccess baseline (`docs/HANDOFF.md:186`) does not touch this
lane: the engine's work does not change with the daemon's integrity level.

## 1. Spec re-located

**Revision 2 (M-1, M-11):** the mask function's call sites are `src/engine/mod.rs:1001` and `:1051`; see section `Revision 2`, entries M-1 and M-11.

The lane `spec.md` cites an older tree. Current anchors, all verified by reading `a3eea5a`:

| Spec reference | Current `path:line` | Status | Note |
|---|---|---|---|
| `src/engine/mod.rs:391-406` (`Decision`) | `src/engine/mod.rs:405-420` | moved | `suppress`, `fire: Vec<BindAction>` (:410), `timers`, `mask`; the `mask` doc says "Always `false` for a timer" (:417-418) |
| `src/engine/keys.rs:304-309` (`alt_or_win_down_in_windows`) | `src/engine/keys.rs:291-298` | moved | `active[i] && !key_down_swallowed(i)` over `ModifierSet::MENU`; its test `src/engine/keys.rs:682` |
| `src/engine/mod.rs:576-590` (`on_timer`) | `src/engine/mod.rs:590-606` | moved | `TimerSlot::Gesture(vk) => self.gestures.on_timer(vk, token.seq, &mut decision.fire)` (:596) |
| `src/hook/keyboard_hook_callback.rs:308-313` (`carry_out` destructure) | `src/hook/keyboard_hook_callback.rs:313-326` | moved | `carry_out` :313; destructures `Decision` without `..` (:318-323) |
| `src/engine/mod.rs:245` ("a timer never masks") | `src/engine/mod.rs:417-418` | moved | the rule is now the `mask` field's doc; pinned by `src/engine/testing.rs:693` |
| `src/engine/mod.rs:1011-1019` (`mask_if_swallowed_under_alt_or_win`) | `src/engine/mod.rs:1059-1065` | moved | called at the end of `on_key_down` (:1044) and `on_key_up` (:1077) |
| `src/engine/scenarios.rs:4654` (Ctrl+Shift waiting Tap) | `src/engine/scenarios.rs:5421` | moved | `a_waiting_tap_of_a_passing_ctrl_shift_double_tap_fires_with_ctrl_down_in_windows` |
| `src/engine/scenarios.rs:5351` (mask per event) | `src/engine/scenarios.rs:6118` | moved | `swallowed_repeats_and_key_up_while_win_is_held_are_masked` |
| `src/engine/scenarios.rs:5593` (`a_hold_timer_never_masks`) | `src/engine/scenarios.rs:6360` | moved | its Hold is `Win+F13`, so it does not flip; the harness assert does |
| `src/engine/testing.rs:43-44` (the harness assert) | `src/engine/testing.rs:693` | moved | `assert!(!decision.mask, "a timer has no event to mask")` in `advance_ms` |
| `src/engine/testing.rs:829-952` (harness) | `src/engine/testing.rs:122-260`, `:680-720`, `:890-1140` | moved | `FakeEnv` :122, `Step` :186, `Scenario` :204, `check_nothing_stuck` :330, `check_mask_rule` :347, `advance_ms` :680, `daemon_injects` :922, `key_event_of` :950, `check_mask_of` :1023, `push_step` :1087, `fail_if_stuck` :1124 |
| `src/core/executor/mod.rs:126-153` (`Win32Runner`) | `src/core/executor/mod.rs:131-183` | moved | `Runner` :131, `Win32Runner` :144, `action` :147 with the `Text` arm :154, `step` :175, `paste` :179 |
| `src/data/sequence.rs:105-117` (`run_step`) | `src/data/sequence.rs:115-137` | moved | `type_text` :144, `press_key` :156, `press_combo` :168, `release_unreleased` :187, `send_or_warn` :201 |
| `src/core/executor/paste.rs` (`MODIFIER_POLL`, `MODIFIER_LIMIT`) | `src/core/executor/paste.rs:210`, `:212`; the wait `:549-557` | unchanged | `Desk::modifier_down` :32, `Desk::press` :35, `Desk::release_after` :38, the win32 impl `:156-172`, the test `unreachable!` impl `:186-202` |
| `src/config/loader.rs:674-677` (`PressKey`) | `src/config/loader.rs:674-683` | moved | `PressKey: unknown key {:?}` at :682 |
| `src/config/parsing.rs:18-32` | `src/config/parsing.rs:15-48` | moved | `parse_combo` :15, `parse_key_list` :24, `parse_segments` :35, errors :38/:45/:48 |
| `src/config/default_config.ron:243-246` (`Shift+CapsLock`) | `src/config/default_config.ron:261-262` | moved | the template's live binding |
| `book/src/roadmap.md:674-684` @252daef | `book/src/roadmap.md:703` (table row), `:709-719` (the item) | moved | `Why` at :713; "Known issues until Phases 2 and 3" :423, :425; Phase 1 manual check 10 :405; new feature 2's AltGr acceptance :872; Follow-ups rows :999-1003 |
| `book/src/config/known-issues.md:74, :79, :136, :143` | rows 30 :74, 35 :79, 68 :136, 75 :143 | unchanged | 66 at :134, 88 at :156, 98 at :166, 103 at :171 |
| `docs/HANDOFF.md:188` (Q9) | `docs/HANDOFF.md:189-190` | moved | Q1 (b) at :183 |

Book pages the spec cites by section are re-located in section 9 with the exact lines.

## 2. Goal, non-goals, and what depends on this lane

**Goal.** After the lane: a key output the daemon synthesizes no longer combines with the modifiers the user
holds, on every path (hook callback, main-thread drain, action executor). A `PressKey` releases only the
modifiers its own trigger names (owner Q1 (b)); a macro step, the `Text` action and a `Paste` release every
held modifier. `PressKey("Ctrl+S")` is accepted on the fast path (Q2). The menu mask key goes once per Alt or
Win press (item 8) and covers a `Tap` or `Hold` on a passed lone Alt or Win (Q3). AltGr's fake left Ctrl stops
counting as Ctrl for matching (Q9). No key can stay down because of a release or a restore the daemon sent.

**Non-goals.** No new config field; no per-binding opt-out from the release (Q1 (c) was not chosen); no new
thread, hook, timer or dependency; no change to the `Text` newline rules, the scan-code table or the extended-key
rule of lane 4; no raw stroke for new feature 5; `Media` and `ToggleCapsLock` keep today's output (D13); the
`Key`/`Combo` macro steps keep their single-key/list syntax.

**Later items that depend on this one.**
- Roadmap 3.4 (core consolidation) builds on this lane's `Decision` and `carry_out` shape and measures `on_key`
  with a counting allocator: this lane adds no heap on the key path (D16).
- Roadmap 3.5 (hot-path budget) takes this lane's bench rows into its budget; the mask-per-press evidence is the
  count of injected events per held press (section 8).
- New feature 5 (replay buffer) re-injects captured events and needs the raw stroke (FU-I4); the wrap does not
  apply to a replayed event, which goes out as captured.
- New feature 6 (`HoldModifier`) holds a modifier through the same module: under D1 such a modifier counts as
  down in Windows and is therefore released and restored around other output. Feature 6 decides whether that is
  right for its modifier; this lane only makes the rule exist.
- New feature 2 (AltGr) keeps the rest of its row (`book/src/roadmap.md:862`, `:872`): the matching half moves
  here (C23/C24), the new key names stay there.

## 3. Decisions

### D1: where the held set is computed, and what it contains

**Revision 2 (I-2, I-3, M-3, M-4, M-11):** the own-key adjustment is stated per event kind, a timer decision confirms its records with an OS read, and four anchors are tightened; see section `Revision 2`, entries I-2, I-3, M-3, M-4, M-11.

**What.** `Decision` gains `held: ModifierSet` over the eight sided codes, and `KeyState` gains the predicate it
comes from:

```rust
// src/engine/mod.rs
pub struct Decision {
    pub suppress: bool,
    pub fire: Vec<Fired>,          // D2
    pub timers: Vec<TimerRequest>,
    pub mask: bool,
    /// The sided modifiers Windows has down when the actions run. Filled only
    /// when the decision fires an action whose output is wrapped (D2), empty
    /// otherwise, because nothing reads it then.
    pub held: ModifierSet,
}

// src/engine/keys.rs
/// The sided codes Windows has down: held for the engine, and whose latest
/// key-down was not swallowed. Asks the OS nothing.
pub(super) fn sided_down_in_windows(&self) -> ModifierSet

// src/engine/mod.rs
/// Whether Windows has this sided modifier down, from the engine's records.
pub fn holds_in_windows(&self, vk: VIRTUAL_KEY) -> bool
```

`sided_down_in_windows` is `alt_or_win_down_in_windows` (`src/engine/keys.rs:291-298`) generalised from
`ModifierSet::MENU` to `ModifierSet::SIDED` (`src/engine/modifiers.rs:41-50`); `holds_in_windows` is its
single-code form and is what the restore guard asks (D4).

The set is computed in `Engine::on_key` (`src/engine/mod.rs:558`) and `Engine::on_timer` (:590), after the
decision is built, from the engine's own records and with no OS read, with the event's own key adjusted as the
scope's T2 says: a key-down that passes is left out (Windows applies it after the hook returns,
`src/hook/keyboard_hook_callback.rs:94-117`), a key-up that passes is put in (Windows still has the key down).
A swallowed key-down is already out, because `mark_blocked` (`src/engine/keys.rs:237`) makes
`key_down_swallowed` true. A timer decision applies no adjustment.

**Why.** The callback must not read the key state: eight `GetAsyncKeyState` calls would cost about 4.4 us per
key action (bench rows R17a and R18, `src/bench.rs:92-100`) and CLAUDE.md principle 1 forbids new key-state
reads there. The engine's records already answer "Windows has an Alt or Win down" without a call
(`src/engine/keys.rs:291`), and `clear_released_modifiers` (`src/engine/keys.rs:123-143`) keeps those records
honest at every key-down.

**Rejected.**
- Computing `held` on every decision: R2 fires `SwitchLanguage` and R3 times a `DoNothing` Hold
  (`src/bench.rs:585-620`), so both would pay about sixteen flag reads; the spec requires R1, R2 and R3 not to
  move. The set is computed only when a fired action wraps its output (D2), which R1, R2 and R3 never do.
- `GetAsyncKeyState` in the callback (cost and rule above).
- A snapshot taken when the action is queued: it goes stale after a `Delay` on the executor and after any
  physical key event on the hook path.
- Putting the held set on `BindAction`: it is a property of the firing, not of the configured action.

**Cost.** Zero for a decision that fires nothing or fires only unwrapped actions (R1, R2, R3 unchanged). For a
decision that fires a wrapped action: one pass over the eight sided codes (two array reads each), one
`ModifierSet` intersection per fired action. No allocation, no lock, no Win32 call.

**Revision 3 (N-1, item 1):** the timer path's confirm read lands in `C4b`, not in C3, and its residual - a timer that fires before Windows applied a key-down of the same pass can only lose a release - is stated in section `Revision 3`, item 1.

### D2: `Fired`, and which modifiers an output releases (owner Q1 (b))

**Revision 2 (M-2, M-9):** the fire sites in `gestures.rs` are five, and two anchors are corrected; see section `Revision 2`, entries M-2 and M-9.

**What.** `Decision::fire` becomes `Vec<Fired>`:

```rust
// src/engine/mod.rs
/// One action a decision fires, with the sided modifiers its key output
/// releases before it and restores after it.
#[derive(Debug, Clone, PartialEq)]
pub struct Fired {
    pub action: BindAction,
    /// `held` intersected with the modifiers the firing binding's own
    /// trigger names (D2); empty for an action that is not wrapped.
    pub release: ModifierSet,
}
```

The rule, in one place:

- `BindAction::PressKey` and `BindAction::PressCombo` (D7): `release = held ∩ own`.
- Every other action: `release = ModifierSet::EMPTY`. `Media` and `ToggleCapsLock` are not wrapped (D13);
  `Launch`, `OpenUrl`, `Text`, `Paste` and `Sequence` run on the executor, which reads the OS (D8).

`own` is a static property of the binding's trigger: the sided codes its keys can mean. `KeySpec::Key(vk)`
with a sided modifier contributes that one code; a generic `VK_SHIFT`/`VK_CONTROL`/`VK_MENU` and a
`KeySpec::AnySide` (`src/data/key_spec.rs:124-131`) contribute both sides; any other key contributes nothing.
It is computed where the trigger's keys are in scope:

| Fire site | `own` from | Anchor |
|---|---|---|
| `Trigger::Immediate` | `binding.combination()` | `src/engine/mod.rs:884` |
| Gesture group (`Tap`/`Hold`/`DoubleTap`) | `GroupArming::keys` (`src/engine/winner.rs:88-97`), stored in `Press` and `DueHold` | `src/engine/gestures.rs:174`, `:251`, `:374`, `:413` |
| `BindingKind::Chord` | the chord's `keys: &[KeySpec]` | `src/engine/mod.rs:957` |
| `BindingKind::Sequence` | the union over its `steps` | `src/engine/mod.rs:928` |

A gesture group stores only `BindAction` clones today (`src/engine/gestures.rs:72-90`, `:129-136`), so
`Press` and `DueHold` gain `own: ModifierSet`, `Released::fired` becomes `Option<Fired>`
(`src/engine/gestures.rs:138-147`), and the four `fire.push`/`fire.extend` sites in `gestures.rs`
(:201, :208, :363, :407, :435) push `Fired`. Chords and sequences complete inside the call that has their keys,
so they need no stored field.

**Why.** Owner Q1 (b): `PressKey` behaves as an AutoHotkey remap, which releases its trigger's own modifiers and
leaves the others; AutoHotkey documents that `{Blind}` "avoids releasing the modifier keys ... if they started
out in the down position" and that it "is used internally when remapping a key"
(https://www.autohotkey.com/docs/v2/lib/Send.htm). The spec's own acceptance line is "an
`allow_extra_modifiers` binding with Shift held keeps Shift".

**Rejected.**
- One `release` per `Decision`: a decision can fire several actions from different bindings
  (`src/engine/mod.rs:884`, `:928`, `:957`, `:1018`; `src/engine/gestures.rs:413`), and their own sets differ.
- Releasing every held modifier for `PressKey` (Q1 (a)): the owner chose (b).
- A per-binding opt-out (Q1 (c)): not chosen; `PressKey("Ctrl+S")` is the explicit form (D7).
- Storing `own` on `BindAction` or on `Binding`: the fired record must carry it, because a gesture outlives
  the binding list (a reload resets the engine, `src/hook/main_thread.rs:346-352`).

**Cost.** One `Fired` per fired action: two words more than the action alone, built on the firing thread. The
engine's `fire` comparisons in tests compare actions through the harness (D12), so no test reads `release`
unless it means to.

**Revision 3 (N-4):** the fired record gains `binding: u32`, the gestures store `Armed { action, binding, own }` instead of a bare `BindAction` with a separate `own`, and `Released::fired` carries `Armed`, which the engine maps to `Fired` when it fills `release`; see section `Revision 3`, entry N-4.

### D3: the batch: one `SendInput` per wrapped action, and the record order

**Revision 2 (I-4, I-5, M-5, M-9):** the shape of a masked decision is fixed, the two pins that break in C2 are named, `send_combo` joins the entry points, and `send_counted`'s range is corrected; see section `Revision 2`, entries I-4, I-5, M-5, M-9.

**What.** The input module gains one order rule and three thin entry points over it:

```rust
// src/platform/input.rs
/// The eight sided modifier codes, in the order a batch releases them: the
/// order of `ModifierSet::SIDED` in the engine, pinned by a test.
pub(crate) const RELEASE_ORDER: [VIRTUAL_KEY; 8];

/// A set of `RELEASE_ORDER` codes, one bit each.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct ReleaseSet(u8);
impl ReleaseSet {
    pub(crate) const EMPTY: ReleaseSet;
    pub(crate) const fn of(codes: &[VIRTUAL_KEY]) -> ReleaseSet;
    pub(crate) fn with(self, vk: VIRTUAL_KEY) -> ReleaseSet;
    pub(crate) fn contains(self, vk: VIRTUAL_KEY) -> bool;
    pub(crate) fn is_empty(self) -> bool;
    pub(crate) fn len(self) -> usize;
    pub(crate) fn codes(self) -> impl Iterator<Item = VIRTUAL_KEY>;
}

/// Writes into `out`, in order: the leading menu mask key pair when `mask`
/// is set or `release` holds an Alt or Win; the key-ups of `release` in
/// `RELEASE_ORDER`; `payload`; the key-downs of `release` in reverse
/// `RELEASE_ORDER`; the trailing menu mask key pair when `release` holds an
/// Alt or Win. Returns how many strokes it wrote; `out` must hold
/// `wrapped_len(payload.len(), release, mask)` of them.
pub(crate) fn wrap_into(payload: &[Stroke], release: ReleaseSet, mask: bool, out: &mut [Stroke]) -> usize;
pub(crate) const fn wrapped_len(payload_len: usize, release: ReleaseSet, mask: bool) -> usize;
/// The same strokes on the executor, which may allocate.
pub(crate) fn wrapped_strokes(payload: &[Stroke], release: ReleaseSet, mask: bool) -> Vec<Stroke>;

impl Batch {
    /// Adds the wrapped strokes of `payload`, or returns `false` and adds
    /// nothing when the whole wrapped batch does not fit.
    pub(crate) fn push_wrapped(&mut self, payload: &[Stroke], release: ReleaseSet, mask: bool) -> bool;
    /// Adds `strokes` whole, or returns `false` and adds nothing.
    pub(crate) fn push_strokes(&mut self, strokes: &[Stroke]) -> bool;
    /// One stroke; `false` when the batch is full.
    pub(crate) fn push_stroke(&mut self, stroke: Stroke) -> bool;
}
```

- `BATCH_CAPACITY` grows from 16 (`src/platform/input.rs:20`) to **40**: two mask strokes, eight releases, a
  `PressKeys` payload of at most sixteen strokes (D7), eight restores and two mask strokes are 36.
- The size pin `a_stroke_and_a_batch_stay_small` (`src/platform/input.rs:738-748`) changes from
  `size_of::<Batch>() <= 96` to `<= 256`; `size_of::<Stroke>() <= 8` stays, because `Stroke` gains a
  `wrap: bool` (D4) and stays six bytes.
- `Stroke` gains `wrap: bool` through a consuming builder `Stroke::key_down(vk).with_wrap()` /
  `Stroke::key_up(vk).with_wrap()`; `input_of` (`src/platform/input.rs:241-282`) writes
  `wrap_sentinel()` instead of `injected_sentinel()` for a wrapped stroke and stays the only writer of a
  `KEYBDINPUT`.
- `(Left, {LAlt})` from a timer decision therefore reads `E8 down, E8 up, LAlt up, Left down (ext),
  Left up (ext), LAlt down, E8 down, E8 up` - the spec's refined line, with the leading pair the roadmap's
  line lacks.

**Why.** One `SendInput` is what makes the release, the payload and the restore one unit: Windows applies the
events of one call in order and no physical event lands between them. Microsoft states the reason for the
release directly: "Any keys that are already pressed when the function is called might interfere with the events
that this function generates" (https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-sendinput).
The release order puts the Alt and Win codes last (`RELEASE_ORDER` is `ModifierSet::SIDED` order: LShift,
RShift, LCtrl, RCtrl, LAlt, RAlt, LWin, RWin, `src/engine/modifiers.rs:41-50`), so the reverse-order restore
restores an Alt or Win first and the trailing mask key follows it at once.

**Rejected.**
- Several `SendInput` calls per wrapped action: a physical event could land between the release and the
  payload, which is the very defect the release removes.
- A `Vec<Stroke>` on the hook path: the callback allocates nothing today and must not start.
- Two order implementations (one for `Batch`, one for `Vec`): the lane-4 note "a rule with two terms needs a
  test per term" and `combo_events`/`unreleased_keys` sharing one list (`src/platform/input.rs:458-495`)
  are the precedent for one rule.
- Keeping `BATCH_CAPACITY` at 16 and truncating: a truncated wrap leaves modifiers released.

**Cost.** The hook path's `send_counted` buffer grows from 16 to 40 `INPUT` records (640 to 1600 bytes on the
frame, `src/platform/input.rs:335-362`); `Batch` grows from 96 to about 256 bytes. No heap, no lock.

### D4: the wrap marker and the restore guard (spec item 5)

**Revision 2 (I-2, M-4, M-9):** residual (b) is replaced by the timer path's OS read and its narrow residual, and three anchors are corrected; see section `Revision 2`, entries I-2, M-4, M-9.

**What.** One extra bit in `dwExtraInfo`, derived in `src/core/constants.rs` and checked through
`is_injected_event`:

```rust
// src/core/constants.rs
/// The bit that tells a release or a restore of a wrapped batch from any
/// other event this daemon injects. Bit 0 of the sentinel's low half.
const WRAP_BIT: usize = 1;
pub fn wrap_sentinel() -> usize;              // injected_sentinel() ^ WRAP_BIT
pub fn is_injected_event(extra_info: usize) -> bool;   // (extra_info & !WRAP_BIT) == injected_sentinel()
pub fn is_wrap_event(extra_info: usize) -> bool;       // extra_info == wrap_sentinel()
```

The release key-ups and the restore key-downs of a wrapped batch carry the wrap marker; the payload and the mask
key carry the plain sentinel. The adapter's injected branch (`src/hook/keyboard_hook_callback.rs:245-250`,
`track_injected` :292-310) becomes:

- a wrap key-**up** (a release): passed, and **not** followed by the engine. The engine keeps the user's
  physical state for that modifier, which is what the restore guard reads.
- a wrap key-**down** (a restore): dropped (`decide_event` returns a `Decision` with `suppress: true` and
  nothing else) if and only if `Engine::holds_in_windows(vk)` is false; otherwise passed, with no engine call,
  because the engine already holds the modifier.
- any other injected event: `track_injected` as today.

**Why.** This is the only mechanism that covers the executor path, where the engine never sees the decision: the
user can release a modifier between the executor's `GetAsyncKeyState` read and its `SendInput`, and the restore
would then leave that modifier down in Windows for good. The scope's T9 says the same for the main thread when
Windows times a hook call out. Never preferring a stuck key over a lost one: a dropped restore leaves the
modifier up, which the engine's next `clear_released_modifiers` (`src/engine/keys.rs:123`) already treats as
"Windows has it up"; a passed restore is only ever sent for a modifier the engine believes Windows has down.

**Rejected.**
- A records-only guard (no marker): it cannot recognise the executor's restore, and it cannot tell a release
  from a `Combo`'s own modifier key-up.
- A third marker for releases: the direction of the event already tells a release from a restore.
- Swallowing every restore whose modifier the engine does not hold *after* tracking the release: the engine
  would have to keep a "restore owed" record, and `Combo`'s own modifier key-ups would set it, so the next
  `Combo`'s Ctrl key-down would be dropped.
- Repairing at build time (re-reading the state just before the send): the race is between the read and the
  send, on the executor, and the hook path has no pump in between to re-read in.

**Cost, stated for the reviewer.** `is_injected_event` keeps one comparison and gains one bitwise AND on the
same word; it runs once per callback (`src/hook/keyboard_hook_callback.rs:246`). R1, R2 and R3 are engine rows
(`src/bench.rs:20-30`) and never read `dwExtraInfo`, so they cannot move. The adapter rows R4, R12 and the
R19 family pay the AND, expected at 0.0 us against the bench's 0.1 us quantum. R23 (plain injected modifier
event) and R23w (a wrap restore the guard drops) measure the injected path, which the batches multiply
(section 8). No allocation, no lock, no `log::`, no OS read.

**Residual (declared).** (a) A physical key-**down** decided between the release and the restore makes the
restore a second key-down that Windows reads as an auto-repeat. (b) A key-up the hook never saw (known issue 88,
`book/src/config/known-issues.md:156`) leaves the modifier up in Windows while the engine holds it; the next
key-down's `clear_released_modifiers` drops the flag, and nothing sticks. (c) The guard reads the engine under
`with_main` (`src/hook/main_thread.rs:295-316`); a restore that arrives while the main state is borrowed is
passed, which is the safe side.

### D4a: the injected branch lives in the engine (refines D4)

**Revision 2 (I-2, M-4, M-9):** the guard reads a record the timer decision confirmed, and three anchors are corrected; see section `Revision 2`, entries I-2, M-4, M-9.

**What.** D4's three cases are decided by one engine method, so the scenario harness can pin the guard
without the adapter:

```rust
// src/engine/mod.rs
/// One of the daemon's own injected events. `wrap` is true for a stroke of
/// a wrapped batch (D4). Returns whether the adapter must drop the event:
/// only a wrap restore of a modifier Windows no longer has down.
pub fn on_injected(&mut self, event: KeyEvent, wrap: bool) -> bool
```

- `wrap == false`: `track_injected` as today (`src/engine/keys.rs:150-163`), returns `false`.
- `wrap == true`, key-up: returns `false` and changes no record, so the engine keeps the user's physical
  state, which is what the guard reads.
- `wrap == true`, key-down: returns `!self.holds_in_windows(event.vk)` and changes no record.

The adapter's branch (`src/hook/keyboard_hook_callback.rs:245-250`) becomes: build the `KeyEvent`, ask
`constants::is_wrap_event(extra_info)`, call `on_injected` under `with_main`, and return
`Some(Decision { suppress: dropped, ..Decision::default() })` for a wrap event and `None` for any other
injected event. `Engine::track_injected` stays public for the plain case.

**Why.** The scenario harness calls the engine, not the adapter (`src/engine/testing.rs:950-1010`); a guard
that lived only in the adapter could not be pinned by a scenario, and the acceptance line for spec item 5 is
a scenario.

**Rejected.** Keeping the three cases in the adapter and testing them only there: the acceptance line is a
scenario, and an adapter-only test would need a live `KeyboardHook` with a main state.

### D5: the menu mask key once per Alt or Win press (spec item 8)

**Revision 2 (M-1, M-3, M-9, M-11):** the two call sites are `:1001` and `:1051`, the mask predicate is named against `held`, and two anchors are corrected; see section `Revision 2`, entries M-1, M-3, M-9, M-11.

**What.** `Engine` gains one private flag, and the mask rule reads it:

```rust
// src/engine/mod.rs
/// Whether a swallowed key event may still ask for the menu mask key: an
/// Alt or Win key-down reached Windows, Windows has seen no other
/// unsuppressed key since, and no mask went out for this press.
mask_window: bool,
```

`mask_if_swallowed_under_alt_or_win` (`src/engine/mod.rs:1059-1065`) becomes

```rust
/// The menu mask key for this event: it is swallowed, the window is open
/// and Windows has an Alt or Win down. Asking closes the window.
fn mask_if_swallowed_in_window(&mut self, decision: &mut Decision)
```

so the rule is `suppress && self.mask_window && self.keys.alt_or_win_down_in_windows()`: KS-12's half is
unchanged, the per-press half is new. `Engine::note_mask_window(event, suppressed)` runs at the end of
`on_key_down` (`src/engine/mod.rs:794`, after the call at `:1044`) and of `on_key_up` (`:1005`, after `:1077`),
**after** the mask was computed for that event:

| Event | `mask_window` |
|---|---|
| key-down of a `ModifierSet::MENU` code that reaches Windows | opens |
| auto-repeat of that same key | stays |
| key-up of that same key | closes (D6 asks for its mask before this) |
| any other event that reaches Windows | closes |
| a swallowed event | stays |
| a mask asked | closes |

`Engine::reset` (`src/engine/mod.rs:773`) opens the window for every `ResetReason`: after a reset the engine
cannot tell whether Windows has an Alt or Win down, and one mask too many costs two injected events, while one
too few opens a menu.

**Why.** AutoHotkey's `#MenuMaskKey` sends the mask key once per modifier press, and the Phase 1 follow-up on
the mask per event asks for the same: a mask on every swallowed auto-repeat under a held Win is one
`SendInput` per repeat on the hot path, and the first mask has already done the job. The roadmap keeps the
mask as its own line in the item (section 9).

**Rejected.**
- Counting masks in `carry_out` (`src/hook/keyboard_hook_callback.rs:313`): the adapter would need a second
  piece of state the decision does not see, and the drain path (`src/hook/main_thread.rs:836-856`) would need
  it too.
- A time window (for example 500 ms): the rule is about the keys Windows has seen, not about time.
- A mask on every passed Alt or Win key-up: that changes what a plain Alt tap does in every application, and
  the roadmap's rule is about swallowed keys; D6 adds exactly the two gesture cases the owner asked for.
- Dropping the `alt_or_win_down_in_windows` half: it is KS-12's own rule, and it keeps a stale open window
  from masking after the Alt or Win is gone.

**Cost.** One `bool` read and one `bool` write per decided key event; no allocation, no lock, no Win32 call.
The wrap's own E8 pairs (D3) do not touch the window: they belong to the batch, not to the press, so the count
of injected events per held press is one mask plus the batch's own pairs (section 8).

**Declared residual.** A mask that `SendInput` inserted short (`Counter::MenuMaskShort`,
`src/logging/counters.rs:29`) still closes the window, so that press gets no second mask.

### D6: known issue 66 - a `Tap` and a `Hold` on a passed lone Alt or Win (owner Q3)

**Revision 2 (M-9):** `a_hold_timer_never_masks` is at `src/engine/scenarios.rs:6360`; see section `Revision 2`, entry M-9.

**What.**
- A `Tap` whose key is a `ModifierSet::MENU` code (`src/engine/modifiers.rs:54`) asks for the mask on the
  decision of its **passing key-up**, the one that fires it, when `mask_window` is open; the value is read
  before `note_mask_window` closes it. The decision is not suppressed, so this is the first source of `mask`
  on a passed event.
- A `Hold` on such a key asks for the mask **when its timer fires**: in `Engine::on_timer`
  (`src/engine/mod.rs:590`), after `gestures.on_timer` (`:596`), when the gesture's key is a MENU code, its
  latest key-down is `Passed` (`src/engine/keys.rs:56-71`), `mask_window` is open and
  `alt_or_win_down_in_windows()` holds. This is the first timer decision that masks.
- A `DoubleTap`'s first tap stays a real lone tap: no mask at its key-up, because no `Tap` of the group fires
  there. Its second key-down fires the `DoubleTap` and asks for nothing. `block_default: true` stays the
  workaround and is documented (section 9).
- `Decision::mask`'s doc "Always `false` for a timer" (`src/engine/mod.rs:417-418`) is replaced by the three
  sources: a swallowed key event inside the window, a `Tap` on a passed lone Alt or Win, a `Hold` timer on
  one.
- Harness: the assert `assert!(!decision.mask, "a timer has no event to mask")`
  (`src/engine/testing.rs:693`) goes; `advance_ms` records `masked: Some(true)` when a timer decision asks
  for a mask and `None` otherwise, so `expect_masked` (`src/engine/testing.rs:763`) works after
  `advance_ms`. `check_mask_rule`'s oracle (`src/engine/testing.rs:1023-1041`) keeps its own `mask_window`
  in `Scenario`, updated by D5's table from the modelled OS and the event's outcome, and judges **suppressed**
  events only: `want = window && the modelled OS has an Alt or Win down`. A passed event's mask is not judged
  there; the two Q3 sources are pinned by their own scenarios. `a_hold_timer_never_masks`
  (`src/engine/scenarios.rs:6358`) does not flip - its gesture key is F13 - and its comment narrows to "a
  timer whose gesture key is not a passed lone Alt or Win never masks".

**Why.** Owner Q3 (`docs/HANDOFF.md:189-190`): a `Tap` or `Hold` on a passed lone Alt or Win must not open
the Start menu or the menu bar when its action runs. The mask has to go out with the action, and the only
decisions that carry it are that key-up and that timer.

**Rejected.**
- Masking at the `Hold`'s key-down: the Hold may never fire (the user releases early), and the mask would
  then be a lone E8 pair in front of a key the user pressed.
- Masking from the executor for a `Hold` whose action is slow: the mask must be in the same decision as the
  action, and a slow action's output goes out later, after the user may have pressed other keys.
- Keeping "a timer never masks" and masking on the next key event instead: a `Hold` on Alt that fires while
  nothing else is typed would never be masked.

**Cost.** One `bool` read on a `Tap`'s key-up decision and on a gesture timer decision; nothing on any other
path.

### D7: `PressKey` with a combination on the fast path (owner Q2)

**Revision 2 (M-5, M-8):** the two exhaustive matches that need a new arm are listed, `FastAction::PressCombo` in `run` is decided, and the one-directional compatibility claim gains one CHANGELOG line; see section `Revision 2`, entries M-5 and M-8.

**What.**

```rust
// src/core/windows_actions.rs
/// The keys a `PressKey` combination presses, in the order the config names
/// them, at most `PressKeys::CAPACITY`. `Copy`, so the hook path holds it by
/// value and builds no heap.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PressKeys {
    len: u8,
    keys: [VIRTUAL_KEY; PressKeys::CAPACITY],
}

impl PressKeys {
    pub const CAPACITY: usize = 8;
    pub const fn single(vk: VIRTUAL_KEY) -> PressKeys;
    /// `None` when `keys` is empty or longer than `CAPACITY`.
    pub fn of(keys: &[VIRTUAL_KEY]) -> Option<PressKeys>;
    pub fn as_slice(&self) -> &[VIRTUAL_KEY];
    pub fn len(&self) -> usize;
    pub fn is_empty(&self) -> bool;
}
```

- `BindAction::PressCombo(PressKeys)` is a new variant next to `PressKey(VIRTUAL_KEY)`
  (`src/core/windows_actions.rs:16-60`); `PressKey` stays, so the about 190 `PressKey` construction sites in
  the scenarios, the property tests and the bench (counted at `a3eea5a`) do not move. New arms, all in the
  same commit: the manual `Debug` (`:62`), the manual `PartialEq` (`:135-166`), `as_fast` (`:257`),
  `to_system_function` (`:282`, covered by its `_ => None`), `repeats_by_default` (`:303`, `true` like
  `PressKey`), `Display` (`:369`). `get_system_combination` (`:293`) needs no arm: it goes through
  `to_system_function`.
- `FastAction::PressCombo(PressKeys)`; `FastAction::strokes()` (`:194`) becomes
  `keys() -> Option<PressKeys>`, with `PressKey(vk) => Some(PressKeys::single(*vk))` and
  `PressCombo(keys) => Some(*keys)`. Its test (`:424`) and its one caller
  (`src/hook/keyboard_hook_callback.rs:341`) change with it. A pin asserts
  `size_of::<PressKeys>() <= 24`.
- The payload of a combination follows the rule `input::combo_events` (`src/platform/input.rs:458`) already
  uses for a macro `Combo`: modifiers down first, the other keys tapped, modifiers up in reverse order. To
  keep one rule, `combo_events` is re-expressed over a new
  `pub(crate) fn combo_strokes_into(keys: &[VIRTUAL_KEY], out: &mut [Stroke]) -> usize`, and
  `Batch::push_combo(&mut self, keys: &PressKeys) -> bool` writes through it into the fixed buffer, while
  the executor's `combo_events` wraps it into a `Vec`. A pin asserts that both produce the same strokes for
  the same keys (the lane-4 rule "a rule with two terms needs a test per term").
- Loader: `RawAction::PressKey(String)` (`src/config/schema.rs:183-184`) keeps its shape. In
  `raw_action_to_bind_action` (`src/config/loader.rs:674-683`) a name that contains `'+'` goes through
  `parse_key_list` (`src/config/parsing.rs:24-33`) and becomes `BindAction::PressCombo`; a name without
  `'+'` stays `parse_vk` and `BindAction::PressKey`. The order of the checks is: `'+'` present, then
  `parse_key_list`, then the length cap, then `PressKeys::of`. A single-key name never reaches
  `parse_key_list`, so no existing config changes meaning.

  | Config text | Result |
  |---|---|
  | `PressKey("Left")` | `BindAction::PressKey(VK_LEFT)`, as today |
  | `PressKey("Ctrl+S")` | `BindAction::PressCombo([VK_CONTROL, VK_S])` |
  | `PressKey("Ctrl+Bogus")` | `Err("unknown key \"Bogus\" in combo \"Ctrl+Bogus\"")` - `parse_key_list`'s own text (`src/config/parsing.rs:48`) |
  | `PressKey("Ctrl+")` | `Err("empty segment in combo \"Ctrl+\" (stray '+'?)")` (`src/config/parsing.rs:45`) |
  | `PressKey("+")` | `Err("empty segment in combo \"+\" (stray '+'?)")` (`src/config/parsing.rs:45`) |
  | `PressKey(" ")` | `Err("PressKey: unknown key \" \"")` (`src/config/loader.rs:682`) - no `'+'`, so `parse_vk` answers first |
  | nine distinct keys | `Err("PressKey: a combination may name at most 8 keys, got 9")` - the lane's own text |

- `PressKeys` holds the codes `parse_key_list` returns, which are `parse_vk`'s: `"Ctrl"` is the generic
  `VK_CONTROL`, `"LWin"` the left Win key (`src/config/parsing.rs:20-23`). `PressKey("Ctrl+S")` and
  `Combo("Ctrl+S")` therefore send the same payload strokes; only the wrap differs (D2, D3).

**Why.** Owner Q2 (`docs/HANDOFF.md:183`): `PressKey("Ctrl+S")` belongs on the fast path, so the common
"remap a key to a shortcut" case does not go through the executor. The cap of 8 is what
`BATCH_CAPACITY = 40` (D3) pays for: 16 payload strokes plus 8 releases, 8 restores and 4 mask strokes.

**Rejected.**
- Replacing `PressKey(VIRTUAL_KEY)` with a list: about 190 construction sites change for no behaviour, and
  `PressKey` is the shape every existing config loads to.
- A `Vec<VIRTUAL_KEY>` in the action: the hook path would allocate per fired action and `BindAction` would
  stop being cheap to clone.
- Parsing `PressKey` through `parse_combo` (`src/config/parsing.rs:15`), which yields `KeySpec`s: the
  payload wants the codes `SendInput` presses, which is what `parse_key_list` returns and what `Combo`
  already sends.
- A separate `PressCombo` config key: the owner asked for `PressKey("Ctrl+S")`.

**Cost.** `PressKeys` is one length byte and eight `VIRTUAL_KEY`s inside `BindAction`; a fired
`PressCombo` builds its payload in the fixed batch with no heap. `FastAction::keys()` returns that value
instead of a `VIRTUAL_KEY` on the path that already matches on it.

### D8: the executor: the held set through a pure function, and the `Text` entry (spec item 4)

**What.**

```rust
// src/platform/input.rs
/// The sided modifiers Windows has down, as a release set, read through
/// `down`. Pure: it calls nothing but `down`, which is what makes it
/// testable with a fake reader and keeps the executor's read in one place.
pub(crate) fn held_release_set(down: &dyn Fn(VIRTUAL_KEY) -> bool) -> ReleaseSet;

/// Whether Windows has this key down now. Never called under test.
#[cfg(not(test))]
pub(crate) fn os_key_down(vk: VIRTUAL_KEY) -> bool;
#[cfg(test)]
pub(crate) fn os_key_down(vk: VIRTUAL_KEY) -> bool;   // unreachable!("a test reached the OS key state ...")
```

- `held_release_set` asks `down` for the eight codes of `RELEASE_ORDER` (D3) and returns the set. It is the
  only place that turns key state into a release set: the executor's steps, the `Text` action and `Paste` all
  go through it.
- `src/data/sequence.rs` takes the set as a parameter and reads nothing:
  `run_step(step: &SequenceStep, target: HWND, release: ReleaseSet)`,
  `type_text(s: &str, release: ReleaseSet)`, `press_key(vk: VIRTUAL_KEY, release: ReleaseSet)`,
  `press_combo(keys: &[VIRTUAL_KEY], release: ReleaseSet) -> ComboSent`. Each builds its payload strokes,
  wraps them with `input::wrapped_strokes(payload, release, false)` and sends them with
  `input::send_strokes`; `send_or_warn` (`src/data/sequence.rs:201`) keeps its label, and its `of` becomes
  the wrapped count.
- `Win32Runner::step` (`src/core/executor/mod.rs:175`) and the `BindAction::Text` arm of
  `Win32Runner::action` (`:154`) each call `held_release_set(&input::os_key_down)` immediately before they
  delegate: the read is as close to the `SendInput` as the code allows, which is what the spec asks for
  instead of a snapshot taken at submit time.
- The macro step `Media` (`src/data/sequence.rs:130`) goes through `press_key`, so a `Media` step inside a
  macro releases held modifiers like any other step; the `Media` **action** on the fast path stays unwrapped
  (D13).
- Under test `os_key_down` is `unreachable!`, so no test can read the machine's key state. The existing
  test that calls `Win32Runner::action` (`src/data/sequence.rs:459`) moves to `type_text` with an explicit
  `ReleaseSet`, and a new test drives `held_release_set` with a fake reader.

**Why.** Spec item 4 and the `Text` note: the held set must be read right before each step, because a
`Delay` step can sit between the submit and the send, and the top-level `Text` action enters through
`Win32Runner::action` rather than through `run_step`. A pure function with a key reader is the only way to
test the rule without a live key state.

**Rejected.**
- A snapshot taken when the action is submitted to the executor: it goes stale across a `Delay` and across
  any physical key event.
- Reading the key state inside `src/data/sequence.rs`: it would put a Win32 call into the module that has
  none today, and the pure function could not be tested with a fake reader.
- One read per macro instead of one per step: a macro that releases a modifier mid-way (the manual check
  "modifiers released mid-macro") would restore a modifier the user no longer holds.

**Cost.** Eight `GetAsyncKeyState` calls per macro step and per `Text` action, on the action executor, about
4.4 us in total (R17a, `src/bench.rs:815`). Nothing on the hook path.

### D9: `Paste`: the wait for the modifiers goes, the wrap arrives (spec item 4, paste note)

**Revision 2 (I-4, M-7, M-9):** the "nothing was pasted" boundary counts every stroke before the payload, `SIDED_MODIFIERS` is deleted in C22, and the `Desk` test impl's range is corrected; see section `Revision 2`, entries I-4, M-7, M-9.

**What.**
- `Desk` (`src/core/executor/paste.rs:25-38`) loses `modifier_down` (`:32`) and `release_after` (`:38`) and
  gains `fn held_modifiers(&self) -> ReleaseSet`; `press` becomes
  `fn press(&self, keys: &[VIRTUAL_KEY], release: ReleaseSet) -> ComboSent`. The win32 impl (`:156-172`)
  reads the set through `input::held_release_set(&input::os_key_down)`; the test impl (`:186-202`) stays
  `unreachable!` for every method, with the new one added. The test that enumerates the unreachable methods
  (`:1093-1094`, `:1099-1100`) loses the two rows and gains `held_modifiers`.
- The wait goes: `MODIFIER_POLL` (`:210`), `MODIFIER_LIMIT` (`:212`), the wait at `:549-557` with its warn
  line (`:553`), and `Attempt::modifiers_since` (`:262`, initialised at `:276`). The test that asserts the
  3 s warn (`:2011`) is replaced by the test of the wrapped paste.
- The check after the clipboard is set (`:671`) keeps `!live()` and the foreground comparison and drops the
  `modifier_down()` term: a held modifier is no longer a reason to put the clipboard back, because the
  keystroke now releases and restores it. Its log line loses the words "the modifiers".
- The keystroke goes out through the wrap: `set_phrase` reads
  `let release = ports.desk.held_modifiers();` immediately before `ports.desk.press(keys, release)`
  (`:678`), which calls `sequence::press_combo(keys, release)`: one `SendInput` with the releases, the
  keystroke and the restores (D3). The short-batch branch (`:685`) loses `release_after`; `ComboSent`'s
  `of` is now the wrapped count, the repair is D10's, and the "nothing was pasted" test is re-expressed over
  the wrapped order: the release strokes come first, so `sent` at or below the number of leading release
  strokes means no keystroke went out.
- `sequence::release_unreleased` (`src/data/sequence.rs:187-198`) and `input::unreleased_keys`
  (`src/platform/input.rs:478`) are deleted: their index arithmetic assumes the batch is exactly
  `combo_events(keys)`, which the wrap breaks. D10's repair replaces them for both callers.
- `FakeDesk` (`src/core/executor/testing.rs:218-293`, `:390-410`) swaps `modifiers: VecDeque<bool>`,
  `with_modifiers` (`:274`) and `hold_modifiers` (`:292`) for `with_held_modifiers(ReleaseSet)` and records
  the release set of every `press` call; the tests at `:453`, `:469-470` and `:505-510` are rewritten over
  the new builder, and the `with_press_result` tests (`src/core/executor/paste.rs:2089`, `:2113`, `:2609`)
  keep their shape.

**Revision 3 (item 2):** the removal of `Desk::modifier_down` and of `FakeDesk::modifier_down`, with the three assertions at `:469`, `:470` and `:510`, the `release_after` assertion at `:483` and `desk.released()` at `:501`, is scheduled in C22; `desk.calls().len()` becomes 8; see section `Revision 3`, item 2.
- Known issue 98 (`book/src/config/known-issues.md:166`) and steps 3 and 8 of `actions.md` section 13.11
  (`book/src/config/actions.md:424`, `:444`) change with it (section 9).

**Why.** The paste note of spec item 4: a `Ctrl+Shift+V -> Paste(..)` binding must paste while its own keys
are held, which the wait made impossible (feat-paste critique I4). The release and restore around the
keystroke make the wait unnecessary, and the wait's 3 s skip was a silent failure.

**Rejected.**
- Keeping the wait as a fallback: it would still skip a paste whose keys the user holds for the binding.
- Releasing the modifiers and sending the keystroke in two `SendInput` calls: a physical event could land
  between them (D3).
- Keeping `release_after` for the short-batch case: with the wrap, the strokes before the keystroke are
  releases, and `unreleased_keys`' arithmetic would send key-ups for strokes that were never inserted, in the
  wrong order. D10 repairs from the recorded strokes instead.

**Cost.** A `Paste` no longer polls `GetAsyncKeyState` every 5 ms and no longer waits up to 3 s; it reads the
eight codes once, right before the keystroke. Nothing on the hook path.

**Revision 3 (N-8):** the sentence about steps 3 and 8 of 13.11 cites `book/src/config/actions.md:318` and `:323`, the lines of section 9's 13.11 row; `:424` and `:444` are the 14.4 and 14.5 headings; see section `Revision 3`, entry N-8.

### D10: FU-I1 is in scope - a short batch is repaired

**Revision 2 (I-1):** the repair rule has one reading, and C19/C20 gain the case only that reading produces; see section `Revision 2`, entry I-1.

**What.** The lane changes what the hook path's input module sends, so it owns FU-I1
(`<orch>/phase-3/follow-ups.md`, "Repair a short hook-thread batch"). The repair is one rule for both
senders:

```rust
// src/platform/input.rs
/// The key-ups the first `sent` strokes of `strokes` still owe Windows: a
/// key-down that was inserted whose key-up was not. Each carries the marker
/// of the stroke it repairs.
pub(crate) fn owed_key_ups(strokes: &[Stroke], sent: usize, out: &mut [Stroke]) -> usize;
```

`send_counted` (`src/platform/input.rs:335`) and `send_strokes` (`:364`) both call it when
`sent < len` and send the result in a second `SendInput` of its own. A short count keeps bumping
`Counter::MenuMaskShort` and `Counter::KeyPressShort` (`src/logging/counters.rs:29`, `:31`) as today; no
new counter (D14). Under test, `call_send_input` (`:317`) is forced to a short count through the existing
`force_sent`/`forced_sent` seam (`:620-670`), which is how the repair is tested without `SendInput`.

**Why.** A short `SendInput` leaves a key down in Windows, the one outcome the lane's binding rule forbids
("never prefer a stuck key over a lost one"), and the wrap makes a short batch more damaging: an inserted
release with a missing restore leaves a modifier up, and an inserted payload key-down with a missing key-up
leaves a key down.

**Rejected.**
- Re-sending the whole batch: the inserted strokes would be doubled.
- Leaving FU-I1 to a later lane: the lane changes what a short batch means, so the repair belongs here.
- A repair inside `fill_records` (`:285`): it does not know how many records Windows inserted.

**Cost.** Nothing when the batch is sent whole: the comparison `sent < len` is one `send_counted` already
makes. The repair's `SendInput` runs only after a short count.

### D11: AltGr's fake left Ctrl (spec item 6, owner Q9)

**Revision 2 (M-4, M-6, M-9):** `KeyState`'s ranges are tightened, the SAFETY comment is at `src/hook/keyboard_hook_callback.rs:407-409`, and the adapter's `scanCode` copy gains two tests; see section `Revision 2`, entries M-4, M-6, M-9.

**What.**
- `KeyEvent` (`src/engine/mod.rs:299`) gains `scan_code: u32`. `KeyEvent::down(vk)` and `KeyEvent::up(vk)` keep
  their signatures and set `scan_code: 0`; a consuming builder `KeyEvent::with_scan_code(self, scan_code: u32)
  -> KeyEvent` sets it. `KeyEvent` stays `Copy` with one more `u32`.
- The adapter copies five fields instead of four: `key_event(wparam, vk_code)`
  (`src/hook/keyboard_hook_callback.rs:225-235`) takes the scan code and builds
  `KeyEvent::down(vk).with_scan_code(scan)`; `decide_event` (`:246-283`) and `track_injected` (`:292-310`)
  take it too, and the callback passes `event.scanCode`. The `KBDLLHOOKSTRUCT` the callback points at carries
  `vkCode`, `scanCode`, `flags`, `time` and `dwExtraInfo`
  (https://learn.microsoft.com/en-us/windows/win32/api/winuser/ns-winuser-kbdllhookstruct), so the SAFETY
  comment at `:415-425` changes from "four fields" to "five fields" and no import changes.
- `KeyState` (`src/engine/keys.rs:79-330`) gains `fake: [bool; 256]`: set for `VK_LCONTROL` when a key-down
  arrives with `scan_code == 0x21D`, cleared on that key's key-up and by `resync_from_os` and `reset`. Scan
  `0x21D` is the fake left Ctrl an AltGr layout delivers with right Alt (AutoHotkey's source treats it as the
  AltGr fake LCtrl; verified against that source, not against Microsoft documentation). A fake slot answers two
  questions differently, and the cut fixes both answers here:
  - **matching ignores it**: the modifier set the matcher builds never contains `VK_LCONTROL` for a fake
    key-down, so a `Ctrl+Alt+Q` binding does not fire from AltGr alone (owner Q9, Breaking);
  - **the held set keeps it**: `sided_down_in_windows()` (D1) reports `VK_LCONTROL` as down, because Windows
    really has that key down, so the wrap releases and restores it around other output and nothing sticks.
- Spec item 6's scenarios: `LCtrl (0x21D) down, RAlt down, Q down` does not fire `Ctrl+Alt+Q`, while
  `LCtrl (0x1D) down, RAlt down, Q down` still does; and a `PressKey` fired while AltGr is held leaves the
  modelled Windows with the same modifiers after the batch.

**Why.** Owner Q9 (`docs/HANDOFF.md:189-190`): right Alt on an AltGr layout stops counting as Ctrl+Alt. On a
`KLLF_ALTGR` layout (the owner's Russian layout, `book/src/config/keys.md` section 6.6) the OS delivers right
Alt as RAlt plus a fake LCtrl, and a binding that means Ctrl+Alt must not fire from AltGr alone.

**Rejected.**
- Ignoring `scanCode` (today's four fields): Q9 cannot be implemented.
- Dropping the fake LCtrl from the held set as well: Windows has that key down, so an output sent while AltGr
  is held would combine with Ctrl, and the wrap would not restore it.
- A layout check through `GetKeyboardLayout` in the callback: a Win32 call on the hot path, and the scan code
  already says what the OS did.
- Treating every LCtrl with an unusual scan code as fake: only `0x21D` is the AltGr fake; a real left Ctrl with
  a remapped scan stays a real Ctrl.

**Cost.** One `u32` copied in the adapter from the struct it already reads, one `bool` array in `KeyState`,
one comparison on a modifier key-down. No allocation, no lock, no new Win32 call.

**Declared residual.** The scan code is read under the daemon thread's keyboard layout; on a layout without
`KLLF_ALTGR` no `0x21D` arrives and nothing changes. Known-issues row in section 9.

### D12: the scenario harness (spec item 7)

**Revision 2 (I-7, I-8, M-3, M-11):** the harness API moves into C3, the release set gains `expect_release` and `check_release_rule`, clause (a) is restated over the payload and the modelled OS, and `key_event_of`'s range is corrected; see section `Revision 2`, entries I-7, I-8, M-3, M-11.

**What.**
- `Step.fired` (`src/engine/testing.rs:186-203`) becomes `Vec<Fired>`, and `push_step` (`:1087-1094`) takes
  `Vec<Fired>`. `expect_fired` (`:775`) and `expect_total_fired` (`:795`) keep their `&[BindAction]`
  parameter and compare `step.fired.iter().map(|fired| &fired.action)`; the transcript in `fail`
  (`:1195-1215`) prints the actions as today. The call shapes in `src/engine/scenarios.rs` and
  `src/engine/properties.rs` do not change.
- The harness applies each fired action's batch to the modelled OS **before** the event, as Windows does: for
  every `Fired` whose action wraps, it builds the strokes through the real `input::wrap_into` into a fixed
  buffer and applies them to `env.os_down`, feeding the wrap-marked modifier events to the engine exactly as
  the adapter does (D4) - a release key-up is not tracked, a restore key-down is passed or dropped by
  `Engine::holds_in_windows`. `input::Batch` is not used here: `wrap_into` is the one rule the daemon and
  the harness both read.
- New check `check_output_isolation(mut self) -> Self`: after every step that fired a wrapped action it
  asserts, reading the modelled OS and not the engine's records, that (a) at each payload key-down no sided
  modifier is down that the payload does not press itself and that `Fired::release` did not keep, and (b)
  after the batch the modelled OS has the same sided modifiers down as before it.
- Two new steps, the wrap-marked twins of `daemon_injects_down`/`daemon_injects_up`
  (`src/engine/testing.rs:906-940`): `daemon_injects_release_up(key)` passes and is not tracked;
  `daemon_injects_restore_down(key)` is dropped when `holds_in_windows` is false and passed otherwise. They
  are what pins D4's guard in a scenario.
- Two new steps for D11: `down_with_scan(key, scan_code)` and `up_with_scan(key, scan_code)`, built on
  `key_event_of` (`:950-1010`), which gains a scan-code parameter that defaults to 0.
- `Scenario` gains `mask_window: bool` (D5, D6).

**Why.** Spec item 7: without it the harness cannot see the defect the lane fixes. The isolation check is the
acceptance criterion for "an output no longer combines with the held modifiers", and it has to read the
modelled Windows rather than the engine's intention.

**Rejected.**
- Asserting on `Fired::release` instead of on the modelled OS: that tests the intention, not the outcome
  (the lane-4 note "a pin checks values, not tokens").
- A second implementation of the wrap order in the harness: two rules drift; `wrap_into` is the single one.
- Applying the batch after the event: Windows applies the injected events before the hook returns, which is
  what `src/hook/keyboard_hook_callback.rs:94-117` documents.

**Cost.** Test-only. The bench rows that build `Decision`s by hand (`src/bench.rs:865-870`) construct `Fired`
directly (D2).

**Revision 3 (N-3, N-4):** the oracle is terminal and opt-in, `Step.os_held` records the modelled OS at the decision, and clause (a) identifies the fired binding through `Fired::binding`; see section `Revision 3`, entries N-3 and N-4.

### D13: `ToggleCapsLock` and `Media` are not wrapped (spec items 2 and 3)

**What.** `FastAction::ToggleCapsLock` and `FastAction::Media` (`src/core/windows_actions.rs:179-200`) keep
their output: no release, no restore, no mask pair, and `Fired::release` is empty for them (D2). The
`ToggleCapsLock` decision is the owner's daily `Shift+CapsLock` binding
(`src/config/default_config.ron:261-262`); an injected Shift restore could turn caps off again under the "Press
the SHIFT key" setting (scope T10, unverified).

**Why.** Scope T8: KS-12's verification found that an injected media key under a held Alt works and masks the
Alt, so `Media` needs no wrap. Spec item 3 leaves `ToggleCapsLock` alone unless a manual check shows a
release is needed; manual check M6 (section 10) runs the template binding under both "turn off Caps Lock"
settings, and if it shows a lost or stuck Shift, follow-up FU-H1 opens and a later lane adds the wrap.

**Rejected.**
- Wrapping `ToggleCapsLock` now "to be safe": the release of Shift around `SystemFunction::ToggleCapsLock`
  would change what the owner's daily binding does, on an unverified premise.
- Wrapping `Media`: media keys are not text input, and KS-12's manual check found no menu activation.

**Cost.** None.

### D14: no new counter

**What.** No counter is added. The short-batch counters (`src/logging/counters.rs:29`, `:31`) keep their
meaning and D10's repair adds none; a dropped restore is not counted, because the drop is the guard working as
designed and a counter there would be an atomic RMW on the injected path the batches multiply (R23, section 8).
`book/src/config/errors.md:272` is unchanged.

**Rejected.** A `WrapRestoreDropped` counter: an atomic RMW per restore for a case that is the designed
outcome.

### D15: `BindAction::releases_held_modifiers`

**Revision 2 (M-9):** `repeats_by_default` is `src/core/windows_actions.rs:303-325`; see section `Revision 2`, entry M-9.

**What.**

```rust
// src/core/windows_actions.rs
/// Whether this action's key output is wrapped: the modifiers its firing
/// releases are released before it and restored after it (D2, D3). Only the
/// fast-path key presses; the executor's actions read the OS themselves (D8).
pub fn releases_held_modifiers(&self) -> bool
```

`PressKey` and `PressCombo` return `true`, every other arm `false`, every arm spelled out as
`repeats_by_default` does (`src/core/windows_actions.rs:303-320`). D2's fire sites call it, and D12's
harness uses it to decide which fired actions to apply.

**Why.** One rule in one place: D2's table, the adapter and the harness must agree on which actions wrap, and
a method makes a new action fail to compile until its place is decided.

**Rejected.** A `matches!` at each fire site: three copies of the same list.

**Revision 3 (N-1):** the method lands in C3, the first commit that calls it; C16 keeps only the `PressCombo` arm; see section `Revision 3`, entry N-1.

### D16: what the lane adds to the hook path

| Path | Added work | Row |
|---|---|---|
| a decided key event that fires nothing | one `bool` read and write (D5); `is_injected_event` gains one bitwise AND (D4) | R1, R2, R3 must not move |
| a decided key event that fires an unwrapped action | the same | R2 |
| a decided key event that fires a wrapped action | one pass over the eight sided codes (D1), one intersection per fired action (D2), up to 36 more `INPUT` records in the fixed buffer (D3) | R22m, R22h |
| one of the daemon's own injected events | the AND, and for a wrap event one `with_main` lookup (D4) | R23, R23w |
| key-to-action latency | +2k injected events for k released modifiers and up to +4 for the mask pairs, inside the same `SendInput` | manual `longest_callback_us` |

No allocation, no lock, no `log::`, no Win32 call, no timer and no wake-up is added to the hook path. The
hook-path scan that forbids `log::` outside the callback's tests (`src/logging/mod.rs:375`) keeps
`src/platform/input.rs` on its list (`:383`) and nothing new appears in
`src/hook/keyboard_hook_callback.rs`.

**Revision 3 (N-4):** the lane also adds one `u32` store per fired action (`Fired::binding`), which R2 and R3 pay once each and R1 not at all; see section `Revision 3`, entry N-4.

### D17: threads, ownership and error handling

**Revision 2 (I-2, M-9):** the timer path's OS read runs on the main thread in the drain, and `with_main` is `src/hook/main_thread.rs:295-309`; see section `Revision 2`, entries I-2 and M-9.

- No new thread, hook, window or timer. The held set is computed under the existing `with_main` borrow in
  `decide_event` (`src/hook/keyboard_hook_callback.rs:263-283`) and in the drain
  (`src/hook/main_thread.rs:836-856`); `carry_out` runs outside the borrow, as today, and reads
  `Decision.held` from the value it was handed.
- `wrap_into` writes into a fixed buffer on the calling frame; `send_counted` keeps its
  `[MaybeUninit<INPUT>; BATCH_CAPACITY]` (`src/platform/input.rs:335-362`), now 40 slots.
- The executor reads the key state on its own thread right before each send (D8), and `Paste` reads it on the
  executor too (D9). No held set crosses a thread.
- Errors: no new fallible Win32 call on the hook path. `os_key_down` treats a failed `GetAsyncKeyState` as
  "up", the convention of `src/core/executor/paste.rs:156-163`; that can only drop a release, never leave a
  key down. `PressKeys::of` returns `Option`, and the loader turns `None` into its error text (D7).
- The guard's re-entry case (D4 residual c) passes the restore, which is the safe side.

**Revision 3 (N-1):** the timer path's confirm read runs in the drain (`src/hook/main_thread.rs:836-858`) and is introduced by `C4b`; no thread, hook, window or timer is added.

### D18: RON compatibility

**Revision 2 (M-8):** the compatibility claim gains its other direction and one CHANGELOG line; see section `Revision 2`, entry M-8.

- No new field and no renamed field. `PressKey("Ctrl+S")` is a new **value** of the existing
  `PressKey(String)` (`src/config/schema.rs:183-184`); every config that loads today still loads, because a
  name without `'+'` takes the old path (D7).
- Breaking behaviour change (owner Q1 (b), Q9), documented in `CHANGELOG.md` under `## [Unreleased]`
  (`:12`) and in `README.md`: a `PressKey` output no longer combines with the modifiers its own trigger
  names, macro steps release every held modifier, and right Alt on an AltGr layout stops counting as Ctrl+Alt.
  `src/config/default_config.ron` needs no syntax edit; only its comment on the `Shift+CapsLock` binding
  (`:261-262`) changes if M6 shows a difference (section 9).

## 4. Win32 APIs, `windows` 0.62 paths and features

**Revision 2 (I-2):** the timer path's confirm read uses the existing `Env::os_key_down` on the main thread; no new API, feature or call site; see section `Revision 2`, entry I-2.

**Revision 3 (N-1):** that read is introduced by `C4b`; no API, feature or call site changes with it.

No new API and no new feature. `Cargo.toml:41-61` already enables `Win32_UI_Input_KeyboardAndMouse` and
`Win32_UI_WindowsAndMessaging`; the lane adds no dependency.

| API | `windows` 0.62 path | Feature | What the lane does with it | Microsoft Learn |
|---|---|---|---|---|
| `SendInput` | `windows::Win32::UI::Input::KeyboardAndMouse::SendInput` | `Win32_UI_Input_KeyboardAndMouse` | unchanged: the one call site stays `call_send_input` (`src/platform/input.rs:317-333`); the lane changes the records, not the call | https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-sendinput |
| `GetAsyncKeyState` | `windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState` | same | new call site `input::os_key_down` (D8) on the action executor, plus the existing one in `src/core/executor/paste.rs:156-163` | https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getasynckeystate |
| `KBDLLHOOKSTRUCT` | `windows::Win32::UI::WindowsAndMessaging::KBDLLHOOKSTRUCT` | `Win32_UI_WindowsAndMessaging` | `scanCode` is read in the adapter (D11); the import does not change | https://learn.microsoft.com/en-us/windows/win32/api/winuser/ns-winuser-kbdllhookstruct |

The scan-code table of lane 4 (`src/platform/input.rs:116-167`) and its extended-key rule (`:174`) are
untouched. The claims the lane leans on, quoted from the pages above: `SendInput` "returns the number of
events that it successfully inserted into the keyboard or mouse input stream" and "Any keys that are already
pressed when the function is called might interfere with the events that this function generates";
`GetAsyncKeyState` "Determines whether a key is up or down at the time the function is called"; the
`KBDLLHOOKSTRUCT` fields listed in D11. The AltGr scan `0x21D` is **not** a Microsoft-documented value:
it is verified against AutoHotkey's source only, and the manual check M7 is what confirms it on the owner's
machine.

## 5. Touch set

**Revision 2 (I-2, I-4, I-7, I-8, M-5):** `src/hook/main_thread.rs` leaves the "not changed" row, `src/engine/testing.rs` gains `expect_release`, `check_release_rule` and the `push_step` change, `src/platform/input.rs` gains the two pins and `send_combo`, and `src/core/executor/paste.rs` loses `SIDED_MODIFIERS`; see section `Revision 2`.

**Revision 3 (N-1, N-3, N-4):** `src/hook/keyboard_hook.rs` gets its own row, `src/hook/main_thread.rs` leaves the "not changed" row for a row of its own, and `src/engine/testing.rs` gains `Step.os_held` and the terminal `check_release_rule`; see section `Revision 3`.

Every file the lane changes, with its reason. Nothing else under `src` is touched; the last two rows name
the files that look related and stay as they are.

| File | Why |
|---|---|
| `src/platform/input.rs` | the wrap rule and its entry points (D3), `ReleaseSet`, `held_release_set`, `os_key_down`, `owed_key_ups` and the repair (D8, D10), `BATCH_CAPACITY` 40, `Stroke::wrap`, `combo_strokes_into`, `Batch::push_wrapped`/`push_strokes`/`push_stroke`/`push_combo`, the size pin, the deletion of `unreleased_keys` |
| `src/core/constants.rs` | `WRAP_BIT`, `wrap_sentinel`, `is_wrap_event`, the bit mask in `is_injected_event` (D4) |
| `src/engine/mod.rs` | `Decision.held`, `Fired`, `mask_window` and the mask rule (D5, D6), `holds_in_windows`, `on_injected` (D4a), `KeyEvent.scan_code` and `with_scan_code` (D11), the fire sites that build `Fired` (D2) |
| `src/engine/keys.rs` | `sided_down_in_windows`, `fake` and `is_fake`, `last_down_of` (D1, D6, D11) |
| `src/engine/modifiers.rs` | `ModifierSet::of` becomes `pub(crate) const fn`, plus `intersection` and `of_keys` (D1, D2) |
| `src/engine/gestures.rs` | `Press` and `DueHold` gain `own`, `Released::fired` becomes `Option<Fired>`, the five fire sites push `Fired` (D2) |
| `src/hook/keyboard_hook_callback.rs` | `carry_out` gives each wrapped action its own batch (D3), the injected branch routes wrap events to `Engine::on_injected` (D4, D4a), `key_event` copies `scanCode` (D11), `fast.keys()` (D7) |
| `src/core/windows_actions.rs` | `PressKeys`, `BindAction::PressCombo`, `FastAction::PressCombo`, `keys()`, `releases_held_modifiers`, the `Debug`/`PartialEq`/`as_fast`/`repeats_by_default`/`Display` arms (D7, D15) |
| `src/data/sequence.rs` | `run_step`, `type_text`, `press_key`, `press_combo` take the release set (D8); `release_unreleased` is deleted (D9) |
| `src/core/executor/mod.rs` | `Win32Runner::step` and the `Text` arm read the held set (D8) |
| `src/core/executor/paste.rs` | `Desk::held_modifiers`, `press(keys, release)`, the wait and `MODIFIER_LIMIT` gone, `modifiers_since` gone, the post-clipboard check, the enumeration test (D9) |
| `src/core/executor/testing.rs` | `FakeDesk`: `with_held_modifiers`, `press_calls`, `last_release`, and the removal of `modifier_down` with its `DeskCall::ModifierDown` (D9, item 2) |
| `src/config/loader.rs` | the `PressKey` combination branch and its cap error (D7) |
| `src/engine/testing.rs` | `Step.fired: Vec<Fired>`, `Step.held`, `expect_held`, `check_output_isolation`, the two wrap steps, the two scan steps, `mask_window`, `advance_ms`'s mask (D5, D6, D11, D12) |
| `src/engine/scenarios.rs` | the new scenarios and the one flipped test (D5, D6, D11; section 7) |
| `src/engine/properties.rs` | the `.fired` reads (`:646`, `:694`, `:720`, `:730`, `:844`, `:846`, `:850`) map the actions out of `Fired` (D12) |
| `src/bench.rs` | rows R21m, R22m, R22h, R23, R23w; the hand-built `Decision`s carry `Fired` (section 8) |
| `README.md`, `CHANGELOG.md`, `src/config/default_config.ron` | the Breaking note, the `PressKey("Ctrl+S")` row, the comment on `Shift+CapsLock` if M6 changes it (section 9) |
| `book/src/config/actions.md`, `keys.md`, `triggers-conditions.md`, `known-issues.md`, `errors.md` | the config reference for the new behaviour and the closed known issues (section 9) |
| `book/src/roadmap.md`, `audit.md`, `architecture.md` | item 3.1's status, the follow-up rows, KS-19's status line, KS-12's "not covered" sentence, the input-module paragraph (section 9) |
| `src/hook/main_thread.rs` | `take_due_timer` passes the env to `on_timer` (`:908-918`) and the drain calls it (`:836-858`); it is no longer in the "not changed" row below (N-1) |
| `src/hook/keyboard_hook.rs` | the test's `timer` closure passes an env to `on_timer` (`:528`); the file is in no row today (N-1, N-5) |
| `src/scan.rs`, `src/logging/counters.rs`, `src/logging/mod.rs` | **not changed**: the scans read code and already list `src/platform/input.rs` (`src/logging/mod.rs:383`); no new counter (D14) |
| `src/core/executor/runs.rs`, `src/config/schema.rs`, `src/config/parsing.rs`, `src/data/key_spec.rs`, `src/data/key_combination.rs`, `src/data/binding.rs` | **not changed**: the drain hands the whole `Decision` to `carry_out` (`src/hook/main_thread.rs:850`); `runs.rs` calls the `Runner` trait, whose signatures do not change (`:166`, `:392`); the schema and `parse_key_list` are reused as they are |

## 6. Commits, in order

**Revision 2:** C2, C3, C5, C6, C7, C11, C16, C19, C20, C22 and C23 change as section `Revision 2` states; every other commit is unchanged.

**Revision 3 (N-1, N-2, N-3, N-7):** two commits are added between C4 and C5 - `C4a` (the I-2 scenario, red) and `C4b` (the confirm read, green) - and C3, C4, C5, C7, C11, C16 and C23 change as section `Revision 3` states; see there.

**Red-first convention for this lane.** A `Tests:` commit leaves the tree compiling and the three gates green
except for its own new failures. Where a test needs an API or a field that does not exist yet, the `Tests:`
commit adds it as a **stub with the old behaviour**, named in the commit, so the red is a runtime assertion
with an exact text. Where a test would need a production signature to change, the `Tests:` commit keeps to
the API that exists and the **fix commit adds the pins that need the new signature**; each such case is named
below. The predicted red is the first failing assertion in declaration order under `--test-threads=1`; where
a commit has several, they are listed.

**C1 - `Tests: input: the wrap order of a batch, one test per term`** (`src/platform/input.rs`)

Stubs with the old behaviour: `RELEASE_ORDER`, `ReleaseSet` (complete, pure data), `wrap_into` (copies the
payload into `out`, returns its length), `wrapped_len` (returns `payload_len`), `wrapped_strokes` (the
payload as a `Vec`). Tests: `a_wrapped_batch_of_left_with_lalt_held_is_e8_release_payload_restore_e8`,
`a_wrapped_batch_without_alt_or_win_has_no_mask_pair`, `a_release_of_two_modifiers_goes_out_in_release_order_and_comes_back_in_reverse`,
`wrapped_len_equals_what_wrap_into_writes`, `the_release_order_is_the_engine_sided_order`.

Predicted red:

```text
assertion `left == right` failed: (Left, {LAlt}) wraps to 8 strokes
  left: 2
 right: 8
```

The two-modifier test fails the same way with `right: 12`, and `wrapped_len_equals_what_wrap_into_writes`
with `left: 2`, `right: 8`. The two tests whose term the stub already satisfies stay green, which is what
makes them the "one test per term" pins.

**C2 - `Input: wrap a batch in one SendInput, with the wrap marker`** (`src/platform/input.rs`,
`src/core/constants.rs`)

Implements `wrap_into`

**Revision 2 (I-4):** the two pins that break in this commit are named with their new values; see section `Revision 2`, entry I-4., `wrapped_len` and `wrapped_strokes` (D3), `BATCH_CAPACITY` 40, the size pin
`<= 256`, `Stroke::with_wrap` and `input_of` writing `wrap_sentinel()` for a wrapped stroke;
`constants.rs` gains `WRAP_BIT`, `wrap_sentinel`, `is_wrap_event` and the bit mask in
`is_injected_event` (D4). The mask pair is `MENU_MASK_VK` (`src/core/constants.rs:48`); no new key.

**C3 - `Tests: engine: the held set and the Q1 (b) release rule`** (`src/engine/mod.rs`, `keys.rs`,
`modifiers.rs`, `gestures.rs`, `src/hook/keyboard_hook_callback.rs`, `src/engine/testing.rs`)

Mechanical adaptation, no rule:

**Revision 2 (I-2, I-3, I-7, I-8):** the harness API and the eight acceptance scenarios land here, with the I-2 and I-3 scenarios, `on_timer`'s `env` parameter and `check_release_rule`; the predicted red is in the harness's shape; see section `Revision 2`. `Fired`, `Decision.held`, `fire: Vec<Fired>` with
`release: ModifierSet::EMPTY`, `ModifierSet::of` as `pub(crate) const fn`, `intersection` and `of_keys`
(both returning `EMPTY`), `carry_out` destructuring `held` and iterating `fired.action`, `push_step`
mapping `Fired` to its action. Adds the acceptance scenarios of section 7, rows 1 to 6, each reading
`decision.held.codes()` and `fired.release.codes()`.

**Revision 3 (N-1, N-2, N-3, N-7):** this commit's file list is the table of entry N-1, `on_timer`'s `env` parameter moved to `C4b`, and the block below is superseded by the harness-shape red `scenario: down J at +0 ms: expected the held set [VIRTUAL_KEY(164)], got []` and `scenario: repeat LAlt at +500 ms: expected the held set [VIRTUAL_KEY(164)], got []`, the other seven acceptance scenarios failing as the first does - no `assert_eq` shape and no I-2 line; see section `Revision 3`, entries N-1, N-2, N-3 and N-7.

Predicted red:

```text
assertion `left == right` failed: the held set of an Alt+J key-down with LAlt down in Windows
  left: []
 right: [VIRTUAL_KEY(164)]
```

**C4 - `Engine: Decision carries the held set and the per-action release`** (`src/engine/mod.rs`,
`keys.rs`, `modifiers.rs`, `gestures.rs`)

**Revision 3 (N-1):** two commits follow this one before C5: `C4a` adds the I-2 scenario and is red, `C4b` adds `on_timer`'s `env` parameter and the confirm read and is green; see section `Revision 3`, entry N-1.

Implements `sided_down_in_windows`, `holds_in_windows`, `intersection`, `of_keys`, `own` in `Press` and
`DueHold`, `Released::fired: Option<Fired>`, the T2 own-key adjustment and the per-fire-site `release`
(D1, D2).

**C5 - `Tests: hook: carry_out wraps every key action of a decision`**
(`src/hook/keyboard_hook_callback.rs`)

`carry_out_wraps_a_press_whose_firing_releases_lalt` builds

**Revision 2 (I-5, M-12):** the decision is masked, the assertions are one batch of 8 strokes, and the mask-before-actions order is pinned here; see section `Revision 2`, entries I-5 and M-12. the `Decision` by hand, as R22 does
(`src/bench.rs:862-876`), and reads `input::recorded()`;
`carry_out_sends_each_wrapped_action_in_its_own_batch` fires two wrapped actions with different release sets.

Predicted red:

```text
assertion `left == right` failed: the batch of (Left, {LAlt}) is 8 strokes
  left: 2
 right: 8
```

and, for the second test, `assertion `left == right` failed: two wrapped actions are two batches` with
`left: 1`, `right: 2`. `carry_out` destructures `held` (the completeness check its destructure without
`..` gives) and reads `Fired::release` for the wrap; `held` itself is read by the harness's isolation
check and by the acceptance scenarios, which is why the engine fills it only when a wrapped action fires (D1).

**Revision 3 (N-7):** the block above is superseded by `left: 4` and `right: 8` - at C5 `carry_out` is still the unwrapped sender and the decision is masked, so the recorded batch is the mask pair plus the two payload strokes; see section `Revision 3`, entry N-7.

**C6 - `Hook: carry_out releases and restores around each key action`**
(`src/hook/keyboard_hook_callback.rs`; docs of section 9 for the Breaking note, `actions.md`, `keys.md`,
`known-issues.md` rows 30, 35, 68, 75, `roadmap.md` status)

A wrapped action flushes the pending batch

**Revision 2 (I-5, I-6):** the mask is consumed by the first wrapped batch, and `book/src/config/actions.md:175` is carried here; see section `Revision 2`, entries I-5 and I-6., builds its own with
`Batch::push_wrapped(payload, release, mask)` and sends it; an unwrapped action keeps today's sharing. The
decision's `mask` joins the first batch the decision sends, as lane 4 does. The mask-retry loop of
`carry_out` (`src/hook/keyboard_hook_callback.rs:334-339`) stays and is **unreachable** at
`BATCH_CAPACITY = 40` for a decision that fires one action: the cut says so rather than removing it, as lane
4's note 4 asks.

**C7 - `Tests: engine harness: batches reach the modelled OS, and the isolation check`**
(`src/engine/testing.rs`, `src/engine/properties.rs`)

Adds `Step.fired: Vec<Fired>`

**Revision 2 (I-2, I-7, I-8):** this commit keeps only the isolation check, the two wrap steps, the scan steps, `mask_window`, the `properties.rs` mapping and the end-to-end missed-key-up pin; the harness API and the release oracle moved to C3; see section `Revision 2`., `Step.held`, `expect_held(&[VIRTUAL_KEY])`, the real
`check_output_isolation`, the two wrap steps `daemon_injects_release_up` and
`daemon_injects_restore_down` (stub: apply the event unconditionally, no engine call), the two scan steps
`down_with_scan`/`up_with_scan` (complete, no rule), `Scenario::mask_window` (not read yet), and maps
the `.fired` reads of `properties.rs`. The isolation check's message is fixed here:
`"{label}: {vk:?} is down in the modelled Windows at the payload key-down"`.

**Revision 3 (N-1, N-3):** `C4b` precedes this commit, so the end-to-end pin `a_missed_key_up_before_a_hold_timer_leaves_nothing_down` is green here and the red above is this commit's only red; see section `Revision 3`, entries N-1 and N-3.

Predicted red, from the new scenario `an_alt_j_press_key_sends_left_with_no_modifier_down`:

```text
scenario: down J at +0 ms: VIRTUAL_KEY(164) is down in the modelled Windows at the payload key-down
```

**C8 - `Engine harness: apply the batch before the event, and check isolation`**
(`src/engine/testing.rs`)

Applies the strokes of every wrapped `Fired` to `env.os_down` before the event, through the real
`wrap_into`, and feeds the wrap-marked modifier events to `Engine::on_injected` (D4a). The harness does not
call `input::Batch`: `wrap_into` is the single rule (D12).

**C9 - `Tests: engine: a restore the engine does not hold is dropped`** (`src/engine/scenarios.rs`,
`src/engine/testing.rs`)

Adds `Engine::on_injected` as a stub (applies `track_injected` and returns `false`), and the scenario
`a_restore_of_a_modifier_the_user_released_is_dropped`: `down("LCtrl")`, `up("LCtrl")`,
`daemon_injects_restore_down("LCtrl")`. The step asserts its own outcome, so the red is the step's message:

```text
the restore of LCtrl must be dropped: the engine does not hold it
```

`a_restore_of_a_modifier_the_user_still_holds_is_passed` is green before and after.

**C10 - `Hook: the wrap marker and the restore guard`** (`src/engine/mod.rs`,
`src/hook/keyboard_hook_callback.rs`)

Implements `on_injected` (D4a) and the adapter's branch. Adds the adapter test that needs the branch:
`a_wrap_restore_the_engine_does_not_hold_is_dropped_by_the_callback`, through the injected helper at
`src/hook/keyboard_hook_callback.rs:957-972`.

**C11 - `Tests: engine: one menu mask per Alt or Win press`** (`src/engine/scenarios.rs`,
`src/engine/testing.rs`)

Renames `swallowed_repeats_and_key_up_while_win_is_held_are_masked`

**Revision 2 (M-10):** the prose names both expectation changes and the red attributes each line to its test; see section `Revision 2`, entry M-10. (`src/engine/scenarios.rs:6118`) to
`only_the_first_swallowed_event_of_a_win_press_is_masked` and turns its `up("Q")` expectation into
`expect_unmasked()`; adds `a_held_win_with_three_swallowed_repeats_asks_for_one_mask`; replaces
`check_mask_rule`'s oracle with the per-press window and the message
`"{label}: mask {masked}, the per-press rule says {want} (suppressed {suppressed}, the mask window is open {window})"`.

Predicted red:

```text
scenario: up Q at +500 ms: expected no menu mask, got one
scenario: repeat Q at +500 ms: expected no menu mask, got one
```

and, in every scenario that turns `check_mask_rule` on and masks twice in one press,
`<label>: mask true, the per-press rule says false (suppressed true, the mask window is open false)`.

**Revision 3 (N-7):** the block above is superseded by the two lines M-10 attributes - `scenario: up Q at +500 ms: expected no menu mask, got one` and `scenario: repeat Q at +1000 ms: mask true, the per-press rule says false (suppressed true, the mask window is open false)` - and there is no `repeat Q at +500 ms` line; see section `Revision 3`, entry N-7.

**C12 - `Engine: the mask window, one mask per press`** (`src/engine/mod.rs`)

Implements `mask_window`, `note_mask_window` and `mask_if_swallowed_in_window` (D5).
`alt_or_win_down_in_windows` (`src/engine/keys.rs:291-298`) keeps its callers: it is the second half of the
rule and the source of the held set's Alt and Win members.

**C13 - `Tests: engine: a Tap and a Hold on a passed lone Alt or Win mask`**
(`src/engine/scenarios.rs`, `src/engine/testing.rs`)

Removes the harness assert `assert!(!decision.mask, "a timer has no event to mask")`
(`src/engine/testing.rs:693`) and makes `advance_ms` record `masked: Some(true)` when a timer decision asks
for a mask. Adds, in this order, `a_tap_on_a_passed_lone_alt_masks_at_its_key_up`,
`a_hold_on_a_passed_lone_alt_masks_when_it_fires` and
`a_double_taps_first_tap_on_a_passed_lone_alt_stays_unmasked` (the third is green before and after: it is the
pin that a `DoubleTap`'s first tap stays a real lone tap).

Predicted red:

```text
scenario: up LAlt at +0 ms: expected the menu mask, got none
scenario: advance 250 ms to +250 ms: not a key event, nothing to mask
```

**C14 - `Engine: known issue 66, the mask for a Tap and a Hold`** (`src/engine/mod.rs`; docs of section 9
for known-issues row 66, `triggers-conditions.md` 11.8, the roadmap's Phase 1 manual check 10 and audit
KS-12's "not covered" sentence)

Implements the two gesture sources and rewrites `Decision::mask`'s doc (D6). `a_hold_timer_never_masks`
(`src/engine/scenarios.rs:6358`) keeps its assertions and narrows its comment.

**C15 - `Tests: config: PressKey accepts a combination`** (`src/config/loader.rs`)

Tests on the API that exists: `PressKey("Ctrl+S")` loads; `PressKey("Ctrl+Bogus")` fails with
`unknown key "Bogus" in combo "Ctrl+Bogus"`; `PressKey("Ctrl+")` fails with
`empty segment in combo "Ctrl+" (stray '+'?)`; nine distinct keys fail with the cap text.

Predicted red:

```text
PressKey("Ctrl+S") loads
assertion `left == right` failed
  left: "PressKey: unknown key \"A+B+C+D+E+F+G+H+I\""
 right: "PressKey: a combination may name at most 8 keys, got 9"
```

**C16 - `Actions: PressKey combination on the fast path`** (`src/core/windows_actions.rs`,
`src/config/loader.rs`, `src/platform/input.rs`; docs of section 9)

Adds `PressKeys`

**Revision 2 (I-6, M-5, M-8):** `book/src/config/actions.md:173` and `:174` are carried here, `send_combo` and the two exhaustive matches land here, and the CHANGELOG line for the newly accepted form goes here; see section `Revision 2`., `BindAction::PressCombo`, `FastAction::PressCombo`, `keys()`,
`releases_held_modifiers` (D15), `combo_strokes_into`, `Batch::push_combo`, the loader branch and the cap
error (D7). Adds the pins that need the new type: `press_keys_is_at_most_24_bytes`,
`batch_push_combo_writes_what_combo_events_writes`, `a_press_combo_of_ctrl_s_presses_ctrl_then_s`, and the
`releases_held_modifiers` arms.

**Revision 3 (N-1):** `releases_held_modifiers` itself moved to C3, the first commit that calls it; this commit keeps only the `PressCombo` variant and its arm; see section `Revision 3`, entry N-1.

**C17 - `Tests: executor: the held set of a step and of the Text action`** (`src/platform/input.rs`)

Adds `held_release_set` as a stub returning `ReleaseSet::EMPTY`, `os_key_down` (the test build is
`unreachable!`), and `held_release_set_reads_the_eight_sided_codes` with a fake reader.

Predicted red:

```text
assertion `left == right` failed: the release set of {LCtrl, LAlt} held
  left: []
 right: [VIRTUAL_KEY(162), VIRTUAL_KEY(164)]
```

**C18 - `Executor: macro steps and Text release and restore held modifiers`**
(`src/platform/input.rs`, `src/data/sequence.rs`, `src/core/executor/mod.rs`; docs of section 9 for
`actions.md` 13.10, 14.6 and 14.7 and known-issues rows 30, 35, 68 and 75)

Implements `held_release_set`, gives `run_step`, `type_text`, `press_key` and `press_combo` the release
parameter, reads the set in `Win32Runner::step` and in the `Text` arm, and moves the test at
`src/data/sequence.rs:459` to `type_text` with an explicit set. Adds the pins that need the new signatures:
the `Text` batch with `{LCtrl, LAlt}` held (one `SendInput`, the E8 pair before the Alt release and after
its restore, the same modifiers down afterwards) and the two `Combo` units (`Combo("Ctrl+S")` with
`{LCtrl, LAlt}` held never has Alt down at the S key-down; `Combo("Ctrl+S")` with Shift held sends Ctrl+S).

**C19 - `Tests: input: a short batch is repaired`** (`src/platform/input.rs`)

Adds `owed_key_ups` as a stub

**Revision 2 (I-1):** a fifth case is added - a batch cut after its restore key-down owes nothing; the predicted red is unchanged; see section `Revision 2`, entry I-1. returning 0 and the tests over the pure function: `[LAlt up, Left down,
Left up, LAlt down]` cut after 2 strokes owes the key-up of Left; cut after 1 stroke owes nothing; cut after
3 strokes owes nothing; a full batch owes nothing.

Predicted red:

```text
assertion `left == right` failed: a batch cut after 2 of 4 strokes owes the key-up of Left
  left: 0
 right: 1
```

**C20 - `Input: repair a short batch on both senders`** (`src/platform/input.rs`)

Implements `owed_key_ups`

**Revision 2 (I-1):** the two sender pins force a cut inside the payload and a cut after the restore key-down; see section `Revision 2`, entry I-1. and calls it from `send_counted` and `send_strokes` (D10). Adds the pins that
need the senders: `a_short_hook_batch_is_followed_by_its_repair` and
`a_short_executor_batch_is_followed_by_its_repair`, both through the `force_sent` seam
(`src/platform/input.rs:620-670`), which is how a short count is produced without `SendInput`.

**C21 - `Tests: paste: the keystroke wraps, the wait is gone`** (`src/core/executor/paste.rs`,
`src/core/executor/testing.rs`)

Adds `press_calls()` and `last_release()` to `FakeDesk` and the test
`a_paste_with_a_modifier_held_sends_its_keystroke_at_once`: `FakeDesk::new().with_modifiers(&[true])`
(`src/core/executor/testing.rs:274`), one `advance`, then the press count.

Predicted red:

```text
assertion `left == right` failed: a paste with a modifier held sends its keystroke at once
  left: 0
 right: 1
```

**C22 - `Paste: release and restore around the keystroke, no modifier wait`**
(`src/core/executor/paste.rs`, `src/core/executor/testing.rs`, `src/data/sequence.rs`; docs of section 9
for `actions.md` 13.11 and 14.5 and known-issues row 98)

Implements D9:

**Revision 2 (I-4):** `SIDED_MODIFIERS` is deleted here; see section `Revision 2`, entry I-4. `Desk::held_modifiers`, `press(keys, release)`, the wait and `MODIFIER_LIMIT` and
`modifiers_since` gone, the post-clipboard check without the modifier term, `release_after`,
`sequence::release_unreleased` and `input::unreleased_keys` deleted, `FakeDesk::with_held_modifiers`, the
enumeration test at `src/core/executor/paste.rs:1093-1100` updated. Adds the pins that need the new signature:
the wrapped paste batch with `{LCtrl, LShift}` held, and the same modifiers down after it.

**C23 - `Tests: engine: AltGr's fake left Ctrl`** (`src/engine/mod.rs`, `src/engine/keys.rs`,
`src/engine/testing.rs`, `src/engine/scenarios.rs`)

Mechanical, no rule: `KeyEvent.scan_code`

**Revision 2 (M-6):** two adapter tests pin the `scanCode` copy, one of them red in this commit; see section `Revision 2`, entry M-6. and `with_scan_code`, `KeyState.fake` always `false`,
`is_fake` always `false`, the adapter's `key_event`/`decide_event`/`track_injected` taking the scan code,
the two harness steps `down_with_scan`/`up_with_scan`. Adds `an_altgr_fake_lctrl_does_not_fire_ctrl_alt_q`
(`down_with_scan("LCtrl", 0x21D)`, `down("RAlt")`, `down("Q")`, `expect_nothing_fired()`),
`a_real_lctrl_and_ralt_still_fire_ctrl_alt_q` (green before and after) and
`a_press_key_under_altgr_leaves_the_same_modifiers_down` (green before and after: it pins that the held set
keeps the fake LCtrl).

**Revision 3 (N-3):** this commit has a second red, M-6's adapter test: `the fake LCtrl must not fire Ctrl+Alt+Q, but 1 batch(es) were sent`; `down_with_scan` labels its step `down {key} at {clock}` like `down`, which is what makes the red above producible; see section `Revision 3`, entry N-3.

Predicted red:

```text
scenario: down Q at +0 ms: expected to fire [], fired [PressKey(VIRTUAL_KEY(27))]
```

**C24 - `Engine: AltGr's fake left Ctrl stops matching and stays in the held set`**
(`src/engine/mod.rs`, `src/engine/keys.rs`; docs of section 9 for `keys.md` 6.6, the roadmap's new feature
2 AltGr line and the Breaking note)

Implements `fake`, `is_fake`, the matching exclusion and the held-set inclusion (D11).

**C25 - `Bench: rows R21m, R22m, R22h, R23 and R23w`** (`src/bench.rs`)

Adds the five rows of section 8 and the `Decision`/`Fired` literals they build. No gate of R1, R2 or R3
changes.

## 7. Acceptance mapping

**Revision 2 (I-2, I-7, I-8):** row 1's pins and the harness row change, and a row for a missed key-up before a timer decision is added; see section `Revision 2`.

**Revision 3 (N-1, N-2, N-3):** the missed-key-up row is pinned by `C4a` and `C4b` rather than by C3, and rows 1 and 3 name the release oracle with the scenarios that turn it on; see section `Revision 3`.

Every acceptance line of the lane's `spec.md`, and where the cut pins it.

| Spec acceptance | Pinned by | Commit |
|---|---|---|
| Scenario: the held and release set for `Alt+J -> PressKey("Left")`, an `LCtrl` `Hold(300) -> Escape` at the timer, an `LCtrl` `Tap(200) -> Escape` at the key-up, an `LShift` `DoubleTap -> ToggleCapsLock` at the second key-down, the Ctrl+Shift waiting Tap at the C key-down, a `block_default: true` modifier (not in the set), a modifier found held by the main thread's read (in the set), and `allow_extra_modifiers` with Shift held keeping Shift | eight scenarios reading `decision.held.codes()` and `fired.release.codes()` through `expect_held` | C3, C4 |
| The same, for the waiting Tap: the spec says `scenarios.rs:4654` "flips" | **no assertion of `a_waiting_tap_of_a_passing_ctrl_shift_double_tap_fires_with_ctrl_down_in_windows` changes.** Its `expect_down_in_windows("LCtrl")` (`src/engine/scenarios.rs:5448`) still holds, because the batch releases LCtrl, sends Escape and restores LCtrl before the step ends. What changes is the comment and the new `check_output_isolation` that now applies to it | C7, C8 |
| Harness, over every scenario that fires a key action: no modifier down at a payload key-down that the payload does not name and Q1 does not keep; the same modifiers after the batch; `check_nothing_stuck` | `check_output_isolation` plus `check_nothing_stuck` (`src/engine/testing.rs:330`) | C7, C8 |
| Unit: `(Left, {LAlt})` builds `E8 down, E8 up, LAlt up, Left down (ext), Left up (ext), LAlt down, E8 down, E8 up` | `a_wrapped_batch_of_left_with_lalt_held_is_e8_release_payload_restore_e8` | C1, C2 |
| Unit: `Combo("Ctrl+S")` with `{LCtrl, LAlt}` held never has Alt down at the S key-down; `Combo` with Shift held is Ctrl+S; `ToggleCapsLock` and `Media` follow items 2 and 3 | the two `Combo` units; `ToggleCapsLock` and `Media` keep their unwrapped output, pinned by `releases_held_modifiers` and by the recorded batch of a `Media` firing | C16, C18 |
| Scenario: a physical LCtrl key-up decided before the daemon's restore of LCtrl leaves LCtrl up in Windows | `a_restore_of_a_modifier_the_user_released_is_dropped` and its passing twin | C9, C10 |
| Scenario: the AltGr fake LCtrl (scan `0x21D`) with RAlt held and a `PressKey` fired leaves the same modifiers; `LCtrl (0x21D) down, RAlt down, Q down` does not fire `Ctrl+Alt+Q`, while a real Ctrl+Alt+Q still does | the three AltGr scenarios | C23, C24 |
| Unit: the executor's held-set function, with a fake key reader | `held_release_set_reads_the_eight_sided_codes` | C17, C18 |
| Unit: through the `Text` action's entry with `{LCtrl, LAlt}` held, one `SendInput` with the wrapped Unicode records and the same modifiers after it | the `Text` batch unit over `type_text` | C18 |
| Unit: a `Paste` through `Desk::press` with `{LCtrl, LShift}` held sends one batch that releases, presses and restores, and no longer waits | `a_paste_with_a_modifier_held_sends_its_keystroke_at_once` and the wrapped paste batch unit | C21, C22 |
| Scenario: a held Win with three swallowed repeats asks for one mask; the `LWin` `Tap` and `LAlt` `Hold` cases ask for the mask; a `DoubleTap`'s first tap does not | `a_held_win_with_three_swallowed_repeats_asks_for_one_mask`, the flipped test, and the three Q3 scenarios | C11, C12, C13, C14 |
| Unit: `PressKey("Ctrl+S")` loads and builds its batch; `PressKey("Ctrl+Bogus")` fails with the loader's text | the loader tests and `a_press_combo_of_ctrl_s_presses_ctrl_then_s` | C15, C16 |
| Scenario and property: all engine tests and the 10,000-script net stay green apart from the named flips | the whole lane; the named flips are the renamed `swallowed_repeats_and_key_up_while_win_is_held_are_masked` and the removal of the harness assert at `src/engine/testing.rs:693` | C3 to C24 |
| Bench: R1-R18, the R19 family and R21/R22 within the CLAUDE.md rules; R1, R2 and R3 must not move; new rows R22m, R22 with held `{LAlt}`, R23 | section 8 | C25 |
| Manual checks | section 10 | - |
| Gate green | every commit runs `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings` and `cargo test --locked` | C1 to C25 |

## 8. Bench plan

**Revision 2 (I-2, I-5, M-11):** R3's anchor is `src/bench.rs:609`, R22m stays one call, and the timer path's read is stated as off the hook path; see section `Revision 2`.

**Revision 3 (N-4):** R2 and R3 build one `Fired` each and pay one `u32` store for `Fired::binding`; R1 fires nothing; the gate over R1, R2 and R3 stands.

**Run.** `$env:KS_BENCH_OUT='<file>'; cargo test --release --locked --lib bench::latency_bench -- --ignored --exact --test-threads=1`,
three runs per tree, in one session, as CLAUDE.md asks. The rows are counted apart and never as passes.

**Control trees.** P = `a3eea5a` (the lane's parent, master with lane 4 merged). H = the lane's bench commit
C25. There is no N tree: the lane adds work to the wrapped path and removes work from the mask path, so there
is no single removed line to isolate. The new rows cannot run on P at all - they call `wrap_into`, which P
does not have - so their gates are stated inside H, against H's own rows.

**The rows that exist on both trees.** R1, R2 and R3 are engine rows (`src/bench.rs:20-30`): R1 types letters
only, R2 fires `SwitchLanguage`, R3 times the F13 `DoNothing` `Hold` (`src/bench.rs:585-620`). None of them
fires a wrapped action, so the engine does not compute `held` (D1) and the only added work on their paths is
the mask window's one branch (D5). **Gate: R1, R2 and R3 must not move** - H p50 and mean within the bench's
0.1 us quantum of P. A breach is a defect, not a justification. The R4, R12, R19 and R21/R22 families keep
their standing gates (`<orch>/p2-2.2-timers/cut.md` D10, `<orch>/p2-2.3-control-window/cut.md` D14,
`<orch>/p2-2.4-watchdog/cut.md`, `<orch>/p2-2.5-latency-trim/cut.md` D13, and lane 4's
`H R22 p50 <= P R22 p50 + H R21 p50`); the adapter rows pay the one AND of D4, expected at 0.0 us against
the 0.1 us quantum.

**New rows (C25), all in `src/bench.rs`.**

| Row | What it times | Kind |
|---|---|---|
| R21m | the build half of the masked wrapped batch through `input::build_records`: `Batch::new()`, `push_wrapped(&[Left down, Left up], {LAlt}, true)`, the 40-slot buffer, the eight `input_of` writes and the slice over them, with no `SendInput` - the twin of R21 (`src/bench.rs:830-843`) | evidence; its gate is R22m |
| R22m | `carry_out` of `Decision { mask: true, held: {LAlt}, fire: [Fired { action: PressKey(VK_LEFT), release: {LAlt} }] }`, drained outside the timing like R22 (`src/bench.rs:862-876`) | **gate** |
| R22h | `carry_out` of the same decision with `release: ModifierSet::EMPTY` and `held: {LAlt}`: the decision carries a held set that its firing does not release (a `PressKey` whose trigger does not name LAlt, with `allow_extra_modifiers`), so the batch is R22's four records | **gate** |
| R23 | the keyboard callback of one plain daemon-injected modifier event, `VK_LCONTROL` key-down with the plain sentinel, timed like the R12m family (`src/bench.rs:772`) - the path the batches multiply | evidence, with a declared bound |
| R23w | the keyboard callback of one wrap restore the guard drops (`dwExtraInfo = wrap_sentinel()`, a modifier key-down the engine does not hold) | evidence, with a declared bound |

**Gates.**

```text
H R22m p50 <= H R22 p50 + H R21m p50
H R22h p50 <= H R22 p50 + 0.1 us
H R23  p50 <= H R12m p50 + 0.5 us
H R23w p50 <= H R23 p50 + 0.5 us
```

R22m's gate is lane 4's shape with the wrapped build row in place of R21: the wrapped carry-out may cost at
most the unwrapped carry-out plus the build of its own records. R22h isolates the cost of carrying a held set
that releases nothing, which is why its bound is the quantum. R23 and R23w are evidence: their bounds are
declared here so that a breach is a defect rather than a surprise, and they are not gates of the lane's
acceptance. A cut that sets a new latency bound probes it with a diagnostic row first; R21m is that probe for
R22m.

**The evidence for the per-press mask is not a bench row.** No bench calls `SendInput`, so the count of
injected events per held press is the scenario `a_held_win_with_three_swallowed_repeats_asks_for_one_mask`
(one mask for three swallowed repeats and a key-up, where the old rule sent four) plus the recorded batch
lengths of the wrapped decisions. The wrap's own E8 pairs are not masks and are not counted by the window
(D5): a held Alt press that fires one wrapped action injects one mask plus that batch's pairs.

## 9. Docs and book sync, resolved to the current tree

**Revision 2 (I-6, M-8, M-11, M-12):** four `actions.md` rows are added, one CHANGELOG line, seven anchors are corrected, the `architecture.md:26` row change is described, the fifth roadmap row is excluded, and the mask-before-actions row is closed with its two pins; see section `Revision 2`.

Every change visible in the config or to users, with the line it lands on at `a3eea5a`. The spec's own doc
list cites an older tree; the current anchors are in the first column. Nothing here is a hidden behaviour
change: each row names the commit that carries it.

| File and current anchor | What changes | Commit |
|---|---|---|
| `CHANGELOG.md:12` (`## [Unreleased]`) | **Changed, Breaking:** key output no longer combines with the modifiers Q1 releases, with the two examples (`Ctrl+Alt+L -> PressKey("L")` types `l`; `Alt+J -> PressKey("Left")` sends Left); `PressKey("Ctrl+S")` accepted on the fast path (Q2); right Alt on an AltGr layout stops counting as Ctrl+Alt (Q9) | C6, C16, C24 |
| `CHANGELOG.md:14` (`### Added`) | nothing: the lane adds no config field (D18) | - |
| `CHANGELOG.md:365` (`### Changed`) | the menu mask key once per Alt or Win press; a `Tap` and a `Hold` on a passed lone Alt or Win ask for it | C12, C14 |
| `CHANGELOG.md:832` (`### Fixed`) | known issues 30, 35, 66, 68, 75 and 98, citing KS-19 and roadmap 3.1 | C6, C14, C18, C22 |
| `CHANGELOG.md:656` (the 1.3 entry; the spec cites `:499-503`) | the sentence that says such an output is sent with the modifier down is rewritten: the output now releases it | C6 |
| `README.md:121` | `PressKey(VIRTUAL_KEY)` gains `PressCombo(PressKeys)` beside it in the action list | C16 |
| `README.md:157` | the fast-action sentence gains `PressCombo` | C16 |
| `README.md:162` | the sentinel sentence gains the wrap marker and the restore guard | C10 |
| `README.md:296-297` | "Keys the daemon sends (`PressKey`, and `Key` and `Combo` in a macro)" gains the combination form | C16 |
| `README.md:333` | the AltGr sentence: right Alt no longer fires `Ctrl+Alt+...` on an AltGr layout (Breaking) | C24 |
| `README.md:380` | the `PressKey("<name>")` row: the combination form, the 8-key cap, and that the output releases the trigger's own modifiers | C6, C16 |
| `README.md:384` | the `Text` row: "Held modifiers combine with it until roadmap item 3.1 (KS-19)" becomes "releases every held modifier around the text and restores it" | C18 |
| `README.md:385` | the `Paste` row: "Waits until no modifier is held (at most 3 s, then it is skipped)" becomes "releases the held modifiers around the keystroke and restores them" | C22 |
| `README.md:409` | the `Ctrl+Alt+L -> PressKey("L")` example: the application now receives `l` | C6 |
| `README.md:997` (`## Known Limitations`) | the KS-19 limitation is closed; the restore-race residual is named | C6, C10 |
| `src/config/default_config.ron:261-262` | no syntax change (D18); the comment on the `Shift+CapsLock` binding gains a line only if M5 shows a difference (D13) | C6 |
| `book/src/config/actions.md:38` (13.1) | the section's rule table gains the wrap: what a fast key action releases, in one `SendInput` | C6 |
| `book/src/config/actions.md:65` | the KS-19 known-issue note becomes a fixed note with the new behaviour and the `allow_extra_modifiers` example | C6 |
| `book/src/config/actions.md:68` | the menu-mask note: once per Alt or Win press, plus the `Tap` and `Hold` cases of Q3 | C12, C14 |
| `book/src/config/actions.md:72` | the sentinel rule: the wrap marker and the restore guard | C10 |
| `book/src/config/actions.md:165` (13.5 `PressKey`), `:176`, `:177` | the combination form, the 8-key cap and its error text, and that the output releases the trigger's own modifiers | C16 |
| `book/src/config/actions.md:271` (13.10), `:290` | the `Text` KS-19 warning becomes the new rule: every held modifier is released and restored around the text | C18 |
| `book/src/config/actions.md:292` (13.11), steps `:318`, `:323`, `:324`, `:332`, `:353` | step 3 (the wait) goes, step 8 loses the modifier term, step 9 sends the wrapped keystroke, the worst case at `:332` loses its 3 s, and the held-modifiers note at `:353` becomes the new rule | C22 |
| `book/src/config/actions.md:427` (14.4), `:436` | the `Text` step's one-`SendInput` bullet gains the wrap | C18 |
| `book/src/config/actions.md:448` (14.5) | the `Paste` step's "waits for a released modifier" wording goes | C22 |
| `book/src/config/actions.md:457` (14.6), `:460` | `Key("...")` releases every held modifier; `Key("Ctrl+S")` stays an error | C18 |
| `book/src/config/actions.md:462` (14.7), `:469-474`, `:485` | `Combo` releases every held modifier first and restores it after; the KS-19 warning at `:485` becomes a fixed note | C18 |
| `book/src/config/keys.md:186-187` | the AltGr warning: the hook now reads `scanCode`, and the fake LCtrl no longer counts as Ctrl for matching while it stays in the held set | C24 |
| `book/src/config/keys.md:216` (6.8), `:229` | the KS-19 warning becomes the new rule for `PressKey`, `Key` and `Combo`; `PressKey("Ctrl+S")` is documented | C6, C16, C18 |
| `book/src/config/triggers-conditions.md:112-113` | the waiting-Tap note (row 75): the modifiers are released around the output | C6 |
| `book/src/config/triggers-conditions.md:125` (11.8), `:141` | the "Lone Win or Alt" warning: a `Tap` or `Hold` on a passed lone Alt or Win now asks for the mask; a `DoubleTap`'s first tap still does not, and `block_default: true` stays the workaround | C14 |
| `book/src/config/known-issues.md:74` (30), `:79` (35), `:134` (66), `:136` (68), `:143` (75), `:166` (98) | each row's status becomes **Fixed** with the lane's commit | C6, C14, C18, C22 |
| `book/src/config/known-issues.md` (new rows) | three rows for the declared residuals: the restore race (risk 1), a repair that is itself cut short (risk 4), the scan code under the daemon thread's layout (risk 7) | C10, C20, C24 |
| `book/src/config/errors.md:165` (rule 11), `:272` | rule 11 of the load-error table gains the two new `PressKey` texts beside `PressKey: unknown key "Foo"`; the counters row at `:272` is unchanged (D14) | C16 |
| `book/src/roadmap.md:703`, `:709-719` | item 3.1's status and its text: the modifier half is done | C6 |
| `book/src/roadmap.md:405` | Phase 1 manual check 10's expected result: no Start menu | C14 |
| `book/src/roadmap.md:423`, `:425` | the "Known issues until Phases 2 and 3" lines lose the entries this lane closes | C6, C14 |
| `book/src/roadmap.md:872` | new feature 2's AltGr acceptance moves here; the rest of the row stays | C24 |
| `book/src/roadmap.md:999-1003` | the Follow-ups rows: 66, 68, the mask per event and the mask-before-actions row are closed | C6, C12, C14 |
| `book/src/roadmap.md:1045` | the sentinel rule gains the wrap marker | C10 |
| `book/src/audit.md:379` | KS-12's "Not covered" sentence and KS-19's status line; status lines only, never the findings | C6, C14 |
| `book/src/architecture.md:24`, `:26`, `:30` | the module table: `constants.rs` gains the wrap marker, `input.rs` the wrap builder | C2 |
| `book/src/architecture.md:236` | step 5 (the sentinel check) gains the wrap marker and the restore guard, and "copies four fields" becomes five | C10, C24 |
| `book/src/architecture.md:251` | step 16 (carry-out) gains the per-action wrap | C6 |
| `CLAUDE.md` | principle 3 gains `wrap_sentinel()`; the orchestrator writes it, not the lane (Q-E) | - |

## 10. Manual checks

**Revision 2 (I-2):** M13 is added for a missed key-up before a timer decision; see section `Revision 2`, entry I-2.

A human runs these; no agent does. Each is an `#[ignore = "manual: <what a human checks>"]` test where a test
can express it, and `cargo test` never runs them.

| # | Check | Why it cannot be automated |
|---|---|---|
| M1 | `Alt+J -> PressKey("Left")` moves the cursor in Notepad, and no menu bar opens after Alt goes up | needs a real hook and `SendInput` |
| M2 | `Ctrl+Alt+L -> PressKey("L")` types `l` | the same |
| M3 | `LCtrl` `Hold(300) -> Escape` and the `LWin`/`LAlt` `Hold` of D6 open neither the Start menu nor a menu bar | the same; the spec's line names `LCtrl`, the meaningful case is the MENU key |
| M4 | the roadmap's Phase 1 manual check 10 (`book/src/roadmap.md:405`) opens no Start menu | the same |
| M5 | the template `Shift+CapsLock -> ToggleCapsLock` toggles caps under both "To turn off Caps Lock" settings; the setting is changed by hand, never by an agent | a system setting and a live hook |
| M6 | `Ctrl+J` held 2 s -> `Down` leaves nothing held in `osk.exe` | needs the on-screen keyboard |
| M7 | `RAlt+J` with AltGr held on the Russian layout leaves nothing stuck, and `Ctrl+Alt+Q` does not fire from AltGr alone | the scan code `0x21D` is not Microsoft-documented (D11) |
| M8 | a `Ctrl+Alt+N` macro with `Key("Enter")`, modifiers released mid-macro, leaves nothing stuck | a race between a human and the executor |
| M9 | `longest_callback_us` and `callback_over_budget` after `Alt+J` held 2 s, read before and after the lane | the counters of a live daemon |
| M10 | a physical key-up between a release and its restore leaves nothing stuck (D4 residual a) | a race only a human can produce |
| M11 | `PressKey("Ctrl+S")` on the fast path saves in Notepad while the trigger's own modifiers are held | needs a live hook |
| M12 | with Win held and a swallowed repeating key, the Start menu does not open, and the log's `menu_mask_short` stays 0 | needs a live hook |

## 11. Risks, residuals and follow-ups

**Revision 2 (I-1, I-2):** risk 3 is replaced by the timer path's read and its narrow residual, and risk 4 gains the one reading of the repair rule; see section `Revision 2`, entries I-1 and I-2.

**Risks.**
1. **The restore race (D4 residual a).** A physical key-down decided between the release and the restore makes
   the restore a second key-down, which Windows reads as an auto-repeat. Declared; a known-issues row.
2. **The guard's re-entry (D4 residual c).** A restore that arrives while the main state is borrowed is
   passed, which is the safe side: a passed restore is only ever sent for a modifier the engine believes
   Windows has down.
3. **A key-up the hook never saw (known issue 88).** The engine holds a modifier Windows has up; the next
   key-down's `clear_released_modifiers` (`src/engine/keys.rs:127`, its doc comment is `:120-126`) drops the flag, and nothing sticks.

**Revision 3 (item 1):** risk 3 gains its second form - a timer that fires before Windows applied a key-down decided in the same drain pass reads "up" and clears the flag, which loses that one release and never leaves a key down; see section `Revision 3`, item 1.
4. **A short batch inside a wrap.** D10 repairs it; a repair that is itself cut short leaves the key down.
   Declared, and the existing `menu_mask_short`/`key_press_short` counters report the first short batch.
5. **A short mask closes the window (D5).** That press gets no second mask.
6. **The frame grows.** `send_counted`'s buffer goes from 640 to 1600 bytes and `Batch` from 96 to about 256
   (D3); R22m measures the effect.
7. **The AltGr scan code.** `0x21D` is verified against AutoHotkey's source only; M7 is what confirms it on
   the owner's machine.

**Follow-ups.**

| ID | What | Owner |
|---|---|---|
| FU-I1 | repair a short hook-thread batch | **closed here**, C19 and C20, and extended from `send_counted` to `send_strokes` |
| FU-H1 | if M5 shows a lost or stuck Shift under "Press the SHIFT key", wrap `ToggleCapsLock` | a later lane |
| FU-H2 | if a manual check shows a menu opening after a wrapped output under a held Alt, let the wrap's E8 pairs close the per-press window | a later lane, with the owner's word |
| FU-H3 | `PressKeys::CAPACITY = 8` and `BATCH_CAPACITY = 40` are tied; raising one requires the other | the lane that next touches either |
| FU-I2 to FU-I8, FU-O3, FU-O4, FU-W1, FU-B1, FU-B2, FU-G1 | untouched; they keep the owners `<orch>/phase-3/follow-ups.md` names | as listed there |

## 12. Questions for the orchestrator

None blocks the lane; each carries the cut's recommendation.

| # | Question | Recommendation |
|---|---|---|
| Q-A | The spec says the Ctrl+Shift waiting-Tap scenario "flips" (`scenarios.rs:4654` at its tree). On `a3eea5a` no assertion of it changes, because the batch restores LCtrl before the step ends. Is the cut's reading right? | Accept it: the scenario keeps `expect_down_in_windows("LCtrl")` (`src/engine/scenarios.rs:5448`), gains `check_output_isolation`, and its comment and known issue 68 change. Correct the spec's parenthetical rather than the code |
| Q-B | The owner answered Q2 = yes without a key cap. The cut caps `PressKey` combinations at 8 keys with its own error text | Keep 8: it is what `BATCH_CAPACITY = 40` pays for (D3), and the error text is `PressKey: a combination may name at most 8 keys, got 9` |
| Q-C | Do the wrap's own E8 pairs count against the once-per-press mask? | No: they belong to the batch, not to the press (D5). The evidence reports one mask plus the batch's pairs; FU-H2 covers the change of mind |
| Q-D | The new bench rows cannot run on P, so their gates are stated inside H | Accept H-internal gates for R21m, R22m, R22h, R23 and R23w, and P-against-H only for the rows that exist on both trees, R1, R2 and R3 included |
| Q-E | The spec says the orchestrator updates CLAUDE.md principle 3 | The sentinel now has a second value, `wrap_sentinel()`, and `is_injected_event` masks bit 0 (D4). The orchestrator writes that into principle 3; the lane does not edit CLAUDE.md |

## 13. Cut readiness checklist

**Revision 2:** the checklist is re-run at the end of section `Revision 2`; items 1, 2, 4, 6, 8, 9, 10, 13, 15, 16, 17, 18, 19 and 20 change, the other seven do not, and no item is unticked.

**Revision 3:** items 15 and 19 are re-justified at the end of section `Revision 3` after N-1, N-2 and N-3; the other nineteen are unchanged.

Run against `.claude/agents/architect.md`; every item is ticked or marked N/A with its reason.

| # | Item | Verdict |
|---|---|---|
| 1 | Every cited KS issue read in `audit.md`, its scenario reproduced as a test or a manual check | **ticked.** KS-19 (the item's own), KS-12 (the mask), KS-08 (the hook budget, D16), KS-14 (a swallowed modifier is left alone, D1 and D4), KS-36 (scan codes, untouched here). Scenarios in sections 7 and 10 |
| 2 | Every book reference re-located to current `file:line`, or marked gone | **ticked.** Section 1 for code, section 9 for docs; none is gone |
| 3 | Goal, non-goals and later items that depend on this one | **ticked.** Section 2 |
| 4 | Every decision has a rationale and rejected alternatives | **ticked.** D1 to D18 and D4a |
| 5 | Owner decisions respected | **ticked.** Exact modifiers with `allow_extra_modifiers` (D2's `own`, the Q1 (b) examples); repeat defaults untouched (`repeats_by_default` gains `PressCombo => true`, like `PressKey`); RON unchanged (D18); `log` plus the file sink untouched (D14, D16); licence untouched |
| 6 | The thread is named for every new code path; nothing heavy in the LL callback | **ticked.** D16 and D17: the hook path gains no allocation, lock, `log::` or Win32 call; the executor reads the key state (D8, D9) |
| 7 | Install, uninstall and timers on the main thread or marshalled there | **N/A.** The lane installs no hook, window or timer, and touches no registration; `hook::installer` is not in the touch set |
| 8 | Every new `SendInput` path carries the sentinel; repeats and key-ups paired symmetrically | **ticked.** D3 and D4: `input_of` stays the only writer, the wrap marker is derived from the sentinel, and D10 repairs a short batch so that no key stays down |
| 9 | Sided and unsided modifiers handled consistently | **ticked.** D1 (`ModifierSet::SIDED`), D2 (`KeySpec::AnySide` contributes both sides), D7 (the `parse_key_list` codes), D11 (the fake LCtrl) |
| 10 | Reload, `swch off`/`on`, foreground change and shutdown during a pending gesture | **ticked.** D5 (`Engine::reset` opens the mask window for every reason), D2 (a gesture stores `own`, so a reload cannot lose it), D4 (the guard reads the engine, which a reset rebuilds) |
| 11 | Atomic orderings stated for new shared state; no new `static mut` | **ticked.** No new shared state: `Decision.held` travels in the value, `mask_window` is engine-local under `with_main`, the wrap marker is a constant |
| 12 | No new module cycle; logic sits in `engine` and is reachable by scenario tests | **ticked.** D4a puts the guard in the engine and D12 reaches it; `modifiers.rs` imports `KeySpec` from `data`, which the engine already depends on |
| 13 | Each API has its `windows` path, a feature-flag check, threading constraints, error handling and a doc link | **ticked.** Section 4 |
| 14 | Elevation, UIPI, pipe DACL and token inheritance considered | **ticked.** The lane adds one `GetAsyncKeyState` reader on the executor (D8); a failed read is "up", which can only drop a release. No new process, pipe or token. The manual checks run against the debug build or the signed install, as the lane's protocol says |
| 15 | Red-first: each fix is preceded by a test with an exact predicted red | **ticked.** Section 6, with the stub convention stated at its head |
| 16 | Tests run through `Engine::on_key`/`on_timer`, `Env` and a fake clock; nothing installs a hook or injects input | **ticked.** D12; `os_key_down` is `unreachable!` under test (D8), and the short-batch tests use the `force_sent` seam (D10) |
| 17 | Every test that needs real Win32 is `#[ignore = "manual: ...")]` and listed under Manual checks | **ticked.** Section 10 |
| 18 | Every commit passes fmt, `clippy -D warnings` and `test --locked`, except the declared red commit | **ticked.** Section 6's convention: a `Tests:` commit leaves the tree compiling, with only its own new failures |
| 19 | Commit order lets the branch be bisected; README, default config and CHANGELOG go in the commit that changes the meaning | **ticked.** Section 6 (C6, C14, C16, C18, C22 and C24 carry their docs) and section 9's commit column |
| 20 | Every acceptance line in the roadmap item maps to a test or a manual check | **ticked.** Section 7 |
| 21 | Every question has a recommendation | **ticked.** Section 12 |

**End of the cut.** Nothing in `<repo>` was changed by this document; the only file written is this one.

## Revision 2

Round-1 critique (`critique.md`, 793 lines: Critical 0 / Important 8 / Minor 12, verdict `CHANGES_REQUESTED`) and
the orchestrator's rulings (`rulings.md`) are answered here. The approved text of sections 1 to 13 above is **not
rewritten**: every decision, section and commit this revision changes carries a one-line pointer to this section,
and each entry below gives the new text or number that replaces the round-1 one. Everything was re-read at
`<repo>`, HEAD `a3eea5a` (master, clean); no file in the repository was changed, and the only file written is
this one.

**How to read an entry.** "Changes" names what is superseded; "New text" is what the developer implements, in
full, so that no rule exists in two versions. Every line number is the one at `a3eea5a`.

### I-1 - the repair rule has one reading (D10, C19, C20, section 11 risk 4)

**Changes.** D10's `owed_key_ups` doc comment; C19's test list; C20's two sender pins; section 11 risk 4.

**New text (D10).** The doc comment becomes:

```rust
/// The key-ups the first `sent` strokes of `strokes` still owe Windows: a
/// key-down that was inserted whose key-up lies later in the same `strokes`
/// slice and was not inserted. A key-down with no key-up anywhere in
/// `strokes` - the restore key-down of a wrapped batch, whose key-up is the
/// user's physical one - is never owed. Each owed key-up carries the marker
/// of the stroke it repairs.
pub(crate) fn owed_key_ups(strokes: &[Stroke], sent: usize, out: &mut [Stroke]) -> usize;
```

**New tests (C19, over the pure function; the stub returns 0).** The four round-1 cases stay and a fifth is
added:

| # | `strokes` | `sent` | Owed | Why |
|---|---|---|---|---|
| 1 | `[LAlt up, Left down, Left up, LAlt down]` | 2 | the key-up of Left | the payload key-down went in, its key-up did not |
| 2 | the same | 1 | nothing | only the release went in |
| 3 | the same | 3 | nothing | the payload's key-up went in |
| 4 | the same | 4 | nothing | a full batch owes nothing |
| 5 (new) | `[E8 down, E8 up, LAlt up, Left down, Left up, LAlt down, E8 down, E8 up]`, the wrapped `(Left, {LAlt})` batch of D3 | 6 | **nothing** | the batch is cut **after its restore key-down**; the strict reading ("a key-down that was inserted whose key-up was not") would owe the key-up of LAlt and leave Alt up for the rest of the press |

Case 5 is the one only the pairing reading produces. It is green under the stub, stays green under the
implemented rule, and goes red (`left: 1`, `right: 0`) if the developer implements the strict reading.

**Predicted red (C19), unchanged:** from case 1,

```text
assertion `left == right` failed: a batch cut after 2 of 4 strokes owes the key-up of Left
  left: 0
 right: 1
```

**C20's two sender pins** (`a_short_hook_batch_is_followed_by_its_repair`,
`a_short_executor_batch_is_followed_by_its_repair`, both through `force_sent`, `src/platform/input.rs:589`,
`:594`) force two cuts of the 8-stroke batch: `sent == 4`, where the repair sends exactly the key-up of Left,
and `sent == 6`, where the repair sends **nothing**.

**Section 11 risk 4** gains the reading: "a repair is owed only for a key-down whose key-up lies later in the
same batch; a restore key-down is never repaired, because its key-up is the user's physical one."

### I-2 - the timer path confirms its records with an OS read

**Changes.** D1, D4 (residual b), D4a, D17; section 4, section 5; C3, C4, C7; section 7, section 8,
section 10, section 11 risk 3.

**The critic's unverified point, settled by reading the tree.** Which `ResetReason` runs on which event, and
whether a stale `active` flag can survive it:

| Event | `ResetReason` and call site | What it does to the key records |
|---|---|---|
| keyboard input left this desktop (a session switch) | `ResetReason::InputLeft`, from `answer_input_signals` (`src/hook/main_thread.rs:877-905`, the reset at `:896-899`) | `Engine::reset` calls `keys.release_all()` (`src/engine/mod.rs:787-790`), which sets `active = [false; 256]` (`src/engine/keys.rs:209-212`) and asks the OS nothing. No stale flag survives. |
| the watchdog reinstalled the hook (a hook timeout) | `ResetReason::HookReinstalled`, from `MainState::hook_reinstalled` (`src/hook/main_thread.rs:399`, `reset_engine` at `:348-357`) | `keys.resync_from_os(env)` (`src/engine/keys.rs:181-207`): a full OS read. No stale flag survives. |
| `swch off` / `swch on` | `ResetReason::RemappingSwitched` (`src/hook/main_thread.rs:323`) | the same `resync_from_os` |
| a reload | `ResetReason::Reloaded` (`src/hook/main_thread.rs:344`) | no key record changes (`src/engine/mod.rs:786`) |
| **nothing**: a key-up the hook never saw (known issue 88, `book/src/config/known-issues.md:156`) | no reset | the flag stays true while Windows has the key up, and `Engine::on_timer` (`src/engine/mod.rs:590-606`) reads no OS state and takes no `Env` |

**Revision 3 (N-6):** the anchors of this table are corrected in entry N-6: the `InputLeft` arm is `src/engine/mod.rs:786-789`, `release_all` is `src/engine/keys.rs:209-211`, `resync_from_os` is `:181-202`, the `Reloaded` arm is `src/engine/mod.rs:785`, `on_timer` is `:590-602` and `answer_input_signals` is `src/hook/main_thread.rs:883-904`; see section `Revision 3`, entry N-6.

The enumeration therefore **does not prove** that `on_timer` can never see a stale `active` flag: the
missed-key-up path reaches it. The first branch of the ruling applies, and the guard's question and `held`'s
source become the same question on the timer path.

**New design.**

1. `Engine::on_timer` takes the environment:

```rust
// src/engine/mod.rs
/// Decides a timer that the caller started for a [`TimerRequest`]. A token
/// whose entry was cancelled, re-armed or reset fires nothing. When the
/// decision fires an action whose key output is wrapped, the sided
/// modifiers the engine holds are confirmed against Windows first, so that
/// the held set and the restore guard read a record an OS read has
/// confirmed (Revision 2, I-2).
pub fn on_timer(&mut self, token: TimerToken, env: &dyn Env) -> Decision
```

The read runs after `gestures.on_timer` filled `decision.fire` (`src/engine/mod.rs:596`) and only when at
least one fired action `releases_held_modifiers()` (D15). It is one named wrapper over the existing check:

```rust
// src/engine/keys.rs
/// A timer decision has no event of its own: every sided modifier the
/// engine holds whose key-down was not swallowed is asked of Windows, and
/// dropped when Windows has it up. It never sets a flag and changes no
/// record, so a wrong answer can only lose a release, never leave a key down.
pub(super) fn confirm_sided_modifiers(&mut self, env: &dyn Env)
```

implemented as `clear_released_modifiers(env, VIRTUAL_KEY(0), ModifierSet::SIDED)` (`src/engine/keys.rs:127-143`;
`own = VIRTUAL_KEY(0)` is no modifier, so nothing is skipped). It is a wrapper over the one existing rule, not a
second rule.

2. Call sites, all mechanical: `src/hook/main_thread.rs:910` (`take_due_timer` passes
`&HookEnv::new(&main.foreground)`, the env `reset_engine` builds at `:352` and `resync_if_due` uses at `:384`);
`src/bench.rs:622` (`&env`, `BenchEnv`, `src/bench.rs:291`); `src/engine/testing.rs:691` (`&self.env`); the
engine's own tests at `src/engine/mod.rs:1207`, `:1252`, `:1266`, `:1271`, `:1297`, `:1333`, `:1385`, `:2056`,
`:2100`; and `src/hook/keyboard_hook.rs:528` (`&QuietEnv(t0 + at)`). `on_timer` has no other production caller.

**Revision 3 (N-5, N-6):** `at` is not in scope in that closure, so the env is `&QuietEnv(t0)`, and no test of that module reaches the read; the anchors of this list are corrected in entry N-6; see section `Revision 3`, entries N-5 and N-6.

3. `held` and every `Fired::release` on the timer path are computed from the records **after** that read, as on
the key path. A modifier Windows has up is not in `held`, not in `release` and not restored: the batch is the
plain payload.

4. The guard keeps its shape (`on_injected` returns `!holds_in_windows(vk)` for a wrap restore key-down, D4a)
and now reads a record the timer decision confirmed.

**Why this closes I-2 and cannot open a new stuck key.** `clear_released_modifiers` only clears flags
(`src/engine/keys.rs:138-141`); it never sets one. The critic's sequence - `LCtrl Hold(300) -> Escape`, the
`LCtrl` key-up never seen, no reset in between - now sends a plain `Escape`: `held` is empty, no restore is
written, nothing sticks. Before the lane the same sequence sent a plain `Escape`, so the lane no longer turns a
lost state into a stuck one.

**Rejected (added to D1's list).**
- An OS read in the hook callback for the guard: CLAUDE.md principle 1 and D1's own cost argument.
- A read inside `carry_out` for a decision that came from a timer: `carry_out` is the function the hook
  callback calls, so the read would sit in the hook path's call graph whatever the branch.
- The main thread reading the modifiers before `on_timer`, with every caller remembering to do it: a rule with
  two terms. `on_timer` taking `env` makes the compiler force every caller.
- Dropping the restore of every timer decision: a modifier the user really holds would stay up for the rest of
  the press.
- Rewriting residual (b) to declare the stuck key: the owner's rule forbids preferring a stuck key over a lost
  one, and the ruling rules it out.

**Cost and threads.** Main thread only, in the drain (`src/hook/main_thread.rs:836-858`), never in the hook
callback: at most eight `GetAsyncKeyState` calls, one per sided modifier the engine holds, about 4.4 us (R17a,
`src/bench.rs:815`), and only for a timer decision that fires a wrapped action. R3 (`r3_timers`,
`src/bench.rs:609`) times a `DoNothing` Hold that wraps nothing, so it asks nothing; R1, R2, R22m and R22h do
not call `on_timer`. D16's claim - no allocation, lock, `log::`, Win32 call, timer or wake-up added to the hook
path - is unchanged. Section 4's `GetAsyncKeyState` row gains: "the timer path's confirm read (I-2) goes through
the existing `Env::os_key_down` on the main thread; no new API and no new call site."

**New residual (replaces D4's residual (b) and section 11 risk 3).** A key-up the hook never saw *between* the
timer decision's read and the arrival of that batch's restore at the hook is still passed by the guard, because
the callback must not read the OS. The window is the microseconds between `take_due_timer` and the injected
restore event, on one thread; it is the missed-key-up form of D4's residual (a), not the unconditional one of
round 1. Declared in section 11 risk 3 and covered by manual check M13.

**New test (C3; red at C3, green after C4).** The harness step exists: `up_unnoticed(key)`
(`src/engine/testing.rs:452`, `release_unseen` at `:457-476`) takes the key up in the modelled OS and in the
script's `held` array and calls no engine method, with nothing the daemon notices after it - exactly a key-up
the hook missed, and with no hidden-input note, so the harness's own drain read does not heal it first.

```rust
Scenario::from_ron(r#"( bindings: [ (keys: "LCtrl", action: PressKey("Escape"), trigger: Hold(300), block_default: false) ] )"#)
    .down("LCtrl")
    .expect_passed()
    .up_unnoticed("LCtrl")
    .advance_ms(300)
    .expect_held(&[])
    .expect_release(&[]);
```

`block_default: false` is written explicitly: the loader resolves a missing field to `true` for every binding
but a deferred modifier-only combo (`src/data/binding.rs:183-188`), and the sequence needs the `LCtrl` key-down
to reach Windows. Predicted red at C3 (the stub ignores `env`):

```text
scenario: advance 300 ms to +300 ms: expected the held set [], got [VIRTUAL_KEY(162)]
```

**Revision 3 (N-1, N-2):** this scenario is added by `C4a`, after C4, and is red there with the text above; it is not a C3 red, and `on_timer`'s `env` parameter moves with the fix to `C4b`; see section `Revision 3`, entries N-1 and N-2.

The same script with `check_nothing_stuck()` and `check_output_isolation()` is added in **C7** as
`a_missed_key_up_before_a_hold_timer_leaves_nothing_down`: with the batch applied to the modelled OS (C8), a
restore would show as `advance 300 ms to +300 ms: VK 0xA2 is down in Windows but physically up`
(`fail_if_stuck`, `src/engine/testing.rs:1124-1133`). It is green at C7 and is the end-to-end pin.

**Sections touched.** Section 5: `src/hook/main_thread.rs` leaves the "not changed" row and joins the touch set
(`take_due_timer` passes the env); `src/engine/keys.rs` gains `confirm_sided_modifiers`;
`src/engine/testing.rs` gains the `on_timer` argument at `:691`; `src/bench.rs` gains it at `:622`.
Section 7 gains the acceptance row "a key-up the hook never saw, then a `Hold` timer that fires a wrapped
action, sends no restore".

**Revision 3 (N-1):** the same list also names `src/hook/keyboard_hook.rs`, `src/bench.rs`, `src/engine/keys.rs` and `src/core/windows_actions.rs`, and the change lands in `C4b` rather than in C3; see section `Revision 3`, entry N-1. Section 8 states that the read is off the hook path and that R3 asks nothing.
Section 10 gains M13: with a `LCtrl Hold(3000)` binding, release `LCtrl` where the hook cannot see it (an
elevated window), return to `osk.exe` and let the timer fire; nothing may stay down.

### I-3 - the own-key adjustment per event kind (D1, C3, C4)

**Changes.** D1's sentence "with the event's own key adjusted as the scope's T2 says: a key-down that passes is
left out ..., a key-up that passes is put in ... A timer decision applies no adjustment."; C3 and C4.

**New text (D1).** `Engine::on_key` reads the one fact the adjustment needs before it dispatches:
`let own_was_held = self.keys.is_active(event.vk);` - the same slot read `press` reports as `was_repeat`
(`src/engine/keys.rs:220-225`), so nothing is surfaced out of `on_key_down` (`src/engine/mod.rs:796`).

| Event | Windows and the event's own modifier key | Adjustment to `held` |
|---|---|---|
| first key-down that **passes** | not yet: Windows applies it after the hook returns (`src/hook/keyboard_hook_callback.rs:117-118`) | **left out**: `held.without(ModifierSet::of(&[event.vk]))` |
| auto-repeat of a key-down that passed | down since the first event | **put in**: no adjustment; the record already says down |
| key-down that is swallowed | never | none: `mark_blocked` (`src/engine/keys.rs:235-239`) keeps it out |
| key-up that **passes** | down until the hook returns | **put in**: `held.union(ModifierSet::of(&[event.vk]))` |
| key-up that is swallowed | never (or the witness let it through, and then it passes) | none |
| a timer decision | - | no own key; the record is confirmed by the read of I-2 |

`ModifierSet::of` becomes `pub(crate) const fn` in C3 as D1 already says, so both adjustments use `of`,
`union` and `without` (`src/engine/modifiers.rs:61`, `:113`, `:118`); a key that is no modifier adds
nothing.

**New scenario (C3; red at C3, green after C4)** - the repeat case the critic names:

```rust
Scenario::from_ron(r#"( bindings: [ (keys: "LAlt", action: PressKey("Escape"), block_default: false) ] )"#)
    .down("LAlt")
    .expect_passed()
    .expect_fired(&[BindAction::PressKey(VK_ESCAPE)])
    .expect_held(&[])
    .expect_release(&[])
    .advance_ms(500)
    .repeat("LAlt")
    .expect_passed()
    .expect_fired(&[BindAction::PressKey(VK_ESCAPE)])
    .expect_held(&[VK_LMENU])
    .expect_release(&[VK_LMENU])
    .up("LAlt")
    .expect_passed();
```

`repeat` is at its default `true` for `PressKey` (`repeats_by_default`,
`src/core/windows_actions.rs:303-325`), and `block_default: false` is explicit
(`src/data/binding.rs:183-188`). The first `Escape` goes out before Windows applies LAlt, so it carries no
release; every auto-repeat fires with `release = {LAlt}`, which is what keeps the output from becoming
`Alt+Escape` at the repeat rate. Predicted red at C3 (the stub fills `held` and `release` with `EMPTY`, so
the first step's `expect_held(&[])` passes and the repeat's fails):

```text
scenario: repeat LAlt at +500 ms: expected the held set [VIRTUAL_KEY(164)], got []
```

### I-4 - the three tests that break in commits declared green (D3, D9, section 5, C2, C22)

| # | Test | Round-1 state | New value | Commit |
|---|---|---|---|---|
| (a) | `a_record_and_its_buffer_have_the_size_the_build_assumes` (`src/platform/input.rs:753-760`) | `assert_eq!(size_of::<[MaybeUninit<INPUT>; BATCH_CAPACITY]>(), 640)` | `1600` - `BATCH_CAPACITY` 16 to 40, and one `INPUT` is 40 bytes | C2 |
| (b) | `the_input_module_is_the_only_injection_site` (`src/platform/input.rs:641-700`), the token `injected_sentinel()` | `[("src/core/constants.rs", 2), ("src/platform/input.rs", 1)]` | `[("src/core/constants.rs", 3), ("src/platform/input.rs", 1)]`: `wrap_sentinel()`'s body is a third code line carrying the token, and `code_lines`/`production_lines` (`src/scan.rs:118-213`, `:296-302`) count code and drop comments | C2 |
| (c) | `SIDED_MODIFIERS` (`src/core/executor/paste.rs:91-100`, inside `#[cfg(not(test))] mod win32` at `:70-71`) | one user, `modifier_down` (`:157`), which D9 removes | **deleted**: `Desk::held_modifiers` reads through `input::held_release_set` and `RELEASE_ORDER` (D3, D8), and an unused const fails `clippy --all-targets -- -D warnings` | C22 |

Section 5's row for `src/platform/input.rs` gains "the two pins (a) and (b)"; its row for
`src/core/executor/paste.rs` gains "the deletion of `SIDED_MODIFIERS` (c)". Both are one-line changes inside
commits that keep their declared green gates.

### I-5 - the shape of a masked decision that fires one wrapped action (D3, C5, C6, section 8 R22m)

**One sentence (D3).** A decision whose `mask` is true and which fires a wrapped action sends **one**
`SendInput` - 8 strokes for `(Left, {LAlt})`: the decision's `mask` is consumed by the first wrapped batch
the decision sends, and `wrap_into` writes the leading menu mask pair once, its `mask` argument and
`release` holding an Alt or Win naming the same single pair and never two; a later wrapped batch of the same
decision gets `mask: false`, and a decision whose first batch is not a wrapped one (an unwrapped fast action,
or a mask with no action) sends the mask in that batch as lane 4 does.

**C6's amended sentence.** "The decision's `mask` joins the first batch the decision sends, as lane 4 does;
when that batch is a wrapped action's own batch, the mask is that batch's leading pair (D3) and no mask-only
batch precedes it; a wrapped batch after the first batch of the decision gets `mask: false`." The mask-retry
loop (`src/hook/keyboard_hook_callback.rs:334-339`) stays and stays unreachable for one action at
`BATCH_CAPACITY = 40`.

**C5's assertions.** `carry_out_wraps_a_press_whose_firing_releases_lalt` builds
`Decision { mask: true, held: {LAlt}, fire: [Fired { action: PressKey(VK_LEFT), release: {LAlt} }] }` and
asserts over `input::recorded()` (`src/platform/input.rs:582`) that there is **one** recorded batch, whose
`len` is 8 and whose first two strokes are the mask pair.

Predicted red (C5), same shape, new numbers:

```text
assertion `left == right` failed: the batch of (Left, {LAlt}) is 8 strokes
  left: 4
 right: 8
```

`left: 4` is lane 4's `carry_out`: the mask pair and the press in the shared batch
(`src/hook/keyboard_hook_callback.rs:331-351`). The batch count is asserted first and is already 1 before the
fix, so the length is the first failing assertion. The second test keeps `left: 1`, `right: 2`.

**R22m** stays one call - its decision is C5's decision, so it times one `send_counted` over 8 records - and
its gate `H R22m p50 <= H R22 p50 + H R21m p50` is unchanged.

### I-6 - the four `actions.md` lines (section 9, C6, C16, C18)

| File and current anchor | What it becomes | Commit |
|---|---|---|
| `book/src/config/actions.md:173` | "The argument is **one** key name, following the rules of [6]" becomes "The argument is **one key name or a combination of at most 8 key names**, following the rules of [6]" | C16 |
| `book/src/config/actions.md:174` | "Combinations are not accepted: `PressKey("Ctrl+C")` -> `PressKey: unknown key "Ctrl+C"`. A combination is sent like this: `Sequence([Combo("Ctrl+C")])`." becomes "A combination is accepted: `PressKey("Ctrl+C")` presses Ctrl+C on the fast path. More than 8 keys is a load error: `PressKey: a combination may name at most 8 keys, got 9`. `Sequence([Combo("Ctrl+C")])` still works." | C16 |
| `book/src/config/actions.md:175` | "One `SendInput` call with two events: the press and the release of the VK" becomes "One `SendInput` call: the key-ups of the modifiers the firing releases, the press and the release of the VK, and the key-downs that restore those modifiers" | C6 |
| `book/src/config/actions.md:487` | "Held modifiers that are not in the combination are added to it: with Shift held, `Combo("Ctrl+S")` turns into Ctrl+Shift+S" becomes "Held modifiers are released before the combination and restored after it: with Shift held, `Combo("Ctrl+S")` sends Ctrl+S" | C18 |

`:173` and `:174` are about the combination form and go with C16, as the ruling groups them; `:175` describes
the batch a `PressKey` sends, which C6 changes, so it is carried by C6 with the rest of that rule; `:487` is
the `Combo` step's line and goes with C18. The rows `:165`/`:176`/`:177` and
`:462`/`:469-474`/`:485` stay as round 1 has them.

### I-7 - the eight acceptance scenarios and the harness API they read (C3, C7, D12, section 5, section 7)

**Decision.** The harness API moves into C3 and the eight scenarios land with it; C7 keeps only what it added
for the modelled OS.

**C3 gains, all test-side and with no rule:**
- `Step.fired: Vec<Fired>` and `Step.held: ModifierSet` (`src/engine/testing.rs:186-201`);
- `push_step(label, suppressed, masked, fired: Vec<Fired>, held: ModifierSet)`
  (`src/engine/testing.rs:1087-1096`) and its fourteen call sites: `key_event_of` (`:1002`, which keeps
  `held` out of the `Decision` it destructures), `advance_ms` (`:717`, which accumulates `Fired` values
  and takes `held` from the last decision that fired a wrapped action), and the twelve `Vec::new()` sites at
  `:402`, `:470`, `:513`, `:526`, `:557`, `:613`, `:635`, `:656`, `:673`, `:728`, `:745`,
  `:933`, which pass `ModifierSet::EMPTY`;

**Revision 3 (N-3, N-6):** `push_step` gains a sixth parameter, `os_held`, and its signature is `src/engine/testing.rs:1087-1093`; `key_event_of` is `:950-1015` with the destructure at `:991`; see section `Revision 3`, entries N-3 and N-6.
- `expect_held(&[VIRTUAL_KEY])` and `expect_release(&[VIRTUAL_KEY])`, whose messages are
  "{label}: expected the held set {expected:?}, got {actual:?}" and
  "{label}: expected the release set {expected:?}, got {actual:?}"; `expect_release` requires the step to have
  fired exactly one action and otherwise fails with "{label}: expected one fired action, got {n}";
- the eight acceptance scenarios of section 7 row 1, each ending in `expect_held` and `expect_release` with
  literal slices.

`Step.held` is the held set of the last decision in the step that fired a wrapped action, and
`ModifierSet::EMPTY` when none did.

**C3's predicted red, in the harness's shape** (`fail`, `src/engine/testing.rs:1194`, panics with
"scenario: {message}" and the transcript). The new scenarios are appended in this order at the end of
`src/engine/scenarios.rs`: the eight acceptance scenarios, then the I-2 scenario, then the I-3 scenario.

```text
scenario: down J at +0 ms: expected the held set [VIRTUAL_KEY(164)], got []
scenario: advance 300 ms to +300 ms: expected the held set [], got [VIRTUAL_KEY(162)]
scenario: repeat LAlt at +500 ms: expected the held set [VIRTUAL_KEY(164)], got []
```

**Revision 3 (N-2, N-3):** the middle line moved to `C4a`, whose red it is, and the I-2 scenario is appended after C4 rather than at C3; the block above keeps the two C3 lines only; see section `Revision 3`, entries N-2 and N-3.

Line 1 is the first the developer sees; it comes from the first acceptance scenario,
`Alt+J -> PressKey("Left")` with LAlt down in Windows. Line 2 is the I-2 scenario and line 3 the I-3 scenario;
the other seven acceptance scenarios fail as line 1 does, with their own keys.

**C7 keeps** `check_output_isolation`, the two wrap steps `daemon_injects_release_up` and
`daemon_injects_restore_down` (stub: apply the event unconditionally, no engine call), the two scan steps
`down_with_scan` and `up_with_scan`, `Scenario::mask_window`, the `properties.rs` `.fired` mapping and the
end-to-end pin of I-2. Its predicted red is unchanged:
"scenario: down J at +0 ms: VIRTUAL_KEY(164) is down in the modelled Windows at the payload key-down".

**Section 7 row 1** changes its "Pinned by" cell to "eight scenarios reading `expect_held` and
`expect_release` with literal sets, plus `check_release_rule` (I-8)"; its commit cell stays `C3, C4`.

### I-8 - the release set gets an assertion of its own (D12, section 5, section 7, C3, C7)

**Assertion 1, literal.** `expect_release(&[VIRTUAL_KEY])` (above), used by the eight acceptance scenarios.

**Assertion 2, an oracle.** `check_release_rule(mut self) -> Self` in `src/engine/testing.rs`. After every step
that fired a wrapped action it asserts, for each fired action, that the codes of `fired.release` equal what its
own oracle computes:

```rust
/// The sided codes a trigger's keys can mean, written out here from Q1 (b),
/// so that the oracle shares no code with the engine's of_keys and
/// intersection.
fn own_codes(keys: &[KeySpec]) -> Vec<VIRTUAL_KEY>
/// Q1 (b): the release set is what the trigger names and Windows has down.
fn expected_release(own: &[KeySpec], held_in_windows: &[VIRTUAL_KEY]) -> Vec<VIRTUAL_KEY>
```

`held_in_windows` is read from the **modelled OS** (`FakeEnv::os_down` over the eight sided codes,
`src/engine/testing.rs:145-160`) at the moment the decision is taken - not from `Fired::release` and not from
the engine's records; `own` is read from the fired binding in `self.bindings` (`Binding::combination()`,
`src/data/binding.rs:193`), unioned over the bindings that carry that action. The oracle calls neither
`ModifierSet::of_keys` nor `ModifierSet::intersection`.

**Revision 3 (N-4, N-6):** `own` is read from `self.bindings[fired.binding as usize]`, the binding that fired, and not from a union; `FakeEnv::os_down` is `src/engine/testing.rs:140-142` and `impl Env for FakeEnv` is `:145-166`; see section `Revision 3`, entries N-4 and N-6.

The critic's over-release case is therefore red: `Alt+J -> PressKey("Left")` with
`allow_extra_modifiers: true` and Shift held, and a `release` of `{LAlt, LShift}`, fails with

```text
scenario: down J at +0 ms: expected the release set [VIRTUAL_KEY(164)], got [VIRTUAL_KEY(160), VIRTUAL_KEY(164)]
```

**Clause (a) of `check_output_isolation`, restated (D12).** "At each payload key-down, the sided modifiers
down in the modelled OS are exactly those down before the batch, minus the sided codes the fired binding's
trigger names, plus the modifiers the payload itself presses." The expectation is built from the modelled OS
before the batch, the payload and the trigger's own keys; `Fired::release` is not read. An under-release - the
KS-19 defect - fails it because a trigger-named modifier is still down; an over-release fails it because a
modifier the trigger does not name is up. Clause (b) is unchanged.

**D12's Rejected bullet** "Asserting on `Fired::release` instead of on the modelled OS" stays and gains: "the
release set is pinned separately, by `expect_release` and by the oracle of `check_release_rule`, which is
written from Q1 (b) and reads the modelled OS."

**Section 5**'s row for `src/engine/testing.rs` gains `expect_release`, `check_release_rule`, `own_codes` and
`expected_release`; **section 7** rows 1 and 3 name them.

**Revision 3 (N-3, N-4):** `check_release_rule` is a terminal method that walks the recorded steps at the end of the chain, its own message is `{label}: fired {action:?} with the release set {actual:?}, Q1 (b) says {expected:?}`, and it reads the binding that fired through `Fired::binding` instead of a union; see section `Revision 3`, entries N-3 and N-4.

### Minors (M-1 to M-12)

**M-1 (section 1's row, D5).** The two call sites of `mask_if_swallowed_under_alt_or_win` are
`src/engine/mod.rs:1001` (the end of `on_key_down`, whose signature is at `:794`) and `src/engine/mod.rs:1051`
(the end of `on_key_up`, whose signature is at `:1005`); `:1044` is the `if decision.suppress` block of
`on_key_up` and `:1077` is inside `mod tests`. D5's sentence becomes: "`Engine::note_mask_window(event,
suppressed)` runs at the end of `on_key_down` (`src/engine/mod.rs:794`, after the call at `:1001`) and of
`on_key_up` (`:1005`, after `:1051`), after the mask was computed for that event." Section 1's row reads
"called at the end of `on_key_down` (`:1001`) and of `on_key_up` (`:1051`)".

**M-2 (D2).** "the four `fire.push`/`fire.extend` sites in `gestures.rs`" becomes "the five
`fire.push`/`fire.extend` sites in `gestures.rs` (`:201`, `:208`, `:363`, `:407`, `:435`)".

**M-3 (D1, D5, D12).** One sentence, added to D5 and repeated in D12: "The mask rule's predicate is
`ModifierSet::MENU` - five codes, the generic `VK_MENU` among them (`src/engine/modifiers.rs:54`) - over the
engine's records, while `held` and `release` are the eight sided codes (`ModifierSet::SIDED`, `:41-50`); the
two sets are deliberately different, and the oracle of `check_mask_rule` models the four **sided** Alt and Win
codes in the modelled OS (`ALT_AND_WIN`, `src/engine/testing.rs:180`), so a scenario that injects a generic
`VK_MENU` must not combine `check_mask_rule` with an assertion on `held`." The oracle's doc comment gains the
same sentence.

**Revision 3 (N-6):** `ALT_AND_WIN` is `src/engine/testing.rs:183`, not `:180`; see section `Revision 3`, entry N-6.

**M-4 (D1, D4, D4a, D11).** Four ranges: `KeyState` is `src/engine/keys.rs:74-86`, with its inherent impl at
`:88-297` and the `HeldKeys` impl at `:299-319` (D11's `:79-330`); `clear_released_modifiers` is
`:127-143`, `:123-126` being its doc comment (D1's and D4's `:123-143`); `track_injected` is `:150-159`
(D4a's `:150-163`); `alt_or_win_down_in_windows` is `:291-296` (D1's `:291-298`).

**Revision 3 (N-6):** the doc comment of `clear_released_modifiers` is `:120-126`, so D1's and D4's `:123-143` is `:120-143`; see section `Revision 3`, entry N-6.

**M-5 (D7, section 5, C16).** The list of arms that need a new arm gains the two exhaustive matches:
`FastAction::run` (`src/core/windows_actions.rs:218-234`, no `_`) and `Win32Runner::action`
(`src/core/executor/mod.rs:150-172`, no `_`, with `BindAction::PressKey(_)` at `:164` reaching
`fast.run()` at `:168-170`). `FastAction::PressCombo(keys)` in `run` sends the combination in one
`SendInput` on the calling thread through `crate::platform::input::send_combo(keys.as_slice())`, a new thin
entry point over `combo_strokes_into` and `send_counted` (D7), so a `PressCombo` that runs outside
`carry_out` - from `Win32Runner::action` - presses the same keys in the same order and, under test, only
records. `BindAction::PressCombo(_)` joins the arm list of `Win32Runner::action`. Section 5's row for
`src/platform/input.rs` gains `send_combo`; the injection scan's `SendInput(` count stays 1, because
`send_combo` goes through `send_counted`.

**M-6 (D11, C23).** Two adapter tests in the `mod tests` of `src/hook/keyboard_hook_callback.rs`:

1. `the_adapter_copies_the_scan_code_into_the_key_event`: `key_event(WPARAM(WM_KEYDOWN as usize),
   u32::from(VK_LCONTROL.0), 0x21D)` returns `Some(KeyEvent { vk: VK_LCONTROL, direction: KeyDirection::Down,
   scan_code: 0x21D })`, and the same call with `0` returns `scan_code: 0`. Green at C23, where the
   parameter is mechanical; it cannot compile if the parameter is dropped.
2. `the_callback_hands_the_scan_code_to_the_engine`: with `MainThread::new()` and
   `get_hook().update_bindings(vec![Binding::new(KeyCombination::from_keys([VK_LCONTROL, VK_RMENU, VK_Q]),
   BindAction::PressKey(VK_F13))])`, it drives the real callback with three `KBDLLHOOKSTRUCT`s -
   `VK_LCONTROL` key-down with `scanCode: 0x21D`, `VK_RMENU` key-down, `VK_Q` key-down, each with
   `flags: KBDLLHOOKSTRUCT_FLAGS(0)`, `time: tick_count()` and `dwExtraInfo: 0` - and asserts that
   `input::recorded()` (`src/platform/input.rs:582`) is **empty**; its twin with `scanCode: 0x1D` asserts
   one recorded batch. Red at C23, because the stub `is_fake` is always `false` and the binding fires; green
   after C24. This is the pin that makes Q9 unable to be a no-op at the call site
   (`src/hook/keyboard_hook_callback.rs:415`).

**M-7 (D9).** The boundary sentence becomes: "the release strokes come first, so `sent` at or below the
number of strokes **before the payload** - the optional leading mask pair plus the release key-ups - means no
keystroke went out." The paste computes that count as the index of the first payload stroke in the wrapped
batch, not as the number of release key-ups.

**M-8 (D18, section 9, C16).** One `CHANGELOG.md` line under `### Changed` (`CHANGELOG.md:365`):
"**Changed:** `PressKey` accepts a combination (`PressKey("Ctrl+S")`); before this release that text was a
load error (`PressKey: unknown key "Ctrl+S"`), so a config left in place after such an error starts producing
output after the update." D18's claim "every config that loads today still loads" stays true and gains the
other direction: "no config that loads today changes meaning; a config that was **rejected** for a `PressKey`
combination now loads".

**M-9 (D2, D3, D4, D4a, D5, D6, D9, D11, D15, D17).** Ten anchor corrections:

| Where | Round 1 | Corrected |
|---|---|---|
| D11 | "the SAFETY comment at `src/hook/keyboard_hook_callback.rs:415-425`" | `:407-409`; `:415` is the `decide_event` call |
| D4, D4a | "the adapter's injected branch (`src/hook/keyboard_hook_callback.rs:245-250`)" | `:251-254`; `:245-250` is `decide_event`'s signature |
| D4, D4a | `track_injected` `:292-310` | `:292-301` |
| D3 | `send_counted` `src/platform/input.rs:335-362` | `:335-360` |
| D6, C14 | `a_hold_timer_never_masks` `src/engine/scenarios.rs:6358` | `:6360` |
| D9 | the `Desk` test impl `src/core/executor/paste.rs:186-202` | `:184-205` |
| D2, D15 | `repeats_by_default` `src/core/windows_actions.rs:303-320` | `:303-325` |
| D2 | "a reload resets the engine, `src/hook/main_thread.rs:346-352`" | `reset_engine` is `:348-357`, called from `reload` at `:344` |
| D17 | `with_main` `src/hook/main_thread.rs:295-316` | `:295-309` |
| D5 | `mask_if_swallowed_under_alt_or_win` `src/engine/mod.rs:1059-1065` | `:1059-1063` |

**M-10 (C11).** The prose names both expectation changes and the red attributes each line to its test. In
`only_the_first_swallowed_event_of_a_win_press_is_masked` (the renamed `src/engine/scenarios.rs:6118`)
**only** the `up("Q").expect_masked()` at `:6135-6136` becomes `expect_unmasked()`; the
`repeat("Q").expect_masked()` at `:6131-6133` does **not** change, because that repeat is the first swallowed
event of the Win press and D5's rule still masks it. The new test
`a_held_win_with_three_swallowed_repeats_asks_for_one_mask` turns `check_mask_rule()` on and scripts
`down("Q")`, `down("LWin")`, `advance_ms(500)`, `repeat("Q")` (masked), `advance_ms(500)`,
`repeat("Q")` (unmasked), `advance_ms(500)`, `repeat("Q")` (unmasked), `up("Q")` (unmasked),
`up("LWin")`. Predicted red:

```text
scenario: up Q at +500 ms: expected no menu mask, got one
scenario: repeat Q at +1000 ms: mask true, the per-press rule says false (suppressed true, the mask window is open false)
```

Line 1 comes from the renamed test (`expect_mask`, `src/engine/testing.rs:1186-1188`); `fail` (`:1194`)
panics on the first failure, so that test yields one line only. Line 2 comes from the new test: its second
repeat is its first failing step, and `check_mask_of` runs inside `key_event_of`
(`src/engine/testing.rs:1023-1041`) before the step's own `expect_unmasked()`, so the line is the oracle's.
There is no third line: the only other scenario that turns `check_mask_rule` on,
`a_swallowed_key_up_asks_no_mask_for_an_alt_that_windows_has_up` (`src/engine/scenarios.rs:3081`), masks at
most once in a press and stays green.

**Revision 3 (N-6):** that scenario's function is `src/engine/scenarios.rs:3080` (`:3081` is its first comment line) and its `.check_mask_rule()` is `:3084`; see section `Revision 3`, entry N-6.

**M-11 (D1, D5, D12, section 8, section 9).** Nine corrections:

| Where | Round 1 | Corrected |
|---|---|---|
| D1, section 8 | "R3 times the F13 `DoNothing` `Hold` (`src/bench.rs:585-620`)" | `:585-605` is `r2_gestures` (R2); R3 is `r3_timers` at `src/bench.rs:609` |
| section 9 | `book/src/config/actions.md:427`, `:436` for the `Text` step's one-`SendInput` bullet | `:431`; `:427` is blank and `:436` is the `VK_PACKET` bullet, which must not be edited |
| section 9 | `book/src/config/actions.md:448` for the `Paste` step's "waits for a released modifier" wording | `:454`; `:448` is the RON example |
| section 9 | `book/src/audit.md:379` for "KS-12's 'Not covered' sentence and KS-19's status line" | `:379` is KS-12's status line and carries the "Not covered:" sentence; KS-19's status line is `book/src/audit.md:484` and its summary row is `:42` |
| section 9 | `book/src/roadmap.md:999-1003` | `:999-1002` are the four rows this lane closes; `:1003` ("The menu mask key is sent with scan code 0 and no extended flag", candidate 3.1) is not this lane's and stays open |
| section 9 | `book/src/config/triggers-conditions.md:112-113` | the note's text is `:112` and its NOTE marker is `:111`; `:113` is blank |
| section 9 | `book/src/architecture.md:24`, `:26`, `:30` | the row at `:26` (the `engine` row) changes too: the engine's `Decision` carries `held`, its fire list carries `Fired`, and `Engine::on_timer` reads the OS key state for a wrapped timer decision (I-2) |
| D12 | `key_event_of` `src/engine/testing.rs:950-1010` | `:950-1015` |
| D5 | `mask_if_swallowed_under_alt_or_win` `src/engine/mod.rs:1059-1065` | `:1059-1063` (the same correction as M-9) |

**M-12 (section 9, C1, C2, C5, C6).** The "mask before the actions" row (`book/src/roadmap.md:1002`) is closed,
and the two tests that pin the order are named: C1's
`a_wrapped_batch_of_left_with_lalt_held_is_e8_release_payload_restore_e8` pins the order inside the batch
(mask pair, release, payload, restore, mask pair), and C5's `carry_out_wraps_a_press_whose_firing_releases_lalt`
pins that the decision sends exactly one batch whose first two strokes are the mask pair (I-5). A change that
sent the mask after the payload would fail both. Section 9's row reads: "the Follow-ups rows `:999-1002`: 66,
68, the mask per event and the mask-before-actions row are closed; the last one is pinned by C1's order unit and
C5's one-batch assertion".

### What remains unverified

- Whether the oracle of `check_mask_rule` and D6's rule agree under a generic `VK_MENU` injector (M-3's
  consequence): the sets were read, not the oracle's use. M-3's sentence makes the difference explicit and
  forbids combining that check with an assertion on `held` in one scenario.
- The real frequency of every residual: risks 1 to 7 are declared with a manual check each, and no agent can
  run one.
- Whether `wrap_into`'s stroke order matches Windows' insertion order for a 40-record batch: only M1, M2, M6
  and M8 on the owner's machine can show it.
- The bench numbers themselves: no build and no bench was run, as the brief requires; the gates were checked
  for internal consistency only.
- The step numbers of the 13.11 row (`book/src/config/actions.md:292`, `:318`, `:323`, `:324`, `:332`,
  `:353`): the ranges were read, each cited step number was not checked against the row's description.
- `src/core/executor/testing.rs:469-470`: not read.

**Revision 3:** the three items this list could not verify are settled in section `Revision 3`: the loader's smallest gesture term and the timing of the confirm read (item 1), `FakeDesk::modifier_down` and the assertions at `:469`, `:470` and `:510` (item 2), and the generic `VK_MENU` under `check_mask_rule` (item 3). The other four entries stand.

### Readiness checklist, re-run against the patched cut

| # | Item | Verdict | What Revision 2 changes |
|---|---|---|---|
| 1 | Every cited KS issue read in `audit.md`, its scenario reproduced as a test or a manual check | **ticked** | **changed.** KS-19's repeat path gains a scenario (I-3), and the missed key-up before a timer gains a scenario and manual check M13 (I-2) |
| 2 | Every book reference re-located to current `file:line`, or marked gone | **ticked** | **changed.** Four `actions.md` lines are added (I-6), seven doc anchors are corrected and KS-19's status line `book/src/audit.md:484` is named (M-11) |
| 3 | Goal, non-goals and later items that depend on this one | **ticked** | unchanged |
| 4 | Every decision has a rationale and rejected alternatives | **ticked** | **changed.** I-2 adds five rejected alternatives to D1's list; I-1, I-3, I-5, I-7 and I-8 each carry their reason |
| 5 | Owner decisions respected | **ticked** | unchanged. The timer read is off the hook path and can only lose a release, so it touches neither the latency decision nor the repeat defaults |
| 6 | The thread is named for every new code path; nothing heavy in the LL callback | **ticked** | **changed.** The timer path's OS read runs on the main thread in the drain (D17): at most eight `GetAsyncKeyState` calls per wrapped timer decision, never in the callback |
| 7 | Install, uninstall and timers on the main thread or marshalled there | **N/A** | unchanged: the lane installs no hook, window or timer |
| 8 | Every new `SendInput` path carries the sentinel; repeats and key-ups paired symmetrically | **ticked** | **changed.** The repair rule has one reading and its own case (I-1), and the shape of a masked decision is fixed (I-5) |
| 9 | Sided and unsided modifiers handled consistently | **ticked** | **changed.** M-3's sentence names the five-code mask predicate against the eight-code held set |
| 10 | Reload, `swch off`/`on`, foreground change and shutdown during a pending gesture | **ticked** | **changed.** I-2's reset enumeration replaces the round-1 claim, and a timer decision now confirms its own records |
| 11 | Atomic orderings stated for new shared state; no new `static mut` | **ticked** | unchanged |
| 12 | No new module cycle; logic sits in `engine` and is reachable by scenario tests | **ticked** | unchanged. `send_combo` stays inside `src/platform/input.rs`, whose import pin is unaffected |
| 13 | Each API has its `windows` path, a feature-flag check, threading constraints, error handling and a doc link | **ticked** | **changed.** Section 4's `GetAsyncKeyState` row gains the timer path's use of the existing `Env::os_key_down` |
| 14 | Elevation, UIPI, pipe DACL and token inheritance considered | **ticked** | unchanged |
| 15 | Red-first: each fix is preceded by a test with an exact predicted red | **ticked** | **changed.** C3's red is in the harness's shape (I-7), C5's numbers are 4 and 8 (I-5), C11's two lines are attributed to their tests (M-10), and C23 gains a red adapter pin (M-6) |
| 16 | Tests run through `Engine::on_key`/`on_timer`, `Env` and a fake clock; nothing installs a hook or injects input | **ticked** | **changed.** `on_timer` takes `Env` and the harness passes its own; `up_unnoticed` models the missed key-up |
| 17 | Every test that needs real Win32 is `#[ignore = "manual: ..."]` and listed under Manual checks | **ticked** | **changed.** M13 is added to section 10 |
| 18 | Every commit passes fmt, `clippy -D warnings` and `test --locked`, except the declared red commit | **ticked** | **changed.** The three pins of I-4 are named with their new values in C2 and C22 |
| 19 | Commit order lets the branch be bisected; README, default config and CHANGELOG go in the commit that changes the meaning | **ticked** | **changed.** I-6's four lines carry their commits, and M-8's CHANGELOG line goes with C16 |
| 20 | Every acceptance line in the roadmap item maps to a test or a manual check | **ticked** | **changed.** The release-set oracle (I-8) and the missed-key-up row (I-2) |
| 21 | Every question has a recommendation | **ticked** | unchanged. The revision raises no new question, and Q-A to Q-E stay as ruled |

Fourteen items change (1, 2, 4, 6, 8, 9, 10, 13, 15, 16, 17, 18, 19, 20); the other seven do not (3, 5, 7 - N/A,
11, 12, 14, 21). No item is unticked, and the verdict stays **CUT READY**.

**End of Revision 2.** Nothing in `<repo>` was changed by this document; the only file written is this one.

## Revision 3

**What this revision answers.** The orchestrator's rulings on `critique_r2.md` (`rulings_r2.md` in this
folder: N-1 to N-8, and the three items the critic could not verify). Every `path:line` below was read
in `<repo>` at `a3eea5a`; nothing in the repository was changed by this revision. The approved text of
D1 to D18 and of section `Revision 2` is not rewritten: every place it changes carries a one-line
pointer to the entry here.

**The order of the commits is now** C1, C2, C3, C4, **C4a**, **C4b**, C5, C6, C7 ... C25. C1 to C25 keep
their ids and their positions; the two new commits sit between C4 and C5.

### N-1 - the confirm read and its test are two commits of their own, after C4

**Changes.** D1, D2, D15, D17; section 4, section 5, section 6 (C3, C4, C4a, C4b, C7, C16), section 7,
section 8; section `Revision 2`, entries I-2, I-3, I-7.

**C3 stays mechanical.** `Decision.held` and every `Fired::release` are `ModifierSet::EMPTY` on every
decision C3 produces, and `Engine::on_timer` keeps its one-parameter signature
(`src/engine/mod.rs:590`). What C3 adds is the shape, not the rule:

| File | What C3 adds |
|---|---|
| `src/engine/mod.rs` | `Decision.held` (`src/engine/mod.rs:405-420`), `Fired { action, release, binding }` (D2 and N-4), `fire: Vec<Fired>` (`:410`), and the three fire sites of `on_key_down` - `Trigger::Immediate` (`:884`), `BindingKind::Sequence` (`:928`), `BindingKind::Chord` (`:957`) - pushing `Fired` with `release: ModifierSet::EMPTY` and the index of the binding they are in; `on_key_up`'s `decision.fire.extend(released.fired)` (`:1018`) maps the gesture's record to `Fired` |
| `src/engine/keys.rs` | `sided_down_in_windows` and `holds_in_windows` as stubs: `ModifierSet::EMPTY` and `false` |
| `src/engine/modifiers.rs` | `ModifierSet::of` as `pub(crate) const fn` (`:61`), `intersection` and `of_keys` returning `ModifierSet::EMPTY` |
| `src/engine/gestures.rs` | `Armed { action: BindAction, binding: u32, own: ModifierSet }` in `Phase::Held` (`:76-82`), `Phase::AwaitSecond` (`:87-93`) and `DueHold` (`:129-136`), with `own: ModifierSet::EMPTY`; `into_timer_action` (`:112`) returns the `Armed`; the five fire sites (`:201`, `:208`, `:363`, `:407`, `:435`) push `Fired` |
| `src/engine/winner.rs` | `GroupArming` (`:94-102`) carries, per arm, the index of the binding that arm came from |
| `src/hook/keyboard_hook_callback.rs` | `carry_out` destructures `held` (`:318`) and iterates `fired.action` |
| `src/core/windows_actions.rs` | `BindAction::releases_held_modifiers` (D15), every arm spelled out as `repeats_by_default` does (`src/core/windows_actions.rs:303-325`), `PressKey` => `true` |
| `src/engine/testing.rs` | `Step.fired: Vec<Fired>`, `Step.held` and `Step.os_held` (`src/engine/testing.rs:186-201`), `push_step` with six parameters (`:1087-1093`), `expect_held`, `expect_release`, `check_release_rule` (N-3), `own_codes`, `expected_release`; `expect_fired` (`:775`), `expect_total_fired` (`:795`) and `fail`'s transcript (`:1194`) print the actions out of `Fired`, so no existing message text changes |
| `src/engine/scenarios.rs` | the eight acceptance scenarios of section 7 row 1 and the I-3 scenario |
| `src/engine/properties.rs` | the `.fired` reads (`:646`, `:694`, `:720`, `:730`, `:844`, `:846`, `:850`) map the actions out of `Fired` |
| `src/bench.rs` | the hand-built `Decision` literals (`:868` carries `..Decision::default()`) carry `Fired` with `binding: 0` |

**C4a - `Tests: engine: a missed key-up before a Hold timer holds nothing`**
(`src/engine/scenarios.rs`)

Adds the I-2 scenario and nothing else:

```rust
Scenario::from_ron(r#"( bindings: [ (keys: "LCtrl", action: PressKey("Escape"), trigger: Hold(300), block_default: false) ] )"#)
    .down("LCtrl")
    .expect_passed()
    .up_unnoticed("LCtrl")
    .advance_ms(300)
    .expect_held(&[])
    .expect_release(&[])
    .check_release_rule();
```

`check_release_rule()` is the last call of the chain, so the step's own literal assertions run before
it (N-3).

**C4b - `Engine: on_timer confirms the sided modifiers it holds`** (`src/engine/mod.rs`,
`src/engine/keys.rs`, `src/hook/main_thread.rs`, `src/hook/keyboard_hook.rs`, `src/bench.rs`,
`src/engine/testing.rs`)

Implements `on_timer(token, env)` and `confirm_sided_modifiers`, and moves every call site with it:

| Call site | Env it passes | Reaches the read? |
|---|---|---|
| `src/hook/main_thread.rs:910` (`take_due_timer`, `:908-918`) | `&HookEnv::new(&main.foreground)`, the env `reset_engine` builds at `:354` | yes, in the drain (`:836-858`) |
| `src/bench.rs:622` (`r3_timers`, `:609`) | `&env`, `BenchEnv` (`src/bench.rs:291`) | no: R3's Hold fires `DoNothing` |
| `src/engine/testing.rs:691` (`advance_ms`, `:680`) | `&self.env`, `FakeEnv` | yes, in a scenario that fires a wrapped action from a timer |
| `src/engine/mod.rs:1207`, `:1252`, `:1266`, `:1271`, `:1297`, `:1333`, `:1385`, `:2056`, `:2100` | the test's own env | no: see below |
| `src/hook/keyboard_hook.rs:528` (the `timer` closure) | `&QuietEnv(t0)` | no: see N-5 |

`on_timer` has no other caller. The read runs after `gestures.on_timer` filled `decision.fire`
(`src/engine/mod.rs:596`) and only when at least one fired action `releases_held_modifiers()`, and it
runs before `held` and every `release` of that decision are computed.

**C4b is green, and why.** The read asks Windows only about sided modifiers the engine holds whose
key-down was not swallowed (`src/engine/keys.rs:135-138`), so a test that holds none asks nothing and
changes no record. The engine's own timer tests fire a wrapped action only from `F13` alone
(`src/engine/mod.rs:1196`, `:1225`, both `F13 -> PressKey("LShift")` with `Hold(200)`, asserted at
`:1272`), so `FixedEnv` (`src/engine/mod.rs:1081-1098`, `os_key_down` at `:1087`) is never asked;
the refused-timer test fires `SwitchLanguage` and `DoNothing` (`:1364`), which wrap nothing; the chord
and sequence expiry tests fire nothing (`:2056`, `:2100`). No test that uses `CountingEnv`
(`os_key_down` at `src/engine/mod.rs:1408`) calls `on_timer`: the file's call sites stop at `:1385` and
resume at `:2056`. In `src/engine/scenarios.rs` every scenario that leaves a modifier's flag stale has
either no timer decision (`:194`, `:2777`, `:3063`, `:4624`, `:6666`) or a timer whose action is not
wrapped (`:1048`, `:2904`), and the one scenario that fires a wrapped action after an unseen key-up
fires it at a key-down (`:2480`). C4b therefore changes no existing test, and C7's end-to-end pin
`a_missed_key_up_before_a_hold_timer_leaves_nothing_down` is green at C7 because C4b precedes it.

**The gate exists at the first commit that calls it.** `BindAction::releases_held_modifiers` (D15)
lands in **C3**, because C3's harness needs it; C16 keeps only what the combination form adds (the
`PressCombo` variant and its arm, `keys()`, the loader branch, `combo_strokes_into`, `push_combo` and
the pins that need the new type). Every call site of the gate, with the commit that introduces it:

| Call site | Commit |
|---|---|
| the harness's `check_release_rule` oracle, which asks which fired actions wrap | C3 |
| the harness's `Step.held` accumulation in `advance_ms` (`src/engine/testing.rs:680-717`) and `key_event_of` (`:950-1015`) | C3 |
| the engine's "fill `held` only when a wrapped action fires" (D1) and every `Fired` construction (`src/engine/mod.rs:884`, `:928`, `:957`, `:1018`; `src/engine/gestures.rs:201`, `:208`, `:363`, `:407`, `:435`) | C4 |
| the confirm read in `on_timer` (`src/engine/mod.rs:596` and after) | C4b |
| `carry_out`'s per-action wrap (`src/hook/keyboard_hook_callback.rs:313`) | C6 |
| `check_output_isolation` | C7 |
| the harness's batch application | C8 |
| the `PressCombo` arm of the method itself | C16 |

**Every file the signature change breaks is scheduled.** `src/hook/keyboard_hook.rs` joins the touch set
with its own row; `src/hook/main_thread.rs` leaves the "not changed" row for good; `src/bench.rs`,
`src/engine/keys.rs` and `src/core/windows_actions.rs` are named in C3's and C4b's file lists above and
in section 5's rows.

### N-2 - the I-2 red exists, at C4a

**Changes.** Section 6 (C3, C4a), section 7; section `Revision 2`, entries I-2, I-7.

The I-2 scenario is added by **C4a** and is red there. Its first failing assertion in declaration order
is `expect_held(&[])`, and the text is

```text
scenario: advance 300 ms to +300 ms: expected the held set [], got [VIRTUAL_KEY(162)]
```

**Why that text is producible at C4a.** At C4's rule `held` is filled from the engine's records, which
still hold `LCtrl` (`VIRTUAL_KEY(162)`): `up_unnoticed` (`src/engine/testing.rs:452`,
`release_unseen` at `:457-472`) takes the key up in the modelled OS and in the script's
`held` array and calls no engine method, and it notes no hidden input, so the harness's drain read
does not heal it first. The decision fires `PressKey("Escape")`, whose output is wrapped, so
`held` is computed at all (D1) and `release` is `{LCtrl}` as well - which is why
`expect_held` is declared before `expect_release` and fails first. The label is
`advance_ms`'s own (`src/engine/testing.rs:708`): `advance {ms} ms to {clock}`, with the
clock at `+300 ms`. `advance_ms`'s two asserts on the timer decision
(`src/engine/testing.rs:692-693`) pass: a timer suppresses nothing and, before C13, never masks.

**C3's predicted red is the held lines, and nothing else.** The eight acceptance scenarios and the I-3
scenario, in the order they are appended to `src/engine/scenarios.rs`:

```text
scenario: down J at +0 ms: expected the held set [VIRTUAL_KEY(164)], got []
scenario: repeat LAlt at +500 ms: expected the held set [VIRTUAL_KEY(164)], got []
```

Line 1 is the first the developer sees: the first acceptance scenario, `Alt+J -> PressKey("Left")`
with LAlt down in Windows. The other seven acceptance scenarios fail as line 1 does, with their own
keys. C3's red has no `assert_eq` shape and no I-2 line: the I-2 line moved to C4a, and a held-set
mismatch is reported by `fail` (`src/engine/testing.rs:1194`), which panics with
`scenario: {message}` and the transcript.

### N-3 - where the release oracle runs, and every predicted red

**Changes.** D12, section 5, section 6 (C3, C4, C4a, C4b, C7, C23), section 7; section `Revision 2`,
entries I-7, I-8.

**Placement: after the step's own literal assertions.** `check_release_rule` is a terminal method,
`check_release_rule(mut self) -> Self`, and it is the last call of a scenario's chain. It walks the
recorded steps and asserts, for every step that fired a wrapped action and for each fired action, that
the codes of `Fired::release` equal what its own oracle computes. The state it needs is recorded per
step: `Step.os_held: ModifierSet` (`src/engine/testing.rs:186-201`), filled by the caller
immediately after the engine returned and **before** the batch and the event are applied to
`env.os_down` - `key_event_of` (`:950-1015`) and `advance_ms` (`:680`) pass it
as `push_step`'s sixth parameter (`:1087-1093`). Because the oracle runs at the end of the
chain, a held-set or release-set literal mismatch is reported with its own text and the predicted C3
lines stay the held lines.

**Why the snapshot is taken before the batch and the event.** The engine's decision changes nothing in
`env.os_down`; only the harness does, when it applies the batch (C8) and then the event, as Windows
does. Read at that moment, the modelled OS answers I-3's own-key adjustment without any adjustment: a
key-down that passes is not yet down there, a key-up that passes still is.

**Opt-in.** `check_release_rule` is off by default. The lane's scenarios that turn it on are:

| Scenario | Commit | Why |
|---|---|---|
| the I-2 scenario | C4a | its literals are `expect_held(&[])` and `expect_release(&[])`; the oracle adds the Q1 (b) check of the same step |
| `a_missed_key_up_before_a_hold_timer_leaves_nothing_down` | C7 | the end-to-end pin of I-2 |
| the scenarios that carry `check_output_isolation` (section 7, row 3) | C7 | the isolation check and the oracle read the same steps from two sides |
| `an_altgr_fake_lctrl_does_not_fire_ctrl_alt_q`, `a_real_lctrl_and_ralt_still_fire_ctrl_alt_q`, `a_press_key_under_altgr_leaves_the_same_modifiers_down` | C23 | the three AltGr scenarios |

The eight acceptance scenarios and the I-3 scenario do **not** turn it on: they pin `held` and
`release` with literal slices, and an oracle that also ran there would add a second red to C3.

**The oracle's own texts**, for the mutations it exists to catch:

```text
{label}: fired {action:?} with the release set {actual:?}, Q1 (b) says {expected:?}
{label}: the oracle cannot find the binding that fired {action:?}
```

An over-release - `Alt+J -> PressKey("Left")` with `allow_extra_modifiers: true` and Shift held,
and a `release` of `{LAlt, LShift}` - fails with

```text
scenario: down J at +0 ms: fired PressKey(VIRTUAL_KEY(37)) with the release set [VIRTUAL_KEY(160), VIRTUAL_KEY(164)], Q1 (b) says [VIRTUAL_KEY(164)]
```

and an under-release - the KS-19 defect, `release` empty while the trigger names LAlt and Windows has
it down - fails with

```text
scenario: down J at +0 ms: fired PressKey(VIRTUAL_KEY(37)) with the release set [], Q1 (b) says [VIRTUAL_KEY(164)]
```

`VIRTUAL_KEY(37)` is `VK_LEFT`. No scenario turns the oracle on before C4a, so neither text is a red
of C3, C4, C4a or C4b; they are what a later regression prints.

**Every predicted red, by commit.**

| Commit | Predicted red | Produced by |
|---|---|---|
| C3 | `scenario: down J at +0 ms: expected the held set [VIRTUAL_KEY(164)], got []` and `scenario: repeat LAlt at +500 ms: expected the held set [VIRTUAL_KEY(164)], got []`; the other seven acceptance scenarios fail as the first does, with their own keys | the eight acceptance scenarios and the I-3 scenario |
| C4 | none: the rule lands and the C3 scenarios turn green | - |
| C4a | `scenario: advance 300 ms to +300 ms: expected the held set [], got [VIRTUAL_KEY(162)]` | the I-2 scenario |
| C4b | none (N-1) | - |
| C7 | `scenario: down J at +0 ms: VIRTUAL_KEY(164) is down in the modelled Windows at the payload key-down` | `an_alt_j_press_key_sends_left_with_no_modifier_down` |
| C23 | `scenario: down Q at +0 ms: expected to fire [], fired [PressKey(VIRTUAL_KEY(27))]` and `the fake LCtrl must not fire Ctrl+Alt+Q, but 1 batch(es) were sent` | `an_altgr_fake_lctrl_does_not_fire_ctrl_alt_q` and M-6's `the_callback_hands_the_scan_code_to_the_engine` |

**What makes C23's two lines producible.** `down_with_scan(key, scan_code)` labels its step
`down {key} at {clock}`, exactly as `down` does (`key_event_of`'s label,
`src/engine/testing.rs:950-1015`), so the failing step is `down Q at +0 ms`; and
`expect_fired` (`:775`) prints the actions out of `Fired` from C3 on, which is why
`fired [PressKey(VIRTUAL_KEY(27))]` is unchanged by the new field. M-6's adapter test asserts

```rust
let (batches, _) = input::recorded();
assert!(
    batches.is_empty(),
    "the fake LCtrl must not fire Ctrl+Alt+Q, but {} batch(es) were sent",
    batches.len()
);
```

`input::recorded()` (`src/platform/input.rs:582`) drains its ring, so it is called once.

### N-4 - the oracle uses the binding that fired

**Changes.** D2, D12, D16; section 5, section 6 (C3, C4); section `Revision 2`, entry I-8.

**Mechanism.** `Fired` gains one field:

```rust
// src/engine/mod.rs
#[derive(Debug, Clone, PartialEq)]
pub struct Fired {
    pub action: BindAction,
    /// `held` intersected with the modifiers the firing binding's own
    /// trigger names (D2); empty for an action that is not wrapped.
    pub release: ModifierSet,
    /// The index, in the bindings slice the decision was taken with, of the
    /// binding that fired this action (Revision 3, N-4).
    pub binding: u32,
}
```

Where the index comes from:

| Fire site | The index | Anchor |
|---|---|---|
| `Trigger::Immediate` | `index` of the loop over `bindings` | `src/engine/mod.rs:884` |
| `BindingKind::Sequence` | the same `index` | `src/engine/mod.rs:928` |
| `BindingKind::Chord` | the same `index` | `src/engine/mod.rs:957` |
| a gesture | stored in `Armed` next to `own`, from the arm of `GroupArming` it came from | `src/engine/gestures.rs:64`, `:129`; `src/engine/winner.rs:94-102` |

A gesture group shares one `keys` (`GroupArming.keys`, `src/engine/winner.rs:95`), so `own`
is the same for its Tap, Hold and DoubleTap while the index differs per arm: the members are "the
bindings `admits` lets act, from the winner on in list order" (`src/engine/winner.rs:110-118`).
Each stored arm therefore carries both. `Released::fired` carries `Armed`, and the engine maps
it to `Fired` when it fills `release` - D2's `Option<Fired>` is the value after that mapping.
`Engine::on_timer` has no bindings parameter, which is why the index is stored and not looked up.

**The index stays valid.** A reload resets the engine (`src/hook/main_thread.rs:342-345`,
`reset_engine` at `:348-357`), and `Engine::reset` rebuilds the gesture state before its
`match reason` (`src/engine/mod.rs:778-790`), so a stored index never outlives the bindings slice it
indexes. The harness's `Scenario` holds that slice (`bindings`, `src/engine/testing.rs:206`)
and replaces it only together with a reset (`reload`, `:393-399`).

**The oracle.** `expected_release` reads the trigger's keys of
`self.bindings[fired.binding as usize]` and intersects them with the modelled OS at the decision. No
union over the bindings that carry the action. A scenario with two bindings sharing one action is not
added; the oracle is right for the one that fired.

**Clause (a) of `check_output_isolation`, restated.** "At each payload key-down, the sided modifiers
down in the modelled OS are exactly those down before the batch, minus the sided codes the trigger of
`self.bindings[fired.binding as usize]` names, plus the modifiers the payload itself presses." When
several bindings carry the same action, `Fired::binding` says which one fired; the clause subtracts
that binding's own codes and no other's.

**Size pins.** No pin exists for `Decision`, `Fired` or `BindAction`: the size pins in the
tree are `Stroke` (`src/platform/input.rs:740-742`), `Batch` (`:745-747`), `INPUT`
(`:755`), the `[MaybeUninit<INPUT>; BATCH_CAPACITY]` buffer (`:757`) and `ScanTable`
(`:765`); C16's `press_keys_is_at_most_24_bytes` pins `PressKeys`, not `Fired`. Nothing
to update.

**Per-event cost (D16).** One `u32` store per fired action: `Fired` and `Armed` grow by four
bytes. No allocation, no lock, no `log::`, no Win32 call, no timer and no wake-up. R1 fires nothing
and is unchanged; R2 (an unwrapped `SwitchLanguage`) and R3 (a `DoNothing` Hold) build one
`Fired` each and pay that one store, inside the bench's 0.1 us quantum. The gate "R1, R2 and R3 must
not move" stands.

### N-5 - the `keyboard_hook.rs` call site

**Changes.** Section 5, section 6 (C4b); section `Revision 2`, entry I-2.

The `timer` closure of `src/hook/keyboard_hook.rs:527-529` takes only `token`, so the `at`
of the `key` closure (`:520-526`) is not in scope; `t0` (`:519`) is. C4b changes `:528`
to

```rust
with_main(|main| main.engine.on_timer(token, &QuietEnv(t0))).expect("the main state is free")
```

**No test in that module reaches the read.** The module's only timer test is
`turning_remapping_off_drops_a_pending_hold_and_a_repeated_on_keeps_it` (`:509`), whose two
`timer` calls are `:534` (`timer(first).fire == [BindAction::DoNothing]`) and `:543`
(`timer(second) == Decision::default()`). `DoNothing` is not wrapped, so
`releases_held_modifiers()` is false and the confirm read does not run; the second call fires nothing
at all. `QuietEnv`'s `os_key_down` (`:497`, every key up) is therefore never consulted, and
no env that answers `os_key_down` for held codes is added to that module.

### N-6 - anchors

Every anchor in this revision was read at `a3eea5a`, and every anchor of section `Revision 2` that
the cut keeps was re-read. Where section 1's table gives an anchor, this revision uses the table's value.
The corrections:

| Where | Revision 2 says | The line it names |
|---|---|---|
| I-2's table, input left | `Engine::reset` calls `keys.release_all()` (`src/engine/mod.rs:787-790`) | the arm is `src/engine/mod.rs:786-789`; `ResetReason::InputLeft => {` is `:786` |
| I-2's table, `release_all` | `src/engine/keys.rs:209-212` | `:209-211` |
| I-2's table, `resync_from_os` | `src/engine/keys.rs:181-207` | `:181-202` |
| I-2's table, a reload | no key record changes (`src/engine/mod.rs:786`) | `ResetReason::Reloaded => {}` is `:785` |
| I-2's table, `on_timer` | `src/engine/mod.rs:590-606` | `:590-602` |
| I-2's table, `answer_input_signals` | `src/hook/main_thread.rs:877-905` | the function is `:883-904` (its doc comment `:874-882`); the reset statement is `:896-900` |
| I-2's call sites | `src/hook/keyboard_hook.rs:528` (`&QuietEnv(t0 + at)`) | `&QuietEnv(t0)`; N-5 |
| I-2's new test | `release_unseen` at `src/engine/testing.rs:457-476` | `:457-472` |
| I-2's new test | `fail_if_stuck`, `src/engine/testing.rs:1124-1133` | `:1124-1134` |
| I-7 | `push_step(...)` (`src/engine/testing.rs:1087-1096`) | the signature is `:1087-1093`; the body ends at `:1122` |
| I-7 | `key_event_of` (`:1002`) | `key_event_of` is `:950-1015`; the `Decision` destructure is `:991` |
| I-8 | `FakeEnv::os_down` over the eight sided codes, `src/engine/testing.rs:145-160` | `os_down` is `:140-142`; `impl Env for FakeEnv` is `:145-166` and its `os_key_down` is `:150-157` |
| M-3 | `ALT_AND_WIN`, `src/engine/testing.rs:180` | `:183` |
| M-4 | `clear_released_modifiers` is `:127-143`, "`:123-126` being its doc comment" | the doc comment is `:120-126`, so D1's and D4's `:123-143` is `:120-143` |
| M-10 | the scenario at `src/engine/scenarios.rs:3081` | the test function is `:3080` (`:3081` is its first comment line); `.check_mask_rule()` at `:3084` is right |
| D12 | `daemon_injects_down`/`daemon_injects_up` (`src/engine/testing.rs:906-940`) | `daemon_injects` is `:922-936`; the two public steps are `:910` and `:917` |

Checked and right as written: `src/engine/mod.rs:405-420`, `:410`, `:558`, `:590`,
`:596`, `:794`, `:884`, `:928`, `:957`, `:1005`, `:1018`, `:1059`,
`:1196`, `:1225`, `:1272`, `:1364`, `:1408`; `src/engine/keys.rs:120-126`,
`:127-143`, `:135-138`, `:150-159`, `:181-202`, `:209-211`, `:213-216`,
`:220-225`, `:281`, `:291-296`; `src/engine/modifiers.rs:33`, `:41-50`, `:54`,
`:61`, `:113`, `:118`; `src/engine/gestures.rs:58`, `:64`, `:73-94`, `:112`,
`:129`, `:138`, `:174`, `:201`, `:208`, `:251`, `:363`, `:374`,
`:407`, `:413`, `:435`; `src/engine/winner.rs:39`, `:59`, `:94-102`, `:110`,
`:155`; `src/engine/testing.rs:140-142`, `:145`, `:150`, `:169`, `:183`,
`:186-201`, `:206`, `:330`, `:347`, `:393`, `:398`, `:452`, `:457-472`,
`:680`, `:691`, `:692-693`, `:708`, `:717`, `:775`, `:795`, `:950-1015`,
`:1023-1036`, `:1087-1093`, `:1124-1134`, `:1182`, `:1194`;
`src/hook/main_thread.rs:295`, `:319`, `:332`, `:342`, `:344`, `:348-357`, `:354`,
`:398`, `:836-858`, `:847`, `:850`, `:857`, `:883-904`, `:908-918`,
`:910`; `src/hook/keyboard_hook.rs:497`, `:509`, `:519`, `:527-529`, `:534`,
`:543`; `src/hook/keyboard_hook_callback.rs:187`, `:206`, `:313`, `:318`;
`src/platform/input.rs:20`, `:241`, `:310`, `:335`, `:364`, `:458`, `:478`,
`:582`, `:589`, `:740-765`; `src/core/windows_actions.rs:16`, `:176`, `:257`,
`:303-325`; `src/core/executor/paste.rs:25-38`, `:32`, `:38`, `:156`, `:170`,
`:194`, `:202`, `:549`, `:671`, `:1093-1094`; `src/core/executor/testing.rs:274`,
`:292`, `:323`, `:362`, `:390`, `:392`, `:410`, `:469`, `:470`,
`:510`; `src/config/loader.rs:38`, `:632-641`, `:646-657`; `src/data/binding.rs:193`;
`src/data/sequence.rs:115`, `:144`, `:156`, `:168`, `:187`, `:201`;
`src/engine/scenarios.rs:81`, `:194`, `:204`, `:1048`, `:1063`, `:1087`, `:2189`,
`:2264`, `:2288`, `:2480`, `:2493`, `:2777`, `:2787`, `:2904`, `:2921`,
`:2938`, `:3040`, `:3055`, `:3063`, `:3071`, `:3080`, `:3084`, `:4624`,
`:4634`, `:4635`, `:6666`, `:6672`; `src/engine/properties.rs:646`, `:694`,
`:720`, `:730`, `:844`, `:846`, `:850`; `src/bench.rs:265`, `:291`, `:296`,
`:609`, `:622`, `:868`; `book/src/config/actions.md:292`, `:293`, `:318`, `:323`,
`:324`, `:332`, `:353`, `:424`, `:444`.

### N-7 - the rows and the revision entries agree

**Changes.** Section 6 (C3, C5, C11).

| Row | What the row's block shows | What it must show |
|---|---|---|
| C3 | the `assert_eq` shape "the held set of an Alt+J key-down with LAlt down in Windows" | the harness-shape red of I-7: `scenario: down J at +0 ms: expected the held set [VIRTUAL_KEY(164)], got []` and `scenario: repeat LAlt at +500 ms: expected the held set [VIRTUAL_KEY(164)], got []`; no `assert_eq` shape, no I-2 line |
| C5 | `left: 2`, `right: 8` | `left: 4`, `right: 8`: at C5 `carry_out` is still the unwrapped sender and the decision is masked (I-5), so the recorded batch is the mask pair plus the two payload strokes |
| C11 | `scenario: up Q at +500 ms: expected no menu mask, got one` and `scenario: repeat Q at +500 ms: expected no menu mask, got one` | the two lines M-10 attributes: `scenario: up Q at +500 ms: expected no menu mask, got one` and `scenario: repeat Q at +1000 ms: mask true, the per-press rule says false (suppressed true, the mask window is open false)`; there is no `repeat Q at +500 ms` line |

Each row's pointer in section 6 restates the corrected text, so the pointer and the block say the same
thing.

### N-8 - D9's 13.11 anchors

**Changes.** D9, section 9.

D9's sentence about steps 3 and 8 of `actions.md` section 13.11 cites
`book/src/config/actions.md:318` (step 3, the wait: "It waits until none of the eight Shift, Ctrl, Alt
and Win keys is down, checking every 5 ms on its timer; after 3 s the paste is skipped") and `:323`
(step 8, the check: "It checks remapping, the foreground window and the modifiers again"), the same
lines as section 9's 13.11 row. The `:424` and `:444` of that sentence are the
`### 14.4 Text(...)` and `### 14.5 Paste(...)` headings, which belong to the step bullets of
sections 14.4 and 14.5 and not to 13.11's steps.

### Item 1 - the timing of the confirm read

**The smallest term the loader accepts is 1 ms.** `TIMING_RANGE_MS` is `1..=10_000`
(`src/config/loader.rs:38`), and `raw_trigger_to_trigger` (`:632-641`) sends `Tap`,
`Hold` and `DoubleTap` through `check_timing_ms` (`:646-657`), whose error text is
"`{written} is out of range: timings are 1 to 10000 ms`". `Tap(0)`, `Hold(0)` and
`DoubleTap(0)` are load errors; `max_gap_ms` and `window_ms` use the same range.

**A timer can fire before Windows has applied a key-down decided in the same drain pass.** The tree
documents the lag itself: "Windows has applied every earlier event when the hook is called for the next
one ... the event's own key lags until the hook returns, so it is never asked"
(`src/engine/keys.rs:120-126`). That guarantee covers the **next hook call**, not the main thread's
drain: the callback returns, Windows applies the key-down asynchronously, and the drain
(`src/hook/main_thread.rs:836-858`) can run `take_due_timer` (`:908-918`) in between. With
`Hold(1)` - the smallest term the loader accepts - the timer is due 1 ms after the key-down
decision, so the window is real and likely at that term. Whether the asynchronous key state has caught up
in a given pass is not observable from the daemon (unverified).

**The residual, stated.** The read can only clear a flag: `clear_released_modifiers` sets
`active[index] = false` when the OS says up (`src/engine/keys.rs:135-141`) and never sets one.
So a wrong answer loses a release for that one output - the application sees the payload with the
modifier still down, the KS-19 defect for a single event - and never leaves a key down: a cleared flag
makes the engine treat the next key-down of that modifier as a first press, exactly as the per-key-down
read already does. The owner's rule prefers a lost release to a stuck key. The read asks only about
modifiers the engine holds whose key-down was not swallowed, so a swallowed modifier (KS-14) is never
asked and never cleared. This joins section 11's risk 3.

### Item 2 - `Desk` and `FakeDesk::modifier_down`

**D9 does remove the wait and the method, so the removal is scheduled in C22.** `Desk::modifier_down`
is `src/core/executor/paste.rs:32` (the trait is `:25-38`), with the win32 impl at `:156`
and the `unreachable!` test impl at `:194`; `release_after` is `:38`, with impls at
`:170` and `:202`. The wait's call is `:549` and the post-clipboard check's term is
`:671`. `FakeDesk::modifier_down` is `src/core/executor/testing.rs:390` and pushes
`DeskCall::ModifierDown` (`:392`).

**What C22 removes, beyond what D9 already lists:**

| Removed | Anchor |
|---|---|
| `Desk::modifier_down` and its two impls | `src/core/executor/paste.rs:32`, `:156`, `:194` |
| the enumeration rows of `the_win32_desk_panics_at_every_call_under_test` (`:1085`) | `src/core/executor/paste.rs:1093-1095`, `:1099-1101` |
| `FakeDesk::modifier_down` and its `DeskCall::ModifierDown` | `src/core/executor/testing.rs:390`, `:392` |
| the three assertions | `src/core/executor/testing.rs:469`, `:470`, `:510` |
| `with_modifiers` and `hold_modifiers`, replaced by `with_held_modifiers` | `src/core/executor/testing.rs:274`, `:292` |
| the `release_after` assertion and `desk.released()` | `src/core/executor/testing.rs:483`, `:501` |

The enumeration array's arity goes from `[(&str, &dyn Fn()); 5]` to
`[(&str, &dyn Fn()); 4]`: foreground, responds, `held_modifiers`, press.

**What the rewritten fake-desk test asserts.**
`the_fake_desk_records_each_keystroke_as_keys_and_its_names` keeps its shape and its foreground and
probe assertions. `with_modifiers(&[true, false])` (`:453`) becomes
`with_held_modifiers(...)`, `hold_modifiers(true)` (`:505`) a second
`with_held_modifiers(...)`, the two `modifier_down` reads (`:469`, `:470`) two
`held_modifiers()` reads, and the `press` call (`:480`) takes the release set. The call
list is then three `foreground`, two `responds`, two `held_modifiers` and one
`press` - the new method records a `DeskCall` like every other - so
`desk.calls().len()` (`:502`) becomes **8** and `desk.foreground_reads()` (`:503`)
stays **3**. `desk.pressed()` (`:493`) stays; `desk.press_calls()` and
`desk.last_release()` (C21) replace `desk.released()`.

### Item 3 - a generic `VK_MENU` under `check_mask_rule`

**No scenario in the lane injects a generic Alt while the mask oracle is on.**
`src/engine/scenarios.rs` has `down("Alt")` at `:81`, `:2189`, `:2264` and
`:2288`, and no `down("Menu")` and no `down_generic("Alt")`; the only `down_generic`
calls are `down_generic("Ctrl")` (`:2938`) and `down_generic("Shift")` (`:3040`,
`:3055`). `physical_key` (`src/engine/testing.rs:169`) maps a generic `VK_MENU` name
to `VK_LMENU`, so `down("Alt")` injects a **sided** code and `ALT_AND_WIN`
(`src/engine/testing.rs:183`) sees it. `VK_MENU` appears in that file only inside
`KeyCombination::from_keys(vec![VK_MENU, VK_SHIFT])` (`:48`, `:1974`, `:4566`) and
the language-hotkey arguments (`:3148`, `:4362`, `:4599`, `:5113`, `:6394`,
`:6442`, `:6465`, `:6495`, `:6521`, `:6549`, `:6583`), which are
binding keys and never key events.

The one scenario that turns `check_mask_rule` on is
`a_swallowed_key_up_asks_no_mask_for_an_alt_that_windows_has_up`
(`src/engine/scenarios.rs:3080`, `.check_mask_rule()` at `:3084`), which uses
`down_swallowed_later("LAlt")` - a sided code.

**So the oracle needs no generic-Alt case, and the cut says so.** The lane's own scenarios must not
inject a generic `VK_MENU` key event while `check_mask_rule` is on; M-3's sentence stays the
rule for a future scenario that does.

### Readiness checklist, re-run after N-1, N-2 and N-3

| # | Item | Verdict | What Revision 3 changes |
|---|---|---|---|
| 15 | Red-first: each fix is preceded by a test with an exact predicted red | **ticked** | **re-justified.** Every fix still has its red with an exact text: C4b's fix is preceded by C4a's `scenario: advance 300 ms to +300 ms: expected the held set [], got [VIRTUAL_KEY(162)]` (N-2), C3's stub red is the two held lines (N-2), C7's and C23's reds are listed with the tests that produce them, and the oracle's own texts are listed for the mutations it catches (N-3) |
| 19 | Commit order lets the branch be bisected; README, default config and CHANGELOG go in the commit that changes the meaning | **ticked** | **re-justified.** C4a and C4b sit between C4 and C5 with ids of their own, so no cross-reference moves and every "Changes" line names them; C4b precedes C7, which keeps C7's end-to-end pin green; the docs commits (C6, C14, C16, C18, C22, C24) are unchanged |

The other nineteen items are unchanged from the re-run at the end of section `Revision 2`. No item is
unticked.

**Verdict.** Nothing is open: N-1 to N-8 are implemented, the three items the critic could not verify are
settled with anchors read at `a3eea5a`, and the checklist's items 15 and 19 are re-justified. The
verdict stays **CUT READY**.

**End of Revision 3.** Nothing in `<repo>` was changed by this document; the only file written is this
one.











