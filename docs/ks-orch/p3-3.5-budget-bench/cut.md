# Cut: p3-3.5-budget-bench — roadmap item 3.5, part A: the fifty-binding bench rows and the over-budget counter

Branch: `perf/budget-bench` (cut from `master` 7b107c0)
Lane: 1 of 8 of Phase 3 (plan_draft.md section 3, row 1). Size S.
Book reference: roadmap item 3.5 "Hot-path budget", `book/src/roadmap.md:762`.

## Verdict

CUT READY

The baseline gate on master 7b107c0 is green (C:\projects\tmp\ks-orch\baseline-gate.txt: "cargo fmt --check clean; cargo clippy --all-targets --locked -- -D warnings no warning, no error; cargo test --locked: lib 1006 passed, 0 failed, 9 ignored; ipc_roundtrip 7 passed"). No pre-existing failure for this lane to carry. The four questions in section 12 are non-blocking: each has a recommendation and the cut implements it.

---

## 1. Spec re-located on master 7b107c0

Every line the lane spec (C:\projects\switch-rs\docs\ks-orch\p3-3.5-budget-bench\spec.md) and the scope report (docs/ks-orch/phase-3/scope/3.5-budget.md) cite, re-located. The spec was written against 252daef; master has since merged feat-text-action, fix-dialog-lang and feat-clipboard-paste, which grew `src/bench.rs`, `src/logging/counters.rs` and `src/core/windows_actions.rs`.

