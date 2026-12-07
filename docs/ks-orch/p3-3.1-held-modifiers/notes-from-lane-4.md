# Notes from lane 4 (p3-3.1-input-module) for lane 5 (p3-3.1-held-modifiers)

Written by the orchestrator after the merge of lane 4 (`4f90245`, follow-up `a3eea5a`, pushed). Lane 4 is the
builder half of roadmap item 3.1; lane 5 is the modifier half and builds on it. These notes say what exists now,
what constrains the next cut, and what the three check rounds of lane 4 taught. They are not a design.

## What exists now (read the code, this is a map)

- `src/platform/input.rs` is the only place in `src` that writes a `KEYBDINPUT` and the only place that calls
  `SendInput`: `Stroke` (`Key { vk, up }`, `Unicode { unit, up }`), `Batch` (fixed capacity 16, `push_press`,
  `push_mask -> bool`, `strokes`, `clear`), `send_counted` (hook thread, counts a short batch, empties it),
  `send_strokes` (executor, any length), `input_of`, `ScanTable` (`raw: [u32; 256]`, built once on main in
  `MainThread::new`), `table()`, and the D17 flag rule with `EXTENDED_KEYS` / `EXTENDED`.
- The flag rule (cut D17): `KEYEVENTF_EXTENDEDKEY` iff `wScan != 0` and (the OS gave the `0xE0` prefix or the key is
  on Microsoft's documented list of 36). Print Screen, Pause, NumLock, Enter and right Shift are not on the list;
  Pause goes out with `wScan` `0x1D` on the measured build. Unicode records read neither the table nor the list.
- `carry_out` (`src/hook/keyboard_hook_callback.rs`) destructures `Decision { suppress, fire, timers, mask }`,
  pushes the mask into the first key batch and sends every key action through the module.

## What constrains the cut of lane 5

- `Decision` gains the sided modifiers Windows has down, from the engine's own records, with no OS read in the
  callback and no heap. The cut must say where the set is computed and what `carry_out` does with it.
- The builder of the spec (`E8, release, payload, restore, E8` in one `SendInput`) is new work in the module; the
  mask rule of lane 4 (the mask joins the first key batch of its decision) and `push_mask`'s capacity guard must
  keep holding, or the cut says what replaces them and why.
- FU-I1 (repair a short hook-thread batch) names this lane as its owner if it touches the hook path's input. The
  cut decides whether it is in scope and says so either way.
- Bench: lane 4 added R21 (the build of the masked batch), R21v (probe) and R22 (`carry_out` of one decision). Its
  gate was `H R22 p50 <= P R22 p50 + H R21 p50`, met in both rounds with H R22 p50 at 0.000 us. The spec of lane 5
  names R22m, R22 with held {LAlt} and R23, and requires that R1, R2 and R3 do not move.
- Owner answers that apply: Q1 = (b) (`PressKey` releases only its trigger's own modifiers, extras admitted by
  `allow_extra_modifiers` stay, macro steps release every held modifier); Q2 = yes (`PressKey("Ctrl+S")` on the fast
  path); Q3 = yes (known issue 66 fixed for `Tap` and `Hold`, a `DoubleTap`'s first tap stays a real lone tap);
  Q9 = yes (right Alt on an AltGr layout stops counting as Ctrl+Alt, Breaking).

## What the check rounds of lane 4 taught

1. **A rule with two terms needs a test per term.** On one build the OS-prefix term and the list term were
   indistinguishable for every real key, so removing one left the whole suite green (test round 2, M9). The pin
   was a synthetic table. Lane 5's release and restore rules have the same shape: each branch needs a case that
   only that branch produces.
2. **A pin checks values, not tokens.** The first pin for the watchdog scans only asked whether the text mentioned
   a helper call; a decoy passed it. The pin that holds counts the calls and forbids the raw-line idiom.
3. **Red-first predictions are exact or they are not predictions.** The predicted report printed `VIRTUAL_KEY(45)`
   where the cut wrote `VK_INSERT`, because the `windows` newtype formats that way. Predict the real text.
4. **An equivalent mutation is ruled, not chased.** The mask-retry loop of `carry_out` is unreachable on the current
   call graph, so replacing it by one call is an equivalent mutation; the orchestrator accepted it rather than add
   a test seam to the hook path. The cut should say which of its defensive paths are reachable and which are not.
5. **An assertion message describes the failed state.** `assert!(cond, msg)` prints `msg` when `cond` is false, so
   "carries no extended flag" is the right text for an assertion that the flag is set. This was raised twice and
   withdrawn twice; do not spend a round on it.
6. **Documents:** code permalinks are pinned to the last commit that changed production code, and the
   "Facts describe commit" lines are moved to the merge commit by the merge step, from the results analyst's
   checklist. A commit that changes only tests and comments does not move the permalinks.

## Open residuals of lane 4

FU-I1 (short batch repair), FU-I2 (per-layout table, character keys only), FU-I3 (Pause), FU-I4 (raw stroke for
feature 5), FU-I5 (Print Screen `0x0054` against `0xE037`, Pause), FU-I7 (a build that prefixes a key the list does
not name), FU-I8 (the R9 and R16 bench clauses). All are in `<orch>/phase-3/follow-ups.md` with owners.