# Critique: p3-3.5-budget-bench (lane 1 of Phase 3)

**Verdict: CHANGES_REQUESTED (Critical 0, Important 4, Minor 2)**

- Cut under review: `C:\projects\tmp\ks-orch\p3-3.5-budget-bench\cut.md` (read in full, 13 sections)
- Lane spec: `C:\projects\tmp\ks-orch\p3-3.5-budget-bench\spec.md`
- Phase 3 plan: `C:\projects\tmp\ks-orch\phase-3\plan_draft.md` (sections 1-7)
- Scope report: `C:\projects\tmp\ks-orch\phase-3\scope\3.5-budget.md`
- Owner decisions: `C:\projects\tmp\ks-orch\OWNER-DECISIONS.md`; baseline gate: `C:\projects\tmp\ks-orch\baseline-gate.txt`
- HEAD examined: **7b107c08e252f2faff12e3460de4c98fecf92fe5** (master, `C:\projects\switch-rs`, read-only; no build, no test, no edit)

The cut is well built: the re-location table of section 1 is accurate where I sampled it, the
registry-independence of the config is real, the hook-path cost of the counter is one compare and one
conditional atomic RMW, and the row allocation respects the plan's central list. The four Important
findings below are all in the cut's own specification of the new tests and of the new row's validity:
two of them make a commit that the cut calls green fail, one lets the acceptance of this lane and of
p3-3.2 pass on a measurement that never happened, and one turns an INFO counter into a gate that the
owner's own log contradicts.

---

## Important findings

### I1. The composition test's kind counts cannot pass: 44 Combos + 4 Chords + 4 Sequences = 52, not 50

**Where.** Cut section 6, commit 1 ("The first asserts: 50 bindings; 4 of them `is_auto_blocker()`;
8 with a `condition` that is not `Always`; 8 with a `trigger` that is not `Immediate`; 4
`BindingKind::Chord`; 4 `BindingKind::Sequence`; **44 `BindingKind::Combo`**"), against cut section 3,
D3, and section 3.2 (the RON literal). Code: `src/data/binding.rs:159-171`
(`new_auto_blocker` sets `kind: BindingKind::Combo(combination)`), `src/data/binding.rs:55-70`
(`BindingKind` variants).

**Problem.** The cut's own D3 counts the config as "2 template + 20 plain `keys` + 8 `keys` with a
`when:` + 8 deferred + 4 chords + 4 sequences = 46 in RON, plus the 4 blockers = 50". Four of the fifty
are Chords and four are Sequences, so the Combos are 46 - 8 + 4 = **42**, not 44: the RON contributes
38 Combos (2 + 20 + 8 + 8) and the four blockers are Combos too, because `new_auto_blocker` builds
`BindingKind::Combo`. The test's own numbers do not add up (44 + 4 + 4 = 52 against an asserted 50),
so the assertion cannot hold for any config.

**Consequence.** Commit 1 is the declared red commit (E0425, the two functions do not exist). Commit 2
is declared green ("Commit 1's two tests go green"), but the first test still fails there on the
`44` count. The lane's red-first chain therefore has no green commit, the cut's section 13 claim
("every other commit is green") is false as written, and the developer meets a failure that the cut
does not predict - the exact "predicted red that is red for another reason" shape the lane rules
forbid.

**Confidence.** CONFIRMED - the count is derived from the cut's own RON literal and from
`src/data/binding.rs:159-171`, both read on 7b107c0.

**Breaks.** The cut's own section 6 commit plan; CLAUDE.md's "Work is red-first: a regression test
fails for the right reason before the fix lands" (the green commit must be green for the stated
reason).

**What is needed.** A requirement that the composition test's expected numbers are derived from the
config and add up to 50 (42 Combos, 4 Chords, 4 Sequences, 4 auto-blockers, 8 conditional, 8
deferred), and a direction: state the kind counts once, in one place, and make the test assert the
total from the parts rather than a second, independently written number.

### I2. The second composition test's title count is false for both configs: 6 and 10, not 4