| Spec reference (at 252daef) | Current file:line on 7b107c0 | Status | Note |
|---|---|---|---|
| roadmap 3.5 "Hot-path budget", :727-739 | `book/src/roadmap.md:762-774` (heading :762, acceptance :770, status after Phase 1 :772, status after Phase 2 :774); the roadmap table row `book/src/roadmap.md:707` | moved | acceptance (c) is unchanged: "The callback stays under 100 us with 50 bindings" |
| `src/bench.rs` header list :1-103 | `src/bench.rs:1-132` (R1-R18 at :22-112, R27/R27l/R28 at :113-128) | moved | the new rows' doc lines go after :128 |
| `src/bench.rs` configs :229-252 | `src/bench.rs:261-284` (`bindings()` :261-265, TYPING_CONFIG :270-278, GESTURE_CONFIG :280-284) | moved | |
| `src/bench.rs` adapter helpers :350-390 | `src/bench.rs:380-422` (`call_keyboard_callback` :382, `call_injected_callback` :389, `call_callback_with` :395-422) | moved | |
| `src/bench.rs` driver :1144-1299 | `src/bench.rs:1300-1504` (`latency_bench` :1302, the row table :1311-1482, `main.refresh_foreground()` :1360, the output :1485-1503) | moved | grew by the R27/R28 lanes |
| `from_ron_str` and `sort_by_specificity` :229-233 | `src/config/loader.rs:223` and `src/engine/mod.rs:504`; the bench wrapper `src/bench.rs:261-265` | moved | |
| `Binding::new_auto_blocker` (`engine/mod.rs:1105-1108`) | `src/data/binding.rs:159-171`; `BlockerMode` `src/data/binding.rs:72-79`; the loader's use `src/config/loader.rs:402` | moved | the scope's citation pointed at a test in `engine/mod.rs`, not at the constructor |
| `main.refresh_foreground()` :1200-1202 | `src/bench.rs:1360`; the method `src/hook/main_thread.rs:773-775` | moved | |
| `src/platform/foreground.rs:157-158` (the title path reads None) | `src/platform/foreground.rs:156-161` (`read_title`; the own-process None at :157-158) | unchanged | |
| `src/bench.rs:14-18` (no hook, no injection) | `src/bench.rs:14-18` | unchanged | the claim stays true after this lane |
| `src/bench.rs:509-520` (`per_call`) | `src/bench.rs:541-551` | moved | the batch-timing helper R17f reuses |
| `src/bench.rs:394-482` (the adapter rows bind one) | `src/bench.rs:426-498` (R4 :426, R5 :448, R9/R10 :467, R11 :485) | moved | |
| `src/bench.rs:238-246` (TYPING_CONFIG) | `src/bench.rs:270-278` | moved | |
| `src/bench.rs:432-449` (R9/R10 bind keys only) | `src/bench.rs:467-481` | moved | |
| `src/bench.rs:38-44` (R8 runs normal, then highest) | the header `src/bench.rs:38-44`; the driver `src/bench.rs:1266-1267` | unchanged | |
| `src/core/windows_actions.rs:148-165` (`FastAction::run` only records under test) | `src/core/windows_actions.rs:192-219` (the `cfg(test)` arm :202-203) | moved | |
| `src/core/windows_actions.rs:168-174` (FAST_ACTIONS_RUN) | `src/core/windows_actions.rs:221-227`; `fast_actions_run()` :229-233 | moved | the drain between samples |
| `src/logging/counters.rs` enum :23 | `src/logging/counters.rs:23` (the enum now :23-75, `SLOTS = 13` at :19) | unchanged | |
| `ALL` :74 | `src/logging/counters.rs:79-93` | moved | |
| `warns` :92-106 | `src/logging/counters.rs:98-114` | moved | |
| Display :110-128 | `src/logging/counters.rs:117-135` | moved | |
| `summary` :248-271 | `src/logging/counters.rs:261-281` | moved | |
| `keyboard_hook_callback.rs:438-439` (`record_callback(ran)`) | `src/hook/keyboard_hook_callback.rs:439-440`; `ran` is computed at :439 | moved | the counter is bumped next to it |
| `keyboard_hook_callback.rs:471-473` (`late_callback`, the pure helper) | `src/hook/keyboard_hook_callback.rs:472-474` | moved | the new pure helper sits next to it |
| `Cargo.toml:45` (`Win32_UI_WindowsAndMessaging`) | `Cargo.toml:45` | unchanged | no new feature, no new dependency |
| `logging::tests::the_functions_on_the_hook_path_log_nothing` | `src/logging/mod.rs:404-405` (the test at :405) | unchanged | |
| the `keyboard_hook_callback.rs` no-`log::` scan | `src/logging/mod.rs:364-394`, inside `only_the_startup_banner_prints_outside_src_bin` (`src/logging/mod.rs:334`) | unchanged | there is no separate test for it: the callback file's scan is part of that one test. The spec names it as if it were separate; the cut treats it as the same test |
| `book/src/config/errors.md` counters line near :231 | `book/src/config/errors.md:272` | moved | |
| `src/logging/mod.rs:49` (the writer reports every 60 s) | `src/logging/mod.rs:49` (`REPORT_PERIOD`) | unchanged | |
| `src/engine/mod.rs:860`, `:892` (the sequence/chord `when:` before the match) | `src/engine/mod.rs:860`, `:892` | unchanged | the rule p3-3.2-seq-chord-matching changes (plan C1) |
| `src/engine/winner.rs:79-84` (a `keys` binding's `when:` after the match) | `src/engine/winner.rs:79-84` | unchanged | |
| `p2-2.2-timers/results.md:191` (R1-R3 at the `Instant` floor) | the Phase 2 lane archive lives in the repo at `docs/ks-orch/p2-2.2-timers/results.md`; `C:\projects\tmp\ks-orch` holds only `phase-3`, `baseline-gate.txt` and `OWNER-DECISIONS.md` on this machine | moved | the archive copy in the repo is the one to read |
| the D10/D14/D13 bench rules | `docs/ks-orch/p2-2.2-timers/cut.md:179-196` (D10, the comparison rule at :194), `docs/ks-orch/p2-2.3-control-window/cut.md:392-421` (D14, the table at :405-414), `docs/ks-orch/p2-2.5-latency-trim/cut.md:823-854` (D13) | moved | the `<orch>` copies of the Phase 2 lanes are not on this machine; the repo's `docs/ks-orch/` archive is |

Stale claims in the scope report that the cut corrects, with the evidence: the scope's `engine/mod.rs:1105-1108` citation for `new_auto_blocker` points at a test, not the constructor (`src/data/binding.rs:159`); the scope's `windows_actions.rs:148-165` and `:168-174` moved to `:192-219` and `:221-233`; the scope's `counters.rs` line numbers (`:74`, `:92-106`, `:110-128`, `:248-271`) moved to `:79-93`, `:98-114`, `:117-135`, `:261-281`.

---

## 2. Goal and non-goals

### Goal

1. The bench can measure the hot path with 50 bindings: new rows R19, R19b, R19c, R19w (the key path through `keyboard_hook_callback` with a fifty-binding config), R19e (the engine alone, batch-timed), plus the evidence rows R17f (`GetForegroundWindow`) and R17p (`PostMessageW` to the bench's own window).
2. The daemon counts, in the field, the keyboard callbacks that ran 100 us or more, split by whether the callback ran an action on its own thread, so that the owner can tell a slow decision path from a slow action.
3. The numbers exist for every later Phase 3 lane: each of them runs the bench on its parent and on its HEAD and compares against the R19 family.

### Non-goals

- The `when:`-after-match rule for `sequence` and `chord`. It belongs to p3-3.2-seq-chord-matching (plan section 2, C1); there is no second 3.5 lane.
- Any change to the matching, the suppression, the gestures or the config semantics. The lane changes no behaviour a user can see, except that the counters line of `daemon.log` gains two fields and may now be written at [INFO] where it was silent.
- F3 (the foreground race of known issue 80). This lane measures the cost of the call (R17f) and nothing else; the decision to keep row 80 declared is D4 of the phase plan, and the manual check belongs to the owner's batch.
- The closure rows of the item (the witness skip, FU-4, U1): the Phase 3 book sync closes them.
- The mask-per-press rule (roadmap follow-up, to p3-3.1-held-modifiers) and `block_default` on `sequence`/`chord` (to p3-3.4-compiled-bindings).

### Later items that depend on this lane

| Lane | What it takes from this lane |
|---|---|
| p3-3.2-seq-chord-matching | the R19w gate: "H R19w p50 <= H R19 p50 + 0.1 us". It is the row that shows what the before-match rule costs every key, and the row that proves the rule is gone. Without this lane there is nothing to compare. |
| p3-3.4-compiled-bindings | the R19 family as the baseline of a `by_vk[256]` index: the row must not move when the engine's per-key work becomes proportional to the bindings on that key (plan C15). |
| p3-3.4-groundwork, p3-3.1-input-module, p3-3.1-held-modifiers, p3-3.3-launch-de-elevate, p3-3.4-zero-alloc | the parent/HEAD bench comparison over the whole table, now including the R19 family, on the rules of `CLAUDE.md:93-99`. |
| the Phase 3 book sync | the field evidence of the two new counters (F-16), the R17f figure (F-3), and the status lines of roadmap item 3.5. |

### Follow-ups this lane leaves (not in this lane)

| # | Source | What | Where it goes |
|---|---|---|---|
| FU-A | 3.5 scope F-17 | R8 runs its two priorities one after the other, so the priority comparison may be confounded by the run order. An ABAB interleave would settle it. | Deferred out of this lane: the row is opt-in (`KS_BENCH_LOAD=1`) and loads every core for seconds on the owner's machine, and the comparison it settles (open question 14) is already decided by 2.5's ruling L1. It reopens nothing. → the Phase 3 book sync, as an open evidence row. |
| FU-B | 3.5 scope F-14 | R16m: R16 with one injected modifier held. | Deferred: R16 starts a watchdog per sample (about 0.25 s per sample, `src/bench.rs:761`), so the row would add about four minutes to the bench run for a value that belongs to new feature 6 (`HoldModifier`), which is not in Phase 3. → new feature 6. |
| FU-C | 3.5 scope F-6 | The mask is sent per swallowed event, repeats included. | → p3-3.1-held-modifiers, item 8 (plan C5). Out of 3.5. |
| FU-D | 3.5 scope F-9 | The D10 property coverage (`Unnoticed` passes with D10 reverted). | → p3-3.4-groundwork, item 5 (plan C6). |
| FU-E | 3.5 scope F-11 | `Launch`/`OpenUrl` clone their payload at the firing. | → p3-3.4-zero-alloc, item 1 (plan C4). |

---

## 3. Decisions

### D1: the row set is R19, R19b, R19c, R19w, R19e, R17f, R17p — no other id

**What.** The seven rows of the phase plan's allocation (`plan_draft.md:222-223`): R19, R19b, R19c, R19w, R19e (the fifty-binding family) and R17f, R17p (the evidence rows). No new id is invented; R20-R26 belong to other lanes (plan section 4) and R27/R28 are taken (`src/bench.rs:1462-1481`).

**Why.** The ids are the phase plan's central allocation (plan section 2, C2). A lane that invents an id makes the later lanes' comparisons ambiguous.

**Alternatives rejected.** A single row R19 with all the cases folded in: the rows would then not be comparable one by one, and the lane-B gate (R19w against R19) needs two rows with identical construction.

**Cost.** Six new row functions and six driver entries.

### D2: the fifty-binding config is two RON literals plus four programmatic blockers

**What.** `BUDGET_CONFIG` and `BUDGET_TITLE_CONFIG` are two RON strings in `src/bench.rs`, 46 bindings each; the bench appends four auto-blockers built with `Binding::new_auto_blocker` (`src/data/binding.rs:159`) and calls `sort_by_specificity` (`src/engine/mod.rs:504`). The exact text is in section 3.2.

**Why.**
- The count must be exactly 50 and the same on every machine. The loader adds an auto-blocker only for an entry that sets `block_original_combo` (`src/config/loader.rs:356-362`), and the config sets none, so `from_ron_str` (`src/config/loader.rs:223`) consults no hotkey lookup, reads no registry and adds no blocker of its own. The four blockers are therefore built in code, where their hotkeys are known.
- The hotkeys of the blockers (`Ctrl+Alt+Delete`, `Ctrl+Esc`, `Alt+Tab`, `Ctrl+Shift+Escape`) are hotkeys the owner may have; the loader's own lookup would make the config's shape depend on the machine's registry.

**Alternatives rejected.**
- `from_ron_str_with_hotkeys(text, &|_| None)` (`src/config/loader.rs:232`): also registry-free, but it hides the point. The cut uses `from_ron_str` as the spec says, and the config's shape keeps it registry-free.
- One literal plus a programmatic edit of four bindings: it would need the four bindings to be found by index or by a marker, which is brittle.

**Cost.** Two ~50-line RON literals in the bench file, and one unit test that pins their shape.

### D3: the config is exactly 50 bindings, and the keys are disjoint

**What.** 2 template + 20 plain `keys` + 8 `keys` with a `when:` + 8 deferred + 4 chords + 4 sequences = 46 in RON, plus the 4 blockers = 50. Every key is used by at most one binding, no binding matches a bare letter, and the letter A is bound by nothing, so "A unbound" is true.

**Why.**
- The acceptance line counts 50 bindings (`book/src/roadmap.md:770`). "About 28" and "about 8" of the spec (`spec.md:14-18`) are read as 28 `keys` combos of which 8 carry a `when:`, which makes the total exactly 50.
- Disjoint keys keep the rows unambiguous: R19b presses F5, whose only binding is the conditional one; R19c presses F9, whose only binding is the chord. If two bindings shared a key, the winner election (`src/engine/winner.rs:59-88`) would decide which one the row measures.
- The plain `keys` combos all carry a modifier, so a bare letter (the typing script of R19e, the unbound A of R19) matches none of them. A bare letter binding would make R19's "unbound A" false.

**Alternatives rejected.** Reusing letters for the chords and sequences (F9-F16 are needed by the chords, and a chord key that a `keys` binding also uses is ambiguous): the cut gives the chords and the sequences keys of their own.

**Cost.** The key map below is fixed; a change to it changes every row.

### D4: the counter is two counters, split by whether the callback ran an action on its own thread

**What.** `Counter::CallbackOverBudget` (`callback_over_budget`): a keyboard callback of 100 us or more that ran no action on the hook thread. `Counter::CallbackOverBudgetWithAction` (`callback_over_budget_with_action`): a keyboard callback of 100 us or more that did run one (a `FastAction` inline, or the menu mask key). Both are INFO counters (`warns` false). The split comes from `carry_out` returning whether it ran an action (`src/hook/keyboard_hook_callback.rs:304`, `dispatch` :327-335`).

**Why.**
- The field question the counter exists for is whether a slow callback violates acceptance (c) ("the callback stays under 100 us with 50 bindings") or whether it is the action's own `SendInput`/`PostMessageW`. The split answers it; one counter does not. Under `cfg(test)` an action is only recorded (`src/core/windows_actions.rs:201-203`), so no bench can measure the action's cost: only the daemon can, and only if the counter says which kind of callback it was.
- The split is cheap: `dispatch` already matches on `action.as_fast()` (`src/core/windows_actions.rs:240`); returning a bool from it and from `carry_out` adds a register, no allocation and no second call to `as_fast()`.

**Alternatives rejected.**
- One counter (`callback_over_budget`): simpler, but the field line then cannot say whether the tail is the decision path, and the acceptance line cannot be judged from the field at all.
- Splitting by "the decision fired something" (fast or queued): a queued slow action costs a `try_send` on a bounded channel (`src/core/executor/mod.rs:248-268`), which is not an action run; the split would put a queueing stall in the "decision work" bucket, which is exactly the confusion the counter exists to remove.

**Cost.** One more column in the INFO line, one more atomic slot (`SLOTS` 13 → 15), and `carry_out`'s signature changes (`src/hook/main_thread.rs:853` ignores the result).

### D5: the budget lives next to the other callback-time constant, and the compare is a pure helper

**What.** `pub const CALLBACK_BUDGET: Duration = Duration::from_micros(100);` and `pub fn over_budget(ran: Duration) -> bool { ran >= CALLBACK_BUDGET }` in `src/logging/counters.rs`, next to `SLOW_CALLBACK` (`src/logging/counters.rs:140`). The callback calls `counters::over_budget(ran)` next to `counters::record_callback(ran)` (`src/hook/keyboard_hook_callback.rs:440`).

**Why.** The counters module already owns the callback-time thresholds, and the pure predicate is unit-testable beside the counter's own tests. The threshold is "100 us or more is over the budget", because acceptance (c) says "under 100 us".

**Alternatives rejected.** The helper in `keyboard_hook_callback.rs` beside `late_callback` (:472): two thresholds for the same callback in two modules is worse than one.

**Cost.** Two public items in `counters` and one call on the hook path.

### D6: R19 and R19w are constructed identically, so the lane-B gate is an exact comparison

**What.** R19 times the unbound A's key-down **and** key-up (alternating, both timed) with `BUDGET_CONFIG`. R19w times the same cycle with `BUDGET_TITLE_CONFIG`. R19b times the key-down of F5 only (the key-up is called, not timed, like R9/R10 at `src/bench.rs:467-481`). R19c times the key-down of F9 only.

**Why.** The scope report writes R19w as "R19 key-down only" (`scope/3.5-budget.md:214`) while the spec writes R19 as "unbound A down and up" (`spec.md:19`). If R19 mixes the down and the up and R19w times only the down, the lane-B gate "H R19w p50 <= H R19 p50 + 0.1 us" compares two different things and cannot be judged. With identical construction the two rows differ only in the config, which is what the gate is about.

**Alternatives rejected.** R19 key-down only, as the scope writes: then the acceptance "the callback stays under 100 us" would be judged on half the callbacks, and the key-up's cost with 50 bindings would go unmeasured. The spec's wording wins.

**Cost.** R19's p50 is the mean of the down and the up costs, which the report states.

### D7: R19b's winner is a binding whose `when:` holds

**What.** F5's binding is `(keys: "F5", action: DoNothing, when: Not(AppEquals("no-such.exe")))`. The condition holds on any machine but one running `no-such.exe`, so F5's key-down is decided, the binding wins, its action is recorded and the key is swallowed.

**Why.** "A bound key-down whose winner has a `when:`" (`spec.md:20`) is only a winner if the condition holds; with a false condition there is no winner and the row would measure only the matching. The `Not` form needs no knowledge of the machine's foreground app.

**Alternatives rejected.** `when: AppEquals("no-such.exe")` (always false): the row would then measure the matching plus one cache read, and never the firing path.

**Cost.** One action recorded per sample; the row drains `fast_actions_run()` between samples (`src/core/windows_actions.rs:229-233`).

### D8: R19c's chord is started before the samples, so no timer is armed inside them

**What.** The chord `(keys: ["F9", "F10"], window_ms: 10000)` is started by one untimed key-down of F9 before the timed samples; every timed sample is then a `Pending` chord key (`src/engine/chords.rs:96-113`): suppressed, and no waitable timer armed.

**Why.** A `Started` chord arms a `SetWaitableTimer` on the main thread inside the timed region (`src/engine/mod.rs:901-907`). The first sample would carry that cost and the rest would not, so the row's mean would depend on how long the chord's window lasts. Starting the chord outside the timing makes every sample the same work.

**Alternatives rejected.** A 50 ms window (the default): the entry would expire during the row and the next press would start a new chord, arming a timer again.

**Cost.** One armed timer per row (it never fires; the bench's main thread does not run its loop for this row).

### D9: R19e is batch-timed, 1000 events per sample

**What.** R19e times `Engine::on_key` over the bench's typing script (`src/bench.rs:288-309`) with `BUDGET_CONFIG`, 1000 events per sample, the sample being the whole batch divided by 1000. A fresh `Engine` per sample.

**Why.** R1-R3 sit at the 0.1 us `Instant` floor (`docs/ks-orch/p2-2.2-timers/results.md:191`, the archive copy), so a per-event measure cannot tell a change from noise. The batch is the same trick `per_call` uses (`src/bench.rs:541-551`).

**Cost.** 2000 samples x 1000 events = two million engine calls, about two seconds.

### D10: the evidence rows are read-only or self-directed

**What.** R17f times one `GetForegroundWindow` per sample (batch-timed, 1000 calls per sample, like R17t/R17a at `src/bench.rs:554-569`). R17p times one `PostMessageW` to a message-only window of the bench thread, drained outside the timing (the R15 pattern at `src/bench.rs:786-891`, with its own class and a trivial procedure).

**Why.** Both are the cost of what a fired `Sequence`/`SwitchLanguage` does on the hook path (`src/core/executor/mod.rs:93-99`, `src/system/system_function.rs:45-61`), which no bench can measure directly. Neither installs a hook nor injects input, so `src/bench.rs:14-18` stays true.

**Cost.** One more window class in the bench file; the R17p row drains its queue after each timed post, untimed.

### D11: the R19 family runs after `main.refresh_foreground()` and probes the title

**What.** The R19 family is added to the driver after `main.refresh_foreground()` (`src/bench.rs:1360`). Before R19w, the bench reads the foreground title once, untimed, and puts "the foreground title is read" or "the foreground window has no title" into the row's text, as R17c and R17g do (`src/bench.rs:1443-1460`).

**Why.** The title path reads `None` for a window of the daemon's own process or a window without a title (`src/platform/foreground.rs:156-161`); the row would then measure the cheap path and the `what` text would not say so. The probe makes the row self-describing.

**Cost.** One untimed read.

### D12: the optional rows R8-ABAB and R16m are not in this lane

**What.** Neither is implemented. The reasons and the homes are in section 2 (FU-A, FU-B).

**Why.** R8-ABAB needs `KS_BENCH_LOAD=1`, which loads every core for seconds on the machine the owner works on; it settles a confound in a comparison no lane gates on (2.5's ruling L1 already fixed the priority). R16m starts a watchdog per sample (`src/bench.rs:761`, about 0.25 s per sample), which would add about four minutes to the bench run for a value that belongs to new feature 6.

**Cost.** Two open evidence rows in the Phase 3 book sync.

### 3.2 The exact fifty bindings

`BUDGET_CONFIG` (46 bindings in RON; the four blockers are appended in code):

```ron
( bindings: [
    // 1-2: the template's two, without block_original_combo (the registry).
    (keys: "CapsLock", action: SwitchLanguage),
    (keys: "Shift+CapsLock", action: ToggleCapsLock),

    // 3-22: 20 plain keys combos, letters with Ctrl/Alt/Shift/Win.
    (keys: "Ctrl+A", action: DoNothing),
    (keys: "Ctrl+B", action: DoNothing),
    (keys: "Alt+C", action: DoNothing),
    (keys: "Alt+D", action: DoNothing),
    (keys: "Shift+E", action: DoNothing),
    (keys: "Shift+F", action: DoNothing),
    (keys: "Win+G", action: DoNothing),
    (keys: "Win+H", action: DoNothing),
    (keys: "Ctrl+Alt+I", action: DoNothing),
    (keys: "Ctrl+Alt+J", action: DoNothing),
    (keys: "Ctrl+Shift+K", action: DoNothing),
    (keys: "Ctrl+Shift+L", action: DoNothing),
    (keys: "Alt+Shift+M", action: DoNothing),
    (keys: "Alt+Shift+N", action: DoNothing),
    (keys: "Ctrl+Win+O", action: DoNothing),
    (keys: "Ctrl+Win+P", action: DoNothing),
    (keys: "Ctrl+Q", action: DoNothing),
    (keys: "Alt+R", action: DoNothing),
    (keys: "Shift+S", action: DoNothing),
    (keys: "Win+T", action: DoNothing),

    // 23-30: 8 keys combos with a when:.
    (keys: "F1", action: DoNothing, when: AppEquals("no-such.exe")),
    (keys: "F2", action: DoNothing, when: TitleContains("no-such-title")),
    (keys: "F3", action: DoNothing, when: And([
        AppEquals("no-such.exe"),
        TitleContains("no-such-title"),
    ])),
    (keys: "F4", action: DoNothing, when: Or([
        AppEquals("no-such.exe"),
        TitleContains("no-such-title"),
    ])),
    (keys: "F5", action: DoNothing, when: Not(AppEquals("no-such.exe"))),
    (keys: "F6", action: DoNothing, when: Not(TitleContains("no-such-title"))),
    (keys: "F7", action: DoNothing, when: And([
        AppEquals("no-such.exe"),
        Not(TitleContains("no-such-title")),
    ])),
    (keys: "F8", action: DoNothing, when: Or([
        AppEquals("no-such.exe"),
        Not(TitleContains("no-such-title")),
    ])),

    // 31-38: 8 deferred gestures (Tap, Hold, DoubleTap).
    (keys: "F17", action: DoNothing, trigger: Tap(200)),
    (keys: "F18", action: DoNothing, trigger: Hold(200)),
    (keys: "F19", action: DoNothing, trigger: DoubleTap(250)),
    (keys: "F20", action: DoNothing, trigger: Tap(150)),
    (keys: "F21", action: DoNothing, trigger: Hold(300)),
    (keys: "F22", action: DoNothing, trigger: DoubleTap(200)),
    (keys: "F23", action: DoNothing, trigger: Tap(250)),
    (keys: "F24", action: DoNothing, trigger: Hold(250)),

    // 39-42: 4 chords, no when:.
    (chord: (keys: ["F9", "F10"], window_ms: 10000), action: DoNothing),
    (chord: (keys: ["F11", "F12"], window_ms: 50), action: DoNothing),
    (chord: (keys: ["F13", "F14"], window_ms: 50), action: DoNothing),
    (chord: (keys: ["F15", "F16"], window_ms: 50), action: DoNothing),

    // 43-46: 4 sequences, no when:.
    (sequence: (steps: ["Ctrl+U", "Ctrl+V"], max_gap_ms: 500), action: DoNothing),
    (sequence: (steps: ["Ctrl+W", "Ctrl+X"], max_gap_ms: 500), action: DoNothing),
    (sequence: (steps: ["Ctrl+Y", "Ctrl+Z"], max_gap_ms: 500), action: DoNothing),
    (sequence: (steps: ["Alt+U", "Alt+V"], max_gap_ms: 500), action: DoNothing),
] )```

The four blockers, appended in code after the RON is loaded. Every hotkey names its modifiers with the generic codes, which become `AnySide` in `KeySpec` (`src/data/key_spec.rs:173-181`), as a hotkey must (`src/engine/matching.rs:94-96`):

```rust
for hotkey in [
    KeyCombination::from_keys([VK_CONTROL, VK_MENU, VK_DELETE]),  // Ctrl+Alt+Delete
    KeyCombination::from_keys([VK_MENU, VK_TAB]),                 // Alt+Tab
    KeyCombination::from_keys([VK_CONTROL, VK_SHIFT, VK_ESCAPE]), // Ctrl+Shift+Escape
    KeyCombination::from_keys([VK_CONTROL, VK_ESCAPE]),           // Ctrl+Esc
] {
    bindings.push(Binding::new_auto_blocker(hotkey, BlockerMode::Swallow));
}
```

`KeyCombination::from_keys` is `pub` (`src/data/key_combination.rs:50`) and takes `impl Into<KeySpec>`; `VIRTUAL_KEY` is such a type (`src/data/key_spec.rs:173`). The four hotkeys are fixed by this cut; the developer does not choose them.

`BUDGET_TITLE_CONFIG` is the same 46 bindings with exactly four clauses added:

| Binding | Clause |
|---|---|
| chord `["F9", "F10"]` (the first chord) | `when: TitleContains("no-such-title")` |
| chord `["F13", "F14"]` (the third chord) | `when: TitleContains("no-such-title")` |
| sequence `["Ctrl+U", "Ctrl+V"]` (the first sequence) | `when: TitleContains("no-such-title")` |
| sequence `["Ctrl+Y", "Ctrl+Z"]` (the third sequence) | `when: TitleContains("no-such-title")` |

Nothing else differs. The four are chords and sequences because those are the kinds whose `when:` is asked before their keys are compared (`src/engine/mod.rs:860`, `:892`); a `keys` binding's `when:` is asked only after its keys match (`src/engine/winner.rs:79-84`), so it costs nothing on an unrelated key.

The RON syntax is the loader's: `when:` variants `Always`, `AppEquals(..)`, `TitleContains(..)`, `TitleEquals(..)`, `Not(..)`, `And([..])`, `Or([..])` (`src/config/default_config.ron:234-245`, `src/config/schema.rs:163-171`); `trigger: Tap(200)` / `Hold(200)` / `DoubleTap(250)` (`src/data/trigger.rs:17-32`); `chord: (keys: [..], window_ms: N)` and `sequence: (steps: [..], max_gap_ms: N)`, `window_ms` and `max_gap_ms` from 1 to 10000 (`src/config/default_config.ron:19-23`).

---

## 4. Win32 API choices

No new API and no new feature: every call below is already made by `src/bench.rs` today, and `Win32_UI_WindowsAndMessaging` is in `Cargo.toml:45`.

| Purpose | `windows` path | Feature (present?) | Thread | Errors | Doc link |
|---|---|---|---|---|---|
| the foreground window (R17f, and the title probe) | `windows::Win32::UI::WindowsAndMessaging::GetForegroundWindow() -> HWND` (already at `src/bench.rs:1439`) | `Win32_UI_WindowsAndMessaging` (yes, `Cargo.toml:45`) | the bench thread | none: a null handle with no foreground window; the row reports "NOT MEASURED" as R17c/R17g do | https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getforegroundwindow |
| the post of R17p | `windows::Win32::UI::WindowsAndMessaging::PostMessageW(Some(hwnd), msg, WPARAM, LPARAM) -> Result<()>` (already at `src/bench.rs:876`) | same | the bench thread, to its own window | `Err` → the row's `expect`; the window is the bench's own, so it cannot fail | https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-postmessagew |
| R17p's message-only window | `CreateWindowExW(.., Some(HWND_MESSAGE), ..) -> Result<HWND>`, `RegisterClassW`, `DestroyWindow`, `UnregisterClassW` (already at `src/bench.rs:832-889`) | same | the bench thread | asserted; the class name is a new static literal `w!("ks-bench-r17p")` | https://learn.microsoft.com/en-us/windows/win32/winmsg/window-features#message-only-windows |
| the drain of R17p (outside the timing) | `PeekMessageW(&mut msg, Some(hwnd), 0, 0, PM_REMOVE) -> BOOL`, `DispatchMessageW(&msg)` (already at `src/bench.rs:878-879`) | same | the bench thread | none | https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-peekmessagew |
| the title the daemon reads (not the bench) | `GetWindowTextW` (`src/platform/foreground.rs:174`) | same | the daemon's hook thread, once per event that asks a title condition | none | https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getwindowtextw |
| the gesture timer R19c arms once (unchanged) | `SetWaitableTimer` through `src/platform/timers.rs` | `Win32_System_Threading` (yes, `Cargo.toml:59`) | the main thread (the bench thread is the main thread in the bench) | unchanged | https://learn.microsoft.com/en-us/windows/win32/api/synchapi/nf-synchapi-setwaitabletimer |

No elevation, UIPI, pipe DACL or token question arises: the lane reads the foreground window and posts to its own message-only window, both inside the bench process. The `SendInput` sentinel (`core/constants.rs`) plays no part: the lane injects nothing.

---

## 5. Touch set

| File | Change | Why |
|---|---|---|
| `src/bench.rs` | the two config literals, the four blockers, the seven rows, the header doc lines, the driver entries, the composition test | D1-D3, D6-D11 |
| `src/logging/counters.rs` | `SLOTS` 13 → 15, the two new variants, `ALL`, `slot()`, `warns()`, the two Display arms, `CALLBACK_BUDGET`, `over_budget()`, the updated tests | D4, D5 |
| `src/hook/keyboard_hook_callback.rs` | `carry_out` and `dispatch` return whether an action ran; the callback bumps the counter next to `record_callback(ran)` | D4 |
| `src/hook/main_thread.rs` | the one call site of `carry_out` (`:853`) ignores the new return value | D4 |
| `src/logging/writer.rs` | the three tests that print the counters line (`:360`, `:384`, `:399`) carry the two new fields | the log line's format changes |
| `CHANGELOG.md` | `[Unreleased]` → Added (the rows and the counters, roadmap 3.5) and Changed (the INFO rule of the counters line) | the visible change |
| `book/src/config/errors.md` | the counters line (`:272`) and the description of the two new counters | the log line's format changes |
| `book/src/build-and-run.md` | the counters line (`:147`) and "twelve counts" → "fifteen counts" | the log line's format changes; the "twelve" is already stale (13 today) |
| `book/src/glossary.md` | "Thirteen atomic counts" → "Fifteen atomic counts" and the two new counters (`:135`) | the log line's format changes |
| `README.md` | the counters paragraph (`:888-897`): the two new counters and the INFO rule | the log line's format changes |
| `src/config/default_config.ron` | **unchanged** | no config change in this lane |
| `book/src/roadmap.md`, `book/src/architecture.md`, `book/src/config/known-issues.md` | **unchanged** | non-config pages: the Phase 3 book sync (the item's status, the closures, the field evidence) |
| `Cargo.toml` | **unchanged** | no new dependency, no new feature |

---

## 6. Commits, in order

Each commit is green on `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings` and `cargo test --locked`, except the two declared red commits. The bench is an ignored test (`src/bench.rs:1300-1302`): it is counted apart and never a pass.

**1. `test: the fifty-binding budget config has the documented shape`** (red)
- File: `src/bench.rs`, a new `#[cfg(test)] mod tests` at the bottom.
- Two tests: `the_budget_config_has_fifty_bindings_of_the_documented_kinds` and `the_title_budget_config_differs_only_in_four_title_conditions`. They call `budget_bindings()` and `budget_title_bindings()`, which do not exist yet.
- The first asserts: 50 bindings; 4 of them `is_auto_blocker()`; 8 with a `condition` that is not `Always`; 8 with a `trigger` that is not `Immediate`; 4 `BindingKind::Chord`; 4 `BindingKind::Sequence`; 44 `BindingKind::Combo`; and no binding whose trigger key is a bare A (the R19 key).
- The second asserts: 50 bindings, the same kind counts, and exactly four bindings whose `condition` mentions a title, all four of them a chord or a sequence.
- PREDICTED RED: `error[E0425]: cannot find function 'budget_bindings' in this scope` and `error[E0425]: cannot find function 'budget_title_bindings' in this scope`, two errors in `src/bench.rs`. `cargo test --locked` fails to build the lib test target ("could not compile 'key-switch-rs' (lib test) due to 2 previous errors"); no test runs. `cargo clippy --all-targets` fails with the same two errors. This is the declared red commit.

**2. `bench: the fifty-binding budget config, in one place`** (green)
- File: `src/bench.rs`.
- Adds `BUDGET_CONFIG` and `BUDGET_TITLE_CONFIG` (section 3.2), `budget_bindings()` and `budget_title_bindings()`: `from_ron_str` (`src/config/loader.rs:223`), then the four blockers of `Binding::new_auto_blocker` (`src/data/binding.rs:159`), then `sort_by_specificity` (`src/engine/mod.rs:504`).
- Commit 1's two tests go green.

**3. `bench: rows R19, R19b, R19c and R19w, the fifty-binding key path`** (green)
- File: `src/bench.rs`.
- Four row functions and four driver entries, plus the header doc lines (after `src/bench.rs:128`).
- R19: `get_hook().update_bindings(budget_bindings())`, then 2000 samples of the unbound A's key-down and key-up, alternating, both timed (the R12 cycle, `src/bench.rs:502-514`).
- R19b: the same bindings; F5's binding wins from the first press (its `when:` holds, D7), so every sample is the same work and no pre-press is needed; 2000 samples of F5's key-down timed, F5's key-up called untimed; `fast_actions_run()` drained after every sample.
- R19c: the same bindings; one untimed key-down of F9 before the samples (it starts the chord, D8); 2000 samples of F9's key-down timed, F9's key-up called untimed.
- R19w: `get_hook().update_bindings(budget_title_bindings())`; the title probe (D11) and then 2000 samples of the unbound A's key-down and key-up, alternating, both timed - the same construction as R19.
- The rows run after `main.refresh_foreground()` (`src/bench.rs:1360`), in the same `rows.extend([...])` block.
- The developer's probe: after this commit, run the bench once and record R19, R19b, R19c and R19w into the lane's `bench-dev-probe.md`. That first-run figure is the probe `CLAUDE.md:99` asks for a new bound, and the cut's statement of it.

**4. `bench: rows R17f and R17p, the cost of a foreground read and a post`** (green)
- File: `src/bench.rs`.
- R17f: `per_call(2000, 1000, || GetForegroundWindow())`, the R17t/R17a pattern (`src/bench.rs:554-569`); the row's text says "NOT MEASURED" when there is no foreground window (an untimed read before and after the samples, as R17c does at :575-582`).
- R17p: its own message-only window (`w!("ks-bench-r17p")`) with a trivial procedure; each sample times one `PostMessageW` and drains the queue afterwards, untimed.
- Both are evidence rows.

**5. `test: a callback of 100 us or more is over the budget`** (red)
- Files: `src/logging/counters.rs` (test module only).
- `a_callback_of_the_budget_is_over_it`: `over_budget(Duration::from_micros(99))` is false, `over_budget(Duration::from_micros(100))` is true, `over_budget(Duration::from_micros(101))` is true, and `over_budget(Duration::ZERO)` is false.
- `the_over_budget_counters_are_named_and_do_not_warn`: `Counter::CallbackOverBudget` and `Counter::CallbackOverBudgetWithAction` exist, their `Display` is `callback_over_budget` and `callback_over_budget_with_action`, `warns()` is false for both, and `summary` of a snapshot with one of them counted names it and reports `warns: false`.
- PREDICTED RED: `error[E0425]: cannot find function 'over_budget' in this scope` in `src/logging/counters.rs`, and `error[E0599]: no variant or associated item named 'CallbackOverBudget' found for enum 'Counter'` (and the same for `CallbackOverBudgetWithAction`). `cargo test --locked` does not build the lib test target. This is the declared red commit.

**6. `logging: the over-budget counters count the callbacks past the budget`** (green)
- File: `src/logging/counters.rs`.
- `SLOTS` 13 → 15 (`:19`); the two variants after `PasteDropped` (`:74`), so every existing column keeps its place in the report; `ALL` (:79-93`); `slot()` (:168-184`); `warns()` (:98-114`) with both new arms false; the two Display arms (:117-135`); `CALLBACK_BUDGET` and `over_budget()` beside `SLOW_CALLBACK` (:140`).
- The existing tests that print the counters line are updated: `the_summary_names_every_counter_once_one_is_non_zero` (:324-336`), `hook_late_alone_is_reported_at_info_and_with_another_count_at_warn` (:338-377`, the blanket `warns` assertion at :374-376` becomes "every counter warns except `HookLate` and the two new ones"), `a_dropped_paste_is_reported_last_and_warns` (:379-396`, its `ends_with` string), `take_returns_the_counts_and_resets_them` (:398-414`, the counts array grows to 15), `a_slow_callback_alone_is_reported_and_a_fast_one_is_not` (:432-454`, its exact string) and `counter_names_are_snake_case` (:485-506`, the name list).
- Commit 5's two tests go green.

**7. `hook: count the callbacks that ran past the 100 us budget`** (green)
- Files: `src/hook/keyboard_hook_callback.rs`, `src/hook/main_thread.rs`.
- `dispatch` returns `bool` ("ran a fast action"), `carry_out` returns `bool` ("ran an action": the menu mask or a fast action). The callback keeps the result in a local and, after `counters::record_callback(ran)` (`src/hook/keyboard_hook_callback.rs:440`), does:
  `if counters::over_budget(ran) { counters::bump(if ran_action { Counter::CallbackOverBudgetWithAction } else { Counter::CallbackOverBudget }); }`
- `src/hook/main_thread.rs:853`: `let _ = carry_out(hook, decision);` (the drain's carry-out is not a hook callback and is not counted).
- The six test call sites of `carry_out` (`src/hook/keyboard_hook_callback.rs:1093`, :1095`, :1120`, :1157`, :1187`, :1224`) keep compiling unchanged: a dropped `bool` is not a warning. The developer does not touch them.
- The scan tests stay green: the file names no `log::` outside its tests (`src/logging/mod.rs:364-394`) and `the_functions_on_the_hook_path_log_nothing` (`src/logging/mod.rs:405`) still finds none in the new call.

**8. `docs: the fifty-binding bench rows and the over-budget counters`** (green)
- Files: `CHANGELOG.md`, `book/src/config/errors.md`, `book/src/build-and-run.md`, `book/src/glossary.md`, `README.md`.
- `CHANGELOG.md` under `## [Unreleased]` (`:12`): **Added** - the fifty-binding bench rows (R19, R19b, R19c, R19w, R19e) and the evidence rows R17f and R17p, and the two counters `callback_over_budget` and `callback_over_budget_with_action`, citing roadmap 3.5; **Changed** - the counters line carries the two new fields and is written at [INFO] when one of them is the only count that is not 0.
- `book/src/config/errors.md:272`: the line gains `callback_over_budget=N callback_over_budget_with_action=N` before `longest_callback_us`, and the description names the two counters and the INFO rule.
- `book/src/build-and-run.md:147`: the same line, and "one of the twelve counts" → "one of the fifteen counts".
- `book/src/glossary.md:135`: "Thirteen atomic counts" → "Fifteen atomic counts", and the two new counters described.
- `README.md:888-897`: the two new counters in the paragraph, and the INFO rule.
- No book build break: no new page, no changed anchor.

---

## 7. Latency statement (the key path)

- The bench rows change nothing on the key path: `src/bench.rs` is `#[cfg(test)]` only (`src/lib.rs`) and never ships in the daemon.
- The counter adds, per keyboard callback, **one `Duration` comparison** on the already computed `ran` (`src/hook/keyboard_hook_callback.rs:439`): `ran >= Duration::from_micros(100)`, two integer compares, no allocation, no lock, no Win32 call, no timer, no wake-up, no `log::`.
- One atomic RMW (`fetch_add` with `Ordering::AcqRel`, the house default, `src/logging/counters.rs:190`) happens **only** for a callback of 100 us or more, which in the bench never happens.
- `carry_out` returns a bool: one register written per callback that fires an action. No allocation, no second `as_fast()` call, no change to the decision's order.
- The existing rows pay the compare and must not regress: D10's R4 bound (`docs/ks-orch/p2-2.2-timers/cut.md:194`, p50 <= 1.25 x parent + 0.5 us, p99 <= 1.5 x parent + 2 us) and D13's R12/R4 bounds (`docs/ks-orch/p2-2.5-latency-trim/cut.md:842-854`) cover a compare of about a nanosecond against a p50 of 0.2 us.
- New rows' budget: R19, R19b, R19c and R19w gate on **p99 <= 100 us** (the median of three runs' p99, tester session). The cut's probe of that new bound is R19's first run (commit 3's probe), as `CLAUDE.md:99` requires.
- Nothing else on the key path changes. The `when:`-after-match rule for sequences and chords is not touched here (p3-3.2).

---

## 8. Acceptance mapping

| Spec acceptance line | Covered by |
|---|---|
| "R19, R19b, R19c and R19w have p99 <= 100 us on HEAD (median of 3 runs' p99, tester session)" | the tester's bench run (`tester.md` 4b): three runs on the parent and three on HEAD; the gate is the median of the three p99s <= 100 us. Counted apart, never a pass. |
| "The cut states R19's first-run figure as its probe" | commit 3's probe (the developer's first bench run, recorded in the lane's `bench-dev-probe.md`) and the tester's three runs. The cut states the probe's role, not a number: the number is not known before the lane runs. |
| "R19e, R17f and R17p are reported as evidence" | the same tester table; the three rows carry no gate. |
| "No existing row R1-R18 regresses under the D10/D14/L3/D13 rules, parent and HEAD, 3 runs each" | the tester's bench run against `docs/ks-orch/p2-2.2-timers/cut.md:194` (R1-R8), `docs/ks-orch/p2-2.3-control-window/cut.md:405-414` (R9-R13), `docs/ks-orch/p2-2.4-watchdog/cut.md` (R14/R14c/R15) and `docs/ks-orch/p2-2.5-latency-trim/cut.md:842-854` (R16, R17t, R17a, R18). R27 and R28 (merged lanes) are compared with the same spirit: they are the only rows that fire a slow action, and the counter's compare touches them too. |
| "Unit: `over_budget` at 99, 100 and 101 us" | `src/logging/counters.rs::tests::a_callback_of_the_budget_is_over_it` (commit 5, green in commit 6). |
| "`counters::summary` names the new counter(s) and does not warn on them" | `src/logging/counters.rs::tests::the_over_budget_counters_are_named_and_do_not_warn` (commit 5, green in commit 6), plus the updated `the_summary_names_every_counter_once_one_is_non_zero`. |
| "Unit (scan): `logging::tests::the_functions_on_the_hook_path_log_nothing` and the `keyboard_hook_callback.rs` no-`log::` scan stay green with the new call" | `src/logging/mod.rs:405` and `src/logging/mod.rs:334` (the callback file's scan is inside `only_the_startup_banner_prints_outside_src_bin`, `:364-394`). Both run in the default `cargo test`; the new call is a `counters::bump`, not a `log::`. |
| "Review: the bench still installs no hook and injects nothing (`src/bench.rs:14-18` stays true)" | the reviewer's reading of the diff: the new rows call the extern callback with no hook installed (`src/bench.rs:410-421`), read the foreground window, and post to the bench's own message-only window. No `SendInput`, no hook, no registry write anywhere in the diff. |
| "Manual (owner, later batch): after a week of daily use, read the counters lines of `daemon.log` for the new counter(s) next to `longest_callback_us`" | manual check 1 in section 9. Not an ignored test: the daemon writes the line itself. |
| "Gate green (fmt, clippy -D warnings, test)" | the lane's gate at the merge commit, on top of the green baseline (`C:\projects\tmp\ks-orch\baseline-gate.txt`). |
| roadmap acceptance (c): "The callback stays under 100 us with 50 bindings" | the R19 family p99 gate in the field-independent bench; in the field, the two new counters (the decision path alone is `callback_over_budget`). |

---

## 9. Manual checks (human only)

| # | Setup | Steps | Expected | Ignored test that names it |
|---|---|---|---|---|
| 1 | The owner's release daemon, a normal day of use (the daemon the owner already runs; this lane does not change the daemon's behaviour beyond the counters line). | After about a week of daily use, open `%LOCALAPPDATA%\key-switch-rs\daemon.log` and read the lines that start with `counters since the last report:`. Count the lines that carry `callback_over_budget=N` and `callback_over_budget_with_action=N` with N > 0, and read `longest_callback_us=` on the same lines. | The new fields are present on every counters line. A count in `callback_over_budget` means the decision path alone passed 100 us; a count in `callback_over_budget_with_action` means an action ran on the hook thread (its `SendInput`/`PostMessageW` is inside the measured time). The owner reports the numbers with the lane's results; they decide whether acceptance (c) holds in the field. | none: the daemon writes the line; the check is a reading, not a test |
| 2 | The same daemon, on a machine where the owner does not type while the daemon runs. | Read the same file after a day. | No line with `callback_over_budget` above 0. A line with only `hook_late` above 0 stays at [INFO]. | none |

No other manual check is needed: the bench installs no hook, injects nothing and writes no registry, so the whole lane can be checked by the gate and the bench.

---

## 10. Risks and edge cases

- **The title path depends on the machine's foreground window.** If it has no title, `read_title` returns `None` (`src/platform/foreground.rs:156-161`) and R19w measures the cheap path. The row's text says so (D11), and the number is then not the number the lane wants; the tester says it in the table.
- **The chord of R19c arms one waitable timer** (before the samples, untimed). The bench's main thread does not run its loop for that row, so the timer never fires and the entry stays pending for the row's 10 s window. If the row is ever changed to a shorter window, the samples after the expiry would arm a timer again (D8).
- **R19b records a fast action per sample** (`DoNothing` is recorded under test, `src/core/windows_actions.rs:201-203`). The row drains `fast_actions_run()` between samples; without the drain the Vec would grow inside the timed region and the row would measure the allocation.
- **The config's shape must not depend on the machine.** No binding sets `block_original_combo` (`src/config/loader.rs:356-362`), so the loader adds no blocker and reads no registry. If a binding ever sets it, the count changes and commit 1's test fails - that is the tripwire.
- **The rows drive the process-wide hook.** The bench takes its `BENCH` mutex (`src/bench.rs:1298`) and runs alone; the default `cargo test` run never calls the row functions, so no other test sees the hook's bindings changed.
- **The counter's compare touches every adapter row** (R4, R9-R12, R12m, R12m2, R14, R14c, R16, R19*, R27, R28). The D10/D13 bounds cover it; the tester reports them anyway.
- **The counters line grows and may appear more often.** A minute with one over-budget callback now writes a line (the line was written before only for a non-zero count or a callback of 5 ms or more). On the owner's machine that is roughly 22 of 74 minutes, from the field data of the scope report. The line stays at [INFO] unless another count warns.
- **The new counters never warn.** A callback over the budget is not a defect by itself (it may be an action's own cost), so `warns` is false. If the owner wants a warning, that is a later decision, not this lane.
- **`carry_out`'s signature changes.** Two call sites outside the callback (`src/hook/main_thread.rs:853`) and six test call sites. The main thread's carry-out is not a hook callback and is not counted; the test call sites compile unchanged.
- **Reload, `swch off`/`on`, a foreground change and a shutdown during a pending gesture** do not arise: the lane adds no gesture, no state and no timer of its own. The bench's rows are single events.

---

## 11. The orchestrator's post-merge chore (after ACCEPT and the merge)

**`CLAUDE.md`, the bench rules (`CLAUDE.md:93-99`).** The line that names the rows ("rows R1-R8") is stale today (R9-R18, R27 and R28 exist). The chore adds, in the same paragraph:

> The R19 family (R19, R19b, R19c, R19w: the key path with 50 bindings) gates on p99 <= 100 us, the median of three runs' p99; R19e (the engine alone, batch-timed), R17f and R17p are evidence. A later lane compares the R19 family's p50 against its parent by D10's R4 rule (p50 <= 1.25 x parent + 0.5 us, p99 <= 1.5 x parent + 2 us); p3-3.2-seq-chord-matching gates H R19w p50 <= H R19 p50 + 0.1 us.

**`CLAUDE.md`, principle 1 (`CLAUDE.md:103-113`).** The list of the sanctioned hook-path additions ends with "the late-callback note ... and the debug-only hold are the only other additions". The chore adds the counter's compare:

> the over-budget compare (one `Duration` comparison per callback on the already computed `ran`, and one atomic RMW only for a callback of 100 us or more; roadmap item 3.5)

**`.claude/agents/tester.md`, section 4b (`tester.md:102`).** The chore adds: "Since 3.5A: R19, R19b, R19c and R19w gate on p99 <= 100 us (the median of three runs' p99); R19e, R17f and R17p are evidence. A lane that changes the engine compares the R19 family's p50 against its parent's by D10's R4 rule; p3-3.2 compares H R19w p50 against H R19 p50 with a 0.1 us allowance. The R19 rows run after `main.refresh_foreground()` and the bench's title probe reports whether the foreground title was read."

**The Phase 3 book sync** (doc-writer, after lane 8) takes, from this lane: roadmap item 3.5's status lines (`book/src/roadmap.md:772-774`), the field evidence of the two counters (F-16), the R17f figure (F-3), and the closures of the witness skip (F-4), FU-4 (F-5) and U1 (F-10). The lane lists them in its `impl.md` with file:line.

---

## 12. Questions for the orchestrator (each with a recommendation)

1. **Two counters or one?** The cut uses two (`callback_over_budget`, `callback_over_budget_with_action`), split by whether the callback ran an action on its own thread (D4). **Recommendation: two.** The split is what makes the field evidence judgeable against acceptance (c): no bench can measure an action's cost (under test an action is only recorded, `src/core/windows_actions.rs:201-203`), so the daemon's own count is the only place the question can be answered. The cost is one bool returned by `carry_out` and one more field in the INFO line. If the orchestrator prefers one counter, drop `CallbackOverBudgetWithAction` and keep the split's *measurement* out of the log; the field line then says only that a callback was slow, not why.
2. **R19w's construction.** The scope report writes it as "R19 key-down only" (`scope/3.5-budget.md:214`) while the spec writes R19 as "unbound A down and up" (`spec.md:19`); the cut makes the two rows identical (D6) so that p3-3.2's gate "H R19w p50 <= H R19 p50 + 0.1 us" compares like with like. **Recommendation: keep the rows identical.** If the orchestrator prefers the scope's wording, the gate needs the p50 of R19's key-down alone, which no row reports, so a third row id would have to be allocated centrally - and the phase plan has none left for this lane.
3. **The optional rows R8-ABAB (F-17) and R16m (F-14).** The cut defers both (D12, FU-A, FU-B). **Recommendation: accept the deferral.** R8-ABAB needs `KS_BENCH_LOAD=1`, which loads every core on the machine the owner works on, to settle a confound in a comparison no lane gates on; R16m would add about four minutes to the bench run (a watchdog per sample) for new feature 6. Both become open evidence rows in the Phase 3 book sync.
4. **The two non-config book pages that print the counters line.** The spec puts non-config pages in the Phase 3 book sync, but `book/src/build-and-run.md:147` and `book/src/glossary.md:135` print the counters line and the number of counters, which this lane changes; leaving them stale is drift this lane creates. **Recommendation: the lane edits both** (one word and one clause each, next to the three lines the spec already names). If the orchestrator insists on the book sync, they move there and the lane's CHANGELOG entry names the drift as a known one.

---

## 13. Cut readiness checklist

### Spec
- [x] Every cited KS issue read in `audit.md`, and its scenario reproduced as a test or a manual check - N/A for a KS id: item 3.5 names none (`book/src/roadmap.md:707`: "none; unverified KS-28 was fixed in Workstream A"). KS-28 (the Unicode case folding) is done in `4177540` and is not touched here.
- [x] Every book reference re-located to current file:line, or marked gone - section 1, 34 rows, every one with a current line.
- [x] Goal, non-goals and later items that depend on this lane are stated - section 2.

### Design
- [x] Every decision has a rationale and rejected alternatives - D1-D12, each with What/Why/Alternatives/Cost.
- [x] Owner decisions are respected: exact modifiers with `allow_extra_modifiers` (the config sets none; the plain combos name their modifiers exactly), repeat defaults (the deferred bindings are Tap/Hold/DoubleTap, which never repeat; no `repeat:` field is set), RON (the configs are RON), `log` plus the file sink (the counters module names no logging), licence (unchanged).
- [x] The thread is named for every new code path; nothing heavy runs in the LL callback - the only new code on the hook path is one `Duration` comparison and one conditional atomic RMW; the bench runs on the bench thread, which is the main thread for the adapter rows (`src/bench.rs:1310`).
- [x] Install, uninstall and timers happen on the main thread or are marshalled there - the lane installs nothing; the one timer R19c arms is the engine's existing gesture timer, set on the main thread (`src/engine/mod.rs:901-907`).
- [x] Every new `SendInput` path carries the sentinel - N/A: the lane injects nothing (the bench posts a message to its own window; it does not send input).
- [x] Sided and unsided modifiers are handled consistently in combo, chord and sequence - the config uses the generic names (`Ctrl`, `Alt`, `Shift`, `Win`), which match either side; no sided modifier appears.
- [x] Reload, `swch off`/`on`, foreground change and shutdown during a pending gesture are covered - N/A: the lane adds no gesture, no binding state and no timer of its own; the config is loaded once, at the start of each row, through the hook's `update_bindings` (`src/hook/keyboard_hook.rs:86-92`).
- [x] Atomic orderings are stated for new shared state; no new `static mut` - the new counters use `Counters::bump`, which is `fetch_add(1, Ordering::AcqRel)` (`src/logging/counters.rs:190`), the house default for an RMW; no new static, no `static mut`, no `RefCell` or `Mutex` on the hook path.
- [x] No new module cycle; logic sits in `engine` and is reachable by scenario tests - no product logic is added; the only new logic is the pure `over_budget` (`src/logging/counters.rs`), which the counters' own tests reach.

### Win32
- [x] Each API has its `windows` path, a feature-flag check against `Cargo.toml`, threading constraints, error handling and a doc link - section 4; no new feature (`Win32_UI_WindowsAndMessaging` is at `Cargo.toml:45`).
- [x] Elevation, UIPI, pipe DACL and token inheritance are considered where relevant - N/A: the lane reads the foreground window and posts to its own message-only window; no injection, no pipe, no elevation.

### Commits and tests
- [x] Red-first: each fix is preceded by a test with an exact predicted red - commits 1 and 5 are the red commits, with the exact compiler errors; commits 2 and 6 make them green.
- [x] Tests run through `Engine::on_key`/`on_timer`, `Env` and a fake clock; nothing installs a hook or injects input - the bench's rows call the extern callback with no hook installed (`src/bench.rs:410-421`) and R19e uses the bench's `BenchEnv` (`src/bench.rs:210-259`); the counters' tests use `Counters::new()`.
- [x] Every test that needs real Win32 is `#[ignore = "manual: ..."]` and listed under Manual checks - the lane adds no such test; the bench is the existing `#[ignore = "bench: ..."]` test (`src/bench.rs:1301`), counted apart and never a pass. The two manual checks of section 9 are readings of the daemon's own log, not tests.
- [x] Every commit passes fmt, `clippy -D warnings` and `test --locked`, except the declared red commit - commits 1 and 5 are the declared red commits (a build error, which `cargo fmt` and `cargo clippy --all-targets` also fail on); every other commit is green.
- [x] Commit order lets the branch be bisected; README, default config and CHANGELOG go in the commit that changes the meaning - the config is unchanged (no `default_config.ron` edit); the CHANGELOG, README and the book pages are in commit 8, the commit that changes the log line's meaning.

### Acceptance
- [x] Every acceptance line in the roadmap item maps to a test or a manual check - section 8; item 3.5's acceptance (a) and (b) are done in `3befec7` and `4177540` and are out of this lane, acceptance (c) is mapped to the R19 family and to the field counter.
- [x] Every question has a recommendation - section 12, four questions, each with a recommendation.
