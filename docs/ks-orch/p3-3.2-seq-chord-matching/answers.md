# Orchestrator answers to the architect's questions (p3-3.2-seq-chord-matching, 2026-12-06)

The cut is `CUT READY` (613 lines, sixteen commits). None of the seven questions blocks the lane; all seven are
answered here, each as the architect recommended, and are binding for the critic, the developer, the tester and the
reviewer. The reasoning is recorded so a later round does not re-open them.

| # | Question | Ruling | Why |
|---|---|---|---|
| Q1 | The R19w gate becomes a **derived key-down statistic** instead of a new row id | **Accepted.** The plan's row allocation has no id left, and nothing about what is timed changes; the derived statistic is reported next to the R19 family. | The lane's point is that the title read on unrelated keys is gone; a derived mean over key-down events measures exactly that. |
| Q2 | A gate that cannot show its cost is reported `NOT MEASURED`, never silently passed | **Accepted.** The tester reports the status either way. | Lane 1's results analyst already warned that a skipped comparison reads as a pass; the status must be explicit. |
| Q3 | `would_consult` returns false for a shape **this key-down already fed**, narrower than the spec's letter | **Accepted.** The outcome is identical, and one foreground read is saved. | The one-winner rule (item 1.6) makes a second consult dead work; the spec's acceptance lines are about what fires and what passes, not about the number of reads. |
| Q4 | `roadmap.md:723` and KS-16's suggested fix phrase the wait as "a strict subset of the next step, usually its modifier", wider than the lane spec's modifier-only rule | **Implement D2 as the spec states (modifier-only) and file the wider rule as FU-O3.** No acceptance line covers a non-modifier subset, and for that case the narrower rule is today's behaviour. | Widening the wait would change behaviour for cases nobody specified and nobody tested; the roadmap wording is reconciled in the book sync. |
| Q5 | The Breaking change (exact modifiers on steps, `allow_extra_modifiers` on `sequence`) lands in C7 with the CHANGELOG word | **No owner re-ask.** The owner decision of 2026-10-25 (exact modifier matching with a per-binding `allow_extra_modifiers`) and the lane spec cover it. | The owner already decided the semantics; the lane only applies them to sequence steps. |
| Q6 | FU-O1's pre-declared branch: if the synthetic config cannot live inside `CONFIGS`, file **FU-O2** instead of growing an engine fix into this lane | **Accepted.** | This lane is a matching fix with a Breaking change; an engine change to the oracle would widen it beyond its spec. |
| Q7 | The "Facts describe commit" sha is C15's, since the merge commit does not exist yet | **Accepted.** A `--no-ff` merge makes it an ancestor, and C16 changes no source file. | The commit map describes the branch, not the merge. |

## What the critic must check first

1. The trigger-key rule for steps (KS-15) against the spec's wording: a step counts only when the pressed key is one of its trigger keys and its keys match by the combo rule; an unrelated key pressed while a step's keys are held neither completes nor re-arms anything and passes.
2. The modifier wait (KS-16): the deadline does not move, no timer is asked for, and the 2.2 `seq` token discipline holds.
3. The deletion of `KeyState::mark_completed` and both completed key lists (F1 of 2.3): what it changes for a held key with no record and for a `RepeatSuppressed` one, and whether the cut's argument for deletion over a guarded function is sound.
4. Known issue 19 under the one-winner rule: one key-down feeds one shape once, the first binding in file order fires once, **no allocation**.
5. FU-O1's synthetic config: does it really exercise the multi-key group sharing a key with a single-key binding that fires in the same timer step, and do lane 2's five collector append sites survive this lane's changes?
6. The bench gate: the derived key-down statistic, the mandatory diagnostic probe on P, the evidence row R20, and the `NOT MEASURED` rule.
7. The sixteen-commit map: one coherent item per commit, a named red and the tree each mutation runs on (the tree must hold both the mutation site and the observing test), no gap or overlap, C7 carrying the Breaking CHANGELOG entry.
8. The latency statement: the live title read and two `to_lowercase` strings leave unrelated key-downs, one `Vec` per completion goes away, nothing is added on any path.
9. The docs list: `README.md`, `src/config/default_config.ron` and the config book pages, with every published RON example through `cfgcheck`; non-config pages to the phase book sync with `file:line`.
