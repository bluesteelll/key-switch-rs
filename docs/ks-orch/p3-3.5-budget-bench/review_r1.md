# Code review: p3-3.5-budget-bench @ d8daabb
APPROVED (Critical 0, Important 0, Minor 2)

Reviewed: `master 7b107c0...d8daabb` (9 commits, 10 files, +831/-41), branch `perf/budget-bench`,
parent `master 7b107c08e252f2faff12e3460de4c98fecf92fe5`.

## Scope note: the branch moved while I reviewed

The brief names `d8daabb`. While I worked, the branch advanced to `b5f391b` ("Tests: the
over-budget counters are split by whether an action ran"). That commit is test code only:
`git diff --stat d8daabb..HEAD` touches `src/bench.rs` (+24, inside its `mod tests`) and
`src/hook/keyboard_hook_callback.rs` (+98, inside its `mod tests`). The product code is
identical in both, so every remark below holds for both heads; **M2** is scoped to `b5f391b`
alone. The verdict below is for the reviewed diff `master...d8daabb`.

## Gate: fmt ✅ · clippy ✅

Both run in `C:\projects\switch-rs` (the lane checkout; `git status --short` empty, `HEAD`
= the lane commit), `cargo fmt --check` and
`cargo clippy --all-targets --locked -- -D warnings`:

- fmt: exit code 0, no output.
- clippy: exit code 0, no warning, no error ("Finished `dev` profile" - the fingerprint of
  these very sources, since the working tree is clean and `Cargo.lock` is untouched).

`cargo test --locked` was **not** run: that is the tester's. Every test count in the
developer's report (`impl.md` "Gates") is their claim, not evidence.

## Remarks

### 🔴 Critical (UB, data race, lost/stuck keys, hook loss, safety-rule breach, injection loop)

None.

### 🟡 Important (wrong under realistic conditions, roadmap criterion unmet, missing pinning test)

None.

### 🟢 Minor (optional)

#### M1. The writer's own doc comment still states the old INFO rule

**Where**: `src/logging/writer.rs:228-230`  **Confidence**: CONFIRMED

**Problem**: The lane changed the INFO rule of the counters line (a line whose only non-zero
counts are `hook_late` and the two over-budget counters is now written at `[INFO]`), and it
updated that rule in the counters module doc (`src/logging/counters.rs:14-16`, commit
`d8daabb`), in `README.md:891-904`, in `book/src/config/errors.md:272`,
`book/src/build-and-run.md:147` and in `book/src/glossary.md:135`. The one place it missed is
the doc comment of the function that writes the line:

```
    /// One line with the counts since the last report, if any is non-zero,
    /// at the level `counters::summary` gives it: `[INFO]` when only
    /// `hook_late` is (roadmap item 2.5), else `[WARN]`.
    fn report_counters(&mut self) {
```

**Failure**: A reader of `src/logging/writer.rs` (or of the rustdoc) is told that a line whose
only non-zero count is `callback_over_budget=1` is written at `[WARN]`. In
`src/logging/counters.rs:295-317` (`summary`) that report has `warns == false`, so
`src/logging/writer.rs:231-241` writes it at `[INFO]`. The comment and the code now
contradict each other in the file that owns the behaviour, and the lane touched this file
(`src/logging/writer.rs` is in the diff, `d537ede`).

**What to do**: Extend the comment the way the counters module doc was extended: name the
three quiet counters (`hook_late`, `callback_over_budget`,
`callback_over_budget_with_action`) and the roadmap item 3.5. One line, same commit style as
the module-doc fix in `d8daabb`.

#### M2. (on `b5f391b`, after the brief) the new split test asserts a wall-clock budget it cannot guarantee

**Where**: `src/hook/keyboard_hook_callback.rs` - the test
`an_over_budget_callback_is_counted_by_whether_it_ran_an_action` (in `b5f391b`, the
`assert!(ran >= counters::CALLBACK_BUDGET, "the callback must be over the budget for this test
to mean anything: {ran:?}")`)  **Confidence**: PLAUSIBLE

**Problem**: The test pins the split between the two counters by making the callback slow
enough (100 000 bindings) to cross the 100 us budget, and it then asserts that the callback
really did cross it. The margin is a machine property, not a code property: the walk costs
roughly 2-4 ns per binding on this machine (`R19` with 50 bindings sits at a 0.3-0.4 us p50,
`src/bench.rs:841-850`), so 100 000 bindings land at roughly 200-400 us against a 100 us
threshold - a factor of 2 to 4, not a guarantee. A faster CPU, a warmer cache or a different
code layout turns the assertion into a red default-suite test.

**Failure**: On a machine whose engine walk is about twice as fast as this one, `cargo test
--locked` fails in the default suite with "the callback must be over the budget for this test
to mean anything: 84.31us" - a failure that says nothing about the code under test, and it
lands in the gate the lane is merged under.

**What to do**: Make the crossing deterministic instead of timing-dependent: either pick the
counter in a pure helper (e.g. a `Counter::for_over_budget(ran_action)` beside
`over_budget`, `src/logging/counters.rs:167-172`) and test the split without a 100 us
callback, or grow the binding count until the measured walk is over the budget with a bounded
loop (and skip the test when the machine cannot get there). Keep the callback-level test for
the bump itself, but do not make the suite's green depend on the CPU's speed.

## Checklist walked

Items absent with no reachable failure are one line each.

- **R1 hook callback** (`src/hook/keyboard_hook_callback.rs`): the diff touches only the
  decision's carry-out and the new count. `code < 0` still short-circuits to
  `CallNextHookEx` (`:420-424`), the sentinel check still runs before any state mutation
  (`decide_event`, `:251-253`), and every path still ends in exactly one of `LRESULT(1)`
  (`:481-483`) or `CallNextHookEx` (`:485-487`). No new `unsafe`, no index into a
  per-key table.
- **Hot path** (`src/hook/keyboard_hook_callback.rs:459-470`): one `Duration` comparison on
  the already computed `ran` (`counters::over_budget(ran)`, `ran >= CALLBACK_BUDGET`) and
  one `counters::bump` only past the budget. No allocation, no lock, no Win32 call, no timer,
  no wake-up, no `log::` - the callback file's non-test part holds 0 occurrences of `log::`
  (checked by hand), so `logging::tests::only_the_startup_banner_prints_outside_src_bin`
  (`src/logging/mod.rs:334`) and `the_functions_on_the_hook_path_log_nothing`
  (`src/logging/mod.rs:405`) stay green.
- **R2 injection sentinel**: the diff adds no `SendInput`, no `dwExtraInfo`, no hook
  installation (`git diff master...HEAD` has no `SendInput|SetWindowsHookEx|SetWinEventHook|
  RegisterRawInputDevices` outside documentation text).
- **R3 shared state**: the new `#[cfg(test)]` accessor
  `MainThread::foreground_title` (`src/hook/main_thread.rs:776-786`) reaches the foreground
  cache only through `with_main`; the shipped daemon is unchanged (the attribute is
  `cfg(test)`). No `static mut`, no `RefCell`/`Cell` in shared state, no new `Mutex` on
  the hook path.
- **R4 atomics**: the two new slots use the existing `Counters::bump`
  (`fetch_add(1, Ordering::AcqRel)`, `src/logging/counters.rs:221-224`); the pairing store is
  `Counters::take`'s `swap(0, AcqRel)` (`:261-267`), the same pairing as the thirteen
  existing counts, so no count is lost or counted twice. No `Relaxed`, no `SeqCst`.
- **R5 builders / R6 Display**: no new builder; the two new `Counter` variants have explicit
  `Display` arms (`src/logging/counters.rs:151-152`) and are pinned by
  `counter_names_are_snake_case` (15 names) and by
  `the_over_budget_counters_are_named_and_do_not_warn`.
- **R7 specificity**: `update_bindings` is untouched; the bench builds its list with the
  engine's own `sort_by_specificity` (`src/bench.rs:501-508`), so the row's order is the
  order the engine visits.
- **R8 key identity**: the bench config uses the generic modifier names (`Ctrl`, `Alt`,
  `Shift`, `Win`); no sided modifier appears, so no canonicalisation gap.
- **R9 registry**: `from_ron_str` reaches the registry only through
  `expand_with_auto_blockers`, which asks for the system hotkey only for a binding that sets
  `block_original_combo` (`src/config/loader.rs:357-362`). No binding in `BUDGET_CONFIG` or
  `BUDGET_TITLE_CONFIG` sets it, so the count is 50 on every machine and the registry is not
  read - the claim in `src/bench.rs:312-321` holds.
- **R10 message loop**: no daemon thread changed; the bench's R17p window is created and
  destroyed on the bench thread (`src/bench.rs:979-1044`), the class is unregistered after it
  (`:1040-1044`).
- **Counter semantics**: `over_budget` is pure and lives in one place
  (`src/logging/counters.rs:165-172`); the threshold matches the roadmap's "under 100 us"
  (a callback of exactly 100 us is not under it) and the cut's `ran >= Duration::from_micros(100)`.
  The split is by "an action ran on this thread": the menu mask key or a fast action
  (`src/hook/keyboard_hook_callback.rs:312-341`, `:343-360`); a slow action is queued for the
  executor and does not count. The main loop's timer drain carries a decision out too and is
  explicitly not counted (`src/hook/main_thread.rs:864-866`).
- **The wording is not a gate**: no shipped file says "the decision path alone" any more
  (`git grep -i 'decision path'` hits only `src/logging/counters.rs:82`, which says "never a
  verdict on the decision path", and the archived orchestrator documents). The counters
  `warns` false (`src/logging/counters.rs:128-130`), and the README, the config reference,
  the building page and the glossary all say "evidence, not a verdict".
- **Bench rows**: the config really is 50 bindings - 38 combos + 4 chords + 4 sequences from
  the file, plus 4 auto-blockers - and the tripwire test says so
  (`src/bench.rs:1988-2006`, `:2055-2096`). R19 and R19w go through the same
  `r19_unbound_key` (`:841-850`), so p3-3.2's later gate compares like with like; only the
  bindings differ. The title probe reads the same source the engine reads
  (`src/hook/main_thread.rs:783-786` -> `ForegroundCache::read_title`, the same call
  `HookEnv::foreground_title` makes), and a titleless foreground yields "NOT MEASURED, ..."
  (`src/bench.rs:896-904`), the pattern R17c/R17g already use. The bench installs no hook and
  injects nothing: `src/bench.rs:14-18` stays true, and the diff adds no `SendInput`.
- **Composition tests**: the kind counts are stated once (`BUDGET_SHAPE`,
  `src/bench.rs:1999-2006`) and the total is asserted from the parts (`:2008-2014`,
  `:2057-2060`); the second test pins the *difference* between the two configs - exactly four
  bindings differ, each with an `Always` base, each naming a title, each a chord or a sequence
  (`:2099-2137`).
- **Writer tests**: the three hard-coded counters lines carry the two new fields, and they
  live in the commit that adds the counters (`d537ede`), with the counts array grown to 15
  (`src/logging/writer.rs:360`, `:384`, `:399`, `:496`).
- **Red-first chain**: `160487f` is red for the stated reason - the three calls to
  `budget_bindings`/`budget_title_bindings` exist, the functions do not
  (`git show 160487f:src/bench.rs`, `E0425` x3); `9665892` is red for the stated reason -
  `over_budget` and the two variants do not exist (`E0425` x4, `E0599` x2). The greens that
  follow make them green. Nothing in the final history is amended; the only rewrite is the
  first commit, redone with `git reset --soft` before any other commit existed
  (`impl.md` deviation 12) - the branch was never pushed, so no published history was touched.
- **Docs against the code**: the counters line in the four pages carries the two new fields in
  the order `summary` prints them (after `paste_dropped`, before `longest_callback_us`),
  the counts are 15, and the INFO rule names the three quiet counters. The CHANGELOG entry sits
  under `## [Unreleased]` -> `Added` (the rows, the two counters) and `Changed` (the line's
  format and the INFO rule), citing roadmap item 3.5.
- **Owner decisions**: exact modifier matching is what the config asks for (no
  `allow_extra_modifiers` in the bench config, so the plain combos match exactly); no
  `repeat:` field, so the auto-repeat rule is untouched; RON stays; no new dependency
  (`Cargo.toml`/`Cargo.lock` are absent from the diff).

## Positive

- The hook-path cost is exactly what the cut promised: one comparison on the already computed
  `ran`, one atomic RMW only past the budget, nothing else. No allocation, no lock, no Win32
  call, no `log::` (`src/hook/keyboard_hook_callback.rs:459-470`).
- The counter is evidence and never a gate: `warns` is false for both new counters, the
  summary's rule is unchanged in shape, and the "a count is evidence and not a verdict"
  wording reached the counters module doc, the README, the config reference, the building page
  and the glossary.
- The threshold lives in one place and is unit-tested at 99/100/101 us
  (`src/logging/counters.rs:534-541`).
- The bench's config is machine-independent by construction (no `block_original_combo`, the
  blockers built in code), and a test tripwires the count at 50
  (`src/bench.rs:2055-2096`).
- R19 and R19w are constructed through the same function, so the gate p3-3.2 will read is a
  comparison of like with like.
- The developer's report is honest: it names the open points that hurt the lane (the p50
  landing on the key-up half, the line's new rhythm, the field counts not measuring the
  fifty-binding budget, the missing parent bench run, mdbook absent, the rewritten first
  commit).

