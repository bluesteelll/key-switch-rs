# Notes for p3-3.1-input-module from lane 3 (p3-3.2-seq-chord-matching)

Written by the orchestrator after lane 3 was merged and pushed. Lane 3: 23 commits, merge `f6eeaa8`, follow-up `fc97949`;
`master` = `origin/master` = `fc97949` (2026-12-06). Read `CLAUDE.md` for the house rules; this file only carries what lane 3
learned.

## 1. The tree is not the one the spec was written on

`p3-3.1-input-module/spec.md` and `phase-3/scope/3.1-input.md` were read on `252daef`. Three lanes have landed since:
`p3-3.5-budget-bench` (counters, bench rows R19-R26), `p3-3.4-groundwork` (the main loop, the property net, the lexical
scan helper, the shutdown guard) and `p3-3.2-seq-chord-matching` (the engine's shape arms). Re-locate every anchor on
`fc97949` before relying on it. The files lane 4 touches (`src/core/windows_actions.rs`, `src/data/sequence.rs`,
`src/system/system_function.rs`, `src/hook/keyboard_hook_callback.rs`) were not changed by lanes 1-3 in their builder
regions, but line numbers in `keyboard_hook_callback.rs` and `src/logging/*` may have moved; check with `git diff`.

## 2. What lane 4 owns from the follow-up list

- **FU-S1**: three source scans still use the line-based helper with the lexical holes lane 2 closed:
  `src/hook/keyboard_hook_callback.rs:1656`, `src/system/system_function.rs:362`, `src/hook/watchdog/mod.rs:2816`.
  They migrate to the lexical helper together with this lane's own `SendInput(` scan. The cut decides whether that is one
  commit or its own; it is in scope, not a follow-up of lane 4.
- FU-W1 (`src/logging/writer.rs:228-230`) belongs to the next lane that touches that file; lane 4 does not, unless its
  counters change makes it do so - then say so in the cut.
- FU-O3 and FU-O4 wait for an owner decision; they are not lane 4's.

## 3. Lessons that cost lane 3 a round

1. **Pin every step, not only the first.** The tester's mutation sweep found that the exact-modifier rule was pinned at
   step 0 only; a later-step mutation left all 1066 tests green. Every rule this lane adds needs a pin that fails under
   the mutation that breaks it, proven with a temporary edit that is never committed.
2. **A refactor can silently unpin an existing rule.** Two item-1.1 leak forms (Hold, DoubleTap) stopped being caught
   by any test after lane 2's groundwork; lane 3 added the two pins (`src/engine/scenarios.rs:3584`, `:3607`). This lane
   moves four builders and deletes one pin (`data::sequence::tests::the_paste_adds_no_injection_site`): before deleting
   anything, make sure the behaviour it pinned is pinned elsewhere in the module.
3. **The mutation sweep is reusable.** `<orch>/p3-3.2-seq-chord-matching/mutate.ps1` holds the five item-1.1 leak forms
   and lane 3's own mutations; the tester re-runs the sweep on every round. Ask for the same on this lane's rules.
4. **Documentation is where the Important findings came from.** Round 1 found two Important defects, both in the book:
   a sentence the Breaking change made false on the config reference's entry page, and two clauses that contradicted
   the loader. When a change alters documented behaviour, sweep every page that states it - including
   `book/src/config/README.md`, `book/src/glossary.md`, `book/src/overview.md`, `book/src/roadmap.md` - not only the
   pages the plan lists.
5. **Check new sentences against the code, not against the commit message.** Round 2 found a sentence that named the
   wrong owner of an action; the code was right and the page was wrong.

## 4. Conventions settled in lane 3

- A page that says "Facts describe commit X" must not call X "the head of the lane". If this lane changes such a line,
  name the commit whose behaviour the page describes and leave the merge sha to the orchestrator's merge step.
- `book/src/config/known-issues.md` legend: a **Fixed** row links the merge commit. A lane writes the branch name; the
  merge step replaces it (R1-M3 in lane 3).
- A Breaking change goes under `## [Unreleased]` -> `### Changed` with the word **Breaking**, and the owner is not
  re-asked (owner decision of 2026-10-25). Lane 3 landed one this way (C7).
- The working copy is CRLF; an editor can leave a file LF-only. Restore CRLF before committing and say so in `impl.md`.
- Source stays ASCII. Book pages may keep their section signs and dashes.
- Testers work in git worktrees under the lane folder and remove them; the shared checkout is read-only to them while
  the reviewer reads it.

## 5. State of the test net and the bench

- `cargo test --locked` at `fc97949`: lib 1069 passed / 0 failed / 12 ignored; `tests/ipc_roundtrip.rs` 7 passed;
  swch 0; doc tests 0. Twelve ignored tests are manual checks for the owner; none was ever run by an agent.
- The bench rules are unchanged: the lane's tester runs the bench on the parent and on HEAD, three runs each, and
  applies the comparison rules of `CLAUDE.md`; the bench is counted apart and never as a pass.
- The key-to-action path is the owner's top non-functional priority. Lane 3 added no allocation, lock, Win32 call,
  timer or wake-up to it, and its bench gate (R19w key-down mean against R19's) passed. This lane's spec promises the
  same for every event that fires no key action; hold it to that.