**Where.** Cut section 6, commit 1 ("The second asserts: 50 bindings, the same kind counts, and
**exactly four bindings whose `condition` mentions a title, all four of them a chord or a
sequence**"), against cut section 3.2 (the RON literal, bindings 23-30) and the table of the four
added clauses. Code: `src/data/condition.rs:25-51` (`Condition` variants; no "mentions a title"
helper exists, so the test must walk the tree itself).

**Problem.** The base `BUDGET_CONFIG` already carries a title condition on six bindings: F2
(`TitleContains`), F3 (`And([AppEquals, TitleContains])`), F4 (`Or([AppEquals, TitleContains])`),
F6 (`Not(TitleContains)`), F7 (`And([AppEquals, Not(TitleContains)])`) and F8
(`Or([AppEquals, Not(TitleContains)])`). So a binding "whose condition mentions a title" is 6 in
`BUDGET_CONFIG` and 10 in `BUDGET_TITLE_CONFIG` (6 + the 4 added clauses); even counting only the
direct `TitleContains`/`TitleEquals` variants it is 3 and 7. The number 4 is the count of the
*added* clauses, not of the bindings that mention a title. "All four of them a chord or a sequence"
is false too: F2, F3, F4, F6, F7 and F8 are Combos.

**Consequence.** The second test fails in commit 2 for the same reason as the first, and it fails in a
way that hides the invariant the lane actually needs: that the two configs differ in exactly four
bindings and that each of the four is a chord or a sequence that gained a title condition. As written,
the test cannot pass, and once the developer relaxes it to "four" to make it green, the assertion no
longer says anything about which bindings differ - which is the property p3-3.2's gate depends on.

**Confidence.** CONFIRMED - counted from the cut's own RON literal in section 3.2 against
`src/data/condition.rs:25-51`.

**Breaks.** The cut's section 6 commit plan; the plan's C2 (one R19w row, one construction, compared
like with like).

**What is needed.** A requirement that the test pins the *difference* between the two configs (four
bindings, each a chord or a sequence, each gaining a title condition) rather than an absolute count
of title conditions, and a direction: compare the two binding lists and assert the difference, which
is the property the row comparison later depends on.

### I3. R19w can measure the cheap path and still pass: a title that reads `None` is a note, not a "NOT MEASURED"

**Where.** Cut section 3, D11 ("the bench reads the foreground title once, untimed, and puts 'the
foreground title is read' or 'the foreground window has no title' into the row's text"), cut section 10
first bullet ("the number is then not the number the lane wants; the tester says it in the table"), cut
section 8 (the acceptance mapping of "R19w has p99 <= 100 us"), cut section 12 question 2 (R19w is the
gate row of p3-3.2). Code: `src/platform/foreground.rs:156-161` (`read_title` returns `None` for a
window of this process and for a window with no title), `src/hook/keyboard_hook_callback.rs:184,
213-217` (the title is read at most once per event, lazily), `src/engine/mod.rs:860` and `:892`
(a sequence's and a chord's `when:` is asked before their keys are compared), `src/data/condition.rs:68-72`
(`TitleContains` on `None` is false without reading anything), `src/bench.rs:1439-1460` (the
"NOT MEASURED" pattern of R17c and R17g).

**Problem.** R19w exists for one reason: to measure what the before-match `when:` costs every key,
that is, the title read that a chord's and a sequence's condition forces on an unrelated key-down.
If the foreground window has no title, or belongs to the bench's own process, `read_title` returns
`None`, the four title conditions evaluate to false without touching the window, and the row measures
the cheap path - the same path R19 measures. The cut knows this (section 10) and handles it with a
sentence in the row's text. Nothing makes the row fail, and nothing excludes it from the p99 gate or
from p3-3.2's comparison. The bench already has the stronger pattern for exactly this case: R17c and
R17g replace the row's description with "NOT MEASURED" when the read fails; the cut chooses the weaker
form for R19w. The cut also does not say which path the probe reads: if it reads the title directly
(`GetForegroundWindow` + `GetWindowTextW`, as R17c reads the class atom) it can report "the
foreground title is read" while the engine reads the title of the *cached* window, which is a
different window and may have no title.

**Consequence.** On a session whose foreground window has no title, R19w reports a p50 of about R19's
and passes the "p99 <= 100 us" gate while measuring nothing new. p3-3.2's gate, "H R19w p50 <=
H R19 p50 + 0.1 us", then compares two rows that never read a title, so the lane that removes the
title read from unrelated keys can be accepted while the title read is still there: the acceptance
evidence of roadmap item 3.5 (c) and of the seq lane is vacuous, and nobody can tell from the bench
table that it was.

**Confidence.** CONFIRMED for the code path and for the missing gate; the machine's foreground
window is machine-dependent, which is precisely why the gate has to exist rather than a note.

**Breaks.** Roadmap 3.5 (c) as an evidence line; the plan's C2 ("3.2's title-`when:` row is bench's
R19w") and the gate the plan hands to p3-3.2; the cut's own section 8 acceptance mapping.

**What is needed.** A requirement that a row which did not exercise the path it claims is reported as
NOT MEASURED and excluded from the gate, following the R17c/R17g precedent already in the bench, and
that the probe reads the title through the same source the engine reads (the main thread's foreground
cache), so that "the title was read" and "the engine read a title" cannot diverge. The cut must also
say what the tester reports when the title cannot be read, because the gate's validity then rests on
the bench machine's foreground window.

### I4. The field counter is turned into a gate that the owner's own log contradicts

**Where.** Cut section 3, D4 ("the decision path alone is `callback_over_budget`"), cut section 9
manual checks 1 and 2, cut section 8 last row ("in the field, the two new counters"), cut section 10
("The counters line grows and may appear more often ... roughly 22 of 74 minutes"). Code:
`src/logging/counters.rs:261-281` (`summary`: a line is written when any count is not 0 or a
callback reached `SLOW_CALLBACK`; it warns only on a counter that warns), `src/logging/writer.rs:231-243`
(the 60 s report), `src/logging/mod.rs:49` (`REPORT_PERIOD`). Evidence: the scope report's F-16 /
the plan's V8 (22 of 74 reported minutes at 100 us or more, median 56 us, maximum 4246 us, with the
owner's 2-binding config).

**Problem.** Three things do not fit together. (i) The daemon that writes the counter runs the
owner's config, not a 50-binding config, so a field count says nothing about acceptance (c). (ii)
The split the cut defines separates "an action ran on the hook thread" from "no action ran", but a
callback that the OS preempted for 200 us also ran no action, so it lands in `callback_over_budget`
and is described by the cut and by the planned book page as "the decision path alone". The field
figures the lane is built on are exactly such stalls: with 2 bindings, the longest callback of a
minute was 100 us or more in 22 of 74 minutes and once 4246 us - environmental noise, not decision
cost. (iii) Manual check 2 expects "No line with `callback_over_budget` above 0" on an idle machine,
which the same daemon's own history contradicts, and manual check 1 tells the owner that the numbers
decide "whether acceptance (c) holds in the field". The plan's own D3 says the field counter is
"evidence, not a gate"; the cut's manual checks make it a gate.

**Consequence.** The owner reads an INFO counter as a pass/fail line. Either the counter is non-zero
on a normal day - which the owner's own log says it will be - and the owner reports a breach that is
not a defect of the software, or the owner dismisses the counter as noise and the field evidence the
lane exists to collect (plan D3, F-16) is thrown away. Checkpoint 3's item 7 ("record the
over-budget counter and `longest_callback_us` lines") then has no defined reading, and the numbers
reach the book sync described as a verdict on acceptance (c).

**Confidence.** CONFIRMED - the summary rule, the writer's period and the field figures are all in
the cited code and the cited reports.

**Breaks.** The plan's D3 (evidence, not a gate); roadmap item 3.5 (c)'s evidence value; the cut's
own non-goal ("no behaviour a user can see, except that the counters line of `daemon.log` gains two
fields") - the frequency of that line is also a user-visible change and is not in that list.

**What is needed.** A requirement that the counter is documented and read as a rate, not a verdict:
the manual check must ask for the number of over-budget callbacks per reporting minute next to the
same machine's `longest_callback_us` history, and its expectation must be phrased so that a stall
reads as a stall and not as a defect. The description of `callback_over_budget` must not call it "the
decision path alone" - it is "no action ran on the hook thread", which includes a preempted callback -
and the page must say that the field count is not a measurement of the 50-binding budget, which only
the bench measures. The lane must also state that the counters line now appears on roughly a third of
the minutes on the owner's machine, as a visible change of the log's rhythm.

---

## Minor findings

### M1. The three writer tests that hard-code the counters line are in the touch set but in no commit

**Where.** Cut section 5 (touch set: "`src/logging/writer.rs` | the three tests that print the
counters line (`:360`, `:384`, `:399`) carry the two new fields"), cut section 6 commit 6 ("File:
`src/logging/counters.rs`" only, with the six counters tests at `:325`, `:339`, `:380`, `:399`,
`:433`, `:486`), commit 7, commit 8. Code: `src/logging/writer.rs:360, 384, 399` (the expected
lines are the full counters line, hard-coded).

**Problem.** `Counter::ALL` grows by two, so `summary` prints two more fields, so the three
writer tests' expected strings no longer match. The touch set names the file and the lines, but no
commit in section 6 is assigned to it, and commit 6 is declared green.

**Consequence.** Commit 6 (or 7) is red until the developer notices the touch set and updates
`src/logging/writer.rs`, which contradicts the cut's "every other commit is green" and the lane's
commit-by-commit gate rule.

**Confidence.** CONFIRMED - the three expected strings are read on 7b107c0 and list every counter
field by name.

**Breaks.** The cut's section 6 commit plan and section 13 ("Every commit passes fmt, clippy and
test, except the declared red commit").

**What is needed.** Name `src/logging/writer.rs` with its three line numbers in the commit that adds
the counters, so that the commit that changes the line's format also updates every place that
asserts on it.

### M2. The new p99 bound has a probe but no decision rule for a failing probe

**Where.** Cut section 6, commit 3 ("The developer's probe: after this commit, run the bench once and
record R19, R19b, R19c and R19w into the lane's `bench-dev-probe.md`"), cut section 7 ("New rows'
budget: R19, R19b, R19c and R19w gate on p99 <= 100 us"), cut section 8.

**Problem.** The cut sets a new statistical bound on a statistic no existing row gates on (the D10
and D13 rules gate p50; R16 only reports its p99), and the cut names the probe that CLAUDE.md asks
for but not what the developer does when the probe's p99 is above 100 us: no fallback statistic, no
noise-floor row, no rule that a breach must be attributed to the machine before it is called a
defect. The owner's own field data (F-16) shows that on a real machine a callback can exceed 100 us
for reasons outside the daemon (22 of 74 minutes, maximum 4246 us, with 2 bindings), so the p99 of
2000 samples is the statistic most exposed to that noise.

**Consequence.** The lane stops at the tester with a breach it cannot judge, or a breach is reported
as a defect of the change although the cause is the machine; every later lane then inherits an R19
family whose p99 is noise-dominated, and the D10 p99 comparisons against it become unreadable.

**Confidence.** PLAUSIBLE - the bench's p99 noise floor on the owner's machine has not been
measured, and the field figures come from another process under another load.

**Breaks.** CLAUDE.md's "A cut that sets a new latency bound probes it with a diagnostic row first"
(the probe is named; its outcome rule is not).

**What is needed.** A decision rule for the probe: what the developer reports when the probe's p99
exceeds 100 us, which statistic then carries the acceptance line, and what the tester must attribute
before a breach is called a defect. If another statistic is to carry the line, it needs a row id from
the plan's central allocation, which this lane does not have.

---

## Topics walked, absent or clean, with no consequence

- **Hook-path purity.** The new hook-path work is one `Duration` compare on the already computed
  `ran` plus one `fetch_add` (`Ordering::AcqRel`, `src/logging/counters.rs:187-192`) only for a
  callback of 100 us or more. No allocation, no lock, no Win32 call, no timer, no wake-up, no
  `log::`. The scan test in `src/logging/mod.rs:334-394` looks for the log crate in the callback file
  before its test module; `counters::bump` and `counters::over_budget` do not match it. The dropped
  `bool` at the six test call sites (`src/hook/keyboard_hook_callback.rs:1093, 1095, 1120, 1157,
  1187, 1224`) and at `src/hook/main_thread.rs:853` is not a warning. `CLAUDE.md` principle 1's list
  is amended by the orchestrator's chore as the cut describes.
- **The split's semantics.** `ran` is taken at `src/hook/keyboard_hook_callback.rs:439`, after
  `carry_out` (which runs the fast action inline) - so `callback_over_budget_with_action` really
  contains the action's own cost, and `callback_over_budget` really means "no action ran on the hook
  thread". The rejected alternative (splitting on "the decision fired something") would indeed put a
  queueing stall in the wrong bucket.
- **Registry independence.** `from_ron_str` passes `&BindAction::get_system_combination` as the
  hotkey lookup, but `expand_with_auto_blockers` calls it only for a binding that sets
  `block_original_combo` (`src/config/loader.rs:347-366`); no binding in either config sets it, so
  the count is 50 on every machine and no registry is read. The cut's D2 claim holds.
- **Central row allocation.** Only R19, R19b, R19c, R19w, R19e, R17f and R17p are taken, exactly the
  plan's section 4 allocation for this lane; R20-R26 are not reused and R27/R28 are left alone.
- **R19 vs R19w comparability.** `sort_by_specificity` sorts by key count only and is stable
  (`src/engine/mod.rs:504-506`), and the four added clauses change no key count, so both configs
  are traversed in the same order; the two rows are built identically (D6), so p3-3.2's "H R19w p50
  <= H R19 p50 + 0.1 us" compares like with like - subject to I3.
- **R19c's chord.** `Chords::on_key_down` returns `Pending` for a repeat of the first key of a
  pending entry (`src/engine/chords.rs:96-113`) and the engine's key-up path does not touch the
  chords, so no waitable timer is armed inside the samples; the pre-press outside the timing is
  correct, and the timers of the chord are not re-armed.
- **The blockers' cost.** `blocker_matches` short-circuits on `is_trigger_key`
  (`src/engine/matching.rs:97-106`), so the four auto-blockers cost no `GetAsyncKeyState` on a key
  they do not match; the R19 rows are not inflated by them.
- **The title path's asymmetry.** A `keys` binding's `when:` is asked only after its keys match
  (`src/engine/winner.rs:59-88`), so `BUDGET_CONFIG` never reads a title for the unbound A, while a
  chord's and a sequence's `when:` is asked on every non-repeat key-down
  (`src/engine/mod.rs:860, 892`) - which is exactly the difference R19w is meant to show. The
  per-event `OnceCell` (`src/hook/keyboard_hook_callback.rs:184`) keeps that to one title read per
  event.
- **The bench stays inert.** No hook is installed, nothing is injected, no registry is written; the
  R17p row posts to the bench's own message-only window and drains it outside the timing, following
  the R15 pattern. `src/bench.rs:14-18` stays true.
- **The counter mechanics.** `SLOTS` 13 to 15, the two variants after `PasteDropped` so every
  existing column keeps its place, `ALL`, `slot()`, `warns()` false for both, the two Display
  arms, `summary`'s "all counts 0 and no slow callback" rule and the INFO rule - all consistent with
  `src/logging/counters.rs:19-281`. The `Display` names are snake_case, as
  `counter_names_are_snake_case` requires.
- **Owner decisions.** Exact modifier matching (the plain combos name their modifiers; no
  `allow_extra_modifiers` is set), repeat defaults (the deferred bindings are Tap/Hold/DoubleTap and
  never repeat; `DoNothing` does not repeat), RON (both configs are RON), the `log` crate plus the
  in-house sink (unchanged), the licence (unchanged). No new dependency and no new Cargo feature
  (`Cargo.toml:45`).
- **The re-location table.** The line references I sampled hold on 7b107c0: `src/bench.rs:261`,
  `:288`, `:502`, `:541`, `:554`, `:575`, `:761`, `:826`, `:1298`, `:1302`, `:1360`,
  `:1439`; `src/logging/counters.rs:19`, `:98`, `:118`, `:168`, `:187`, `:261`, `:325-506`;
  `src/logging/mod.rs:49`, `:334`, `:364`, `:405`; `src/logging/writer.rs:231`, `:360`,
  `:384`, `:399`; `src/hook/keyboard_hook_callback.rs:304`, `:327`, `:439`, `:440`, `:472`;
  `src/hook/main_thread.rs:773-775`, `:853`; `src/config/loader.rs:223`, `:232`, `:347-366`;
  `src/engine/mod.rs:504`, `:860`, `:892`; `src/engine/chords.rs:81-83`, `:96-113`;
  `src/engine/winner.rs:59-88`; `src/data/binding.rs:72-79`, `:159-171`;
  `src/data/key_combination.rs:50`; `src/data/key_spec.rs:173`; `src/data/condition.rs:25-86`;
  `src/platform/foreground.rs:150`, `:156`; `src/core/windows_actions.rs:192-240`;
  `book/src/roadmap.md:707`, `:762-774` (acceptance (c) at `:770`);
  `book/src/config/errors.md:272`; `book/src/build-and-run.md:147` (its "twelve counts" is stale
  today, as the cut says); `book/src/glossary.md:135` ("Thirteen atomic counts").