## Open questions

- **`book/src/architecture.md:370` still says "twelve `AtomicU64` counts"** - there are
  fifteen now (`src/logging/counters.rs:23`). The lane fixed the same drift in
  `book/src/glossary.md:135` and `book/src/build-and-run.md:147`; the cut's touch set
  (`cut.md` section 5) leaves `architecture.md` to the Phase 3 book sync, and the ruling
  (question 4) names only the two pages the lane edits. The fact that would settle it: whether
  the orchestrator wants the book sync to carry this one word, or this lane. Not a remark
  because the cut assigned the page elsewhere.
- **p3-3.2's gate is vacuous as built.** `impl.md` open point 1 says it plainly: R19 and
  R19w alternate down and up, the key-up is the cheaper half (the title is read on a key-down
  only), so both p50s land on the key-up and "H R19w p50 <= H R19 p50 + 0.1 us" holds before
  the before-match title read is removed and after. The construction is the cut's D6 and the
  ruling confirmed it, and no third row id was left, so this is the orchestrator's and the
  next lane's problem, not a defect here. The fact that would settle it: a decision on
  whether p3-3.2 needs a row that reports the key-down's p50 (a new id) or a different gate.
- **The commit trailer names `MiniMax-M3.1-Flash`**, not `Opus` (`impl.md` deviation 11).
  The trailer names the model that actually wrote the code, which is honest; `CLAUDE.md`'s
  rule says every role but the tester runs on Opus. Declared, so the orchestrator's call.
- **The bench was not run on the parent** (`impl.md` open point 4): the three probe runs are on
  HEAD only. The parent-versus-HEAD comparison over the whole table, the D10/D14/L3/D13 rules
  and the R19 family's own p99 gate are the tester's.
- **`mdbook` is not installed on this machine**, so the book was not built and its links were
  not checked. The lane's edits are text in existing pages with no new anchor, so the risk is
  low, but it is unverified.
