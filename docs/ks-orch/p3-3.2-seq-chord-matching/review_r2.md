APPROVED (Critical 0, Important 0, Minor 1)

# Round 2 review: lane p3-3.2-seq-chord-matching (roadmap item 3.2)

Delta-scoped: the delta `9a75363..21b4d63` (six follow-up commits) and whether each round-1 finding is closed. Everything was read through git; no file in the repository was edited.

| Item | Value |
|---|---|
| Branch | `fix/sequence-chord-matching` |
| HEAD examined | `21b4d631f9092b9cb579be203bfd71c986baf35c` |
| Base | `master` = `ad578082cf0479dab67212c5b1b358ce0ed35e9f` |
| Round-1 HEAD | `9a753637b7448c158dad60f7078b65b5b610231b`, still an ancestor of HEAD (`git merge-base --is-ancestor` exit 0), so nothing was amended |
| Delta | 8 files, +84 / -8 |
| Gate, static half | `cargo fmt --check` exit 0; `cargo clippy --all-targets --locked -- -D warnings` exit 0 |
| Gate, tests | not run; `cargo test` belongs to the tester |
| Working tree | clean (`git status --short` empty) |

Counts: one new Minor (R2-M1). R1-M3 stays open by design and is not counted again.

The delta touches `book/src/config/README.md` (1 line), `book/src/config/errors.md` (2 lines changed, 1 added), `book/src/config/kinds.md` (1 added), `book/src/glossary.md` (1), `book/src/overview.md` (1), `book/src/roadmap.md` (1), `src/bench.rs` (2 comment lines) and `src/engine/scenarios.rs` (+74, three tests). `git diff --stat 9a75363..21b4d63 -- src/engine src/config src/data src/hook src/core src/platform` reports `src/engine/scenarios.rs` alone: no engine, gesture, executor, loader, hook or platform file changed in this round.

## 1. The six round-1 findings

| Finding | What round 1 asked | Closing commit | Verdict |
|---|---|---|---|
| R1-I1 | `errors.md:148` and `:195` described the flag's load check and the duplicate rule wrongly | `6fe2b90` | Closed |
| R1-I2 | `config/README.md:43` still called the flag `keys` only | `6fe2b90` | Closed |
| R1-M1 | `src/bench.rs:849-851` called the lane's gate the R19w p50 against the R19 p50 | `da3ff0f` | Closed |
| R1-M2 | two `sequence` bindings with one step list and different flags load without a warning, share one entry and can lose an action; undocumented | `0518996` | Closed; R2-M1 is open beside it |
| R1-M3 | `known-issues.md:49-51` name the branch where the legend at `:11` promises the merge commit | none, by design | Still open, owned by the merge step |
| R1-M4 | `glossary.md:55`, `overview.md:24`, `roadmap.md:1029` false at HEAD | `5915470` | Closed |

### R1-I1: closed

`book/src/config/errors.md:148` now lists the check order as: the kind, the action, the trigger and its range, a deferred trigger on `sequence`/`chord`, `allow_extra_modifiers` on `chord`, and `repeat: true` outside `keys` + `Immediate`. The loader check is `src/config/loader.rs:499`, `if matches!(kind, BindingKind::Chord { .. }) && raw.allow_extra_modifiers`, with its message at `:501`; it sits after the deferred-trigger check and before the `repeat: true` check, which is the order the bullet lists, and it rejects the flag for `chord` only.

`book/src/config/errors.md:195` now says the duplicate rule compares the same `allow_extra_modifiers`, and that only `keys` and `sequence` bindings can set it. `src/data/binding.rs:207-214` compares `self.allow_extra_modifiers == earlier.allow_extra_modifiers` for every kind, and `src/config/loader.rs:311-327` asks `duplicates` for every later binding of the file.

### R1-I2: closed

`book/src/config/README.md:43` now reads: `= false; keys and sequence: fire with other modifiers held too; a load error on chord`. That matches the loader and the lane's own `book/src/config/kinds.md:28` and `book/src/config/structure.md:151`.

### R1-M1: closed

`src/bench.rs:850` now reads: of p3-3.2-seq-chord-matching (R19w's key-down mean against R19's) compares like with like. `cut.md:427` states the gate as H R19w key-down mean <= H R19 key-down mean + 0.1 us, and `cut.md:463` as R19w's key-down mean against R19's (the gate, D10). The lane's own row doc at `src/bench.rs:145-149` says the gate compares those key-down means, and the helper doc at `src/bench.rs:2068-2074` says the same. The change is two `///` lines: no row, threshold, sample or statistic moved, and the file keeps its line count.

### R1-M2: closed, with R2-M1 open beside it

Both new sentences were checked against the engine, not against the commit message. `book/src/config/errors.md:295` and `book/src/config/kinds.md:90` claim four things, and all four hold.

1. The duplicate rule compares the flag for every kind, so two `sequence` bindings with the same steps and different flags are not duplicates and load without a warning: `src/data/binding.rs:207-214` and `src/config/loader.rs:311-327`, as above.
2. They still share one pending entry keyed by steps: `Sequences::on_key_down` (`src/engine/sequences.rs:118`) looks the entry up with `p.steps == steps`.
3. The second binding is consulted only for a key-down the first one did not feed: `would_consult` (`src/engine/sequences.rs:106`) returns `may_change && !already_fed`, and `already_fed` (`:93`) is true once the first binding started, advanced, completed (the entry moves to `done` at `:157-158`) or waited (the wait branch at `:175` sets `fed_event`) on this key-down. The engine asks it at `src/engine/mod.rs:899-900`, before the condition and before the feed.
4. When the first binding's abort removes the shared entry (`:179`), the second is not consulted for a key-down that is not a trigger key of step 0: after the removal `may_change` reduces to `is_trigger_key(&steps[0], key_down.vk)`, so `would_consult` is false and `src/engine/mod.rs:899` skips the binding.

Traced end to end with A = steps [F13, S] and the flag off, B = the same steps and the flag on: F13 starts the entry under A; S pressed with Shift held fails A's exact-modifier rule, A aborts at `:179`, B is never asked, and neither action runs. The two bullets describe exactly that.

### R1-M3: still open, by design

`git diff --stat 9a75363..21b4d63 -- book/src/config/known-issues.md` is empty. The branch name stays in `known-issues.md:49-51`; the merge step replaces it with the merge commit, as the orchestrator ruled. Not counted again.

### R1-M4: closed

The delta changes exactly one line in each of the three files, and the lines are the three the ruling named: `book/src/glossary.md:55`, `book/src/overview.md:24`, `book/src/roadmap.md:1029` (confirmed by grep at HEAD). Nothing else on those pages moved.

The roadmap F1 row is true at HEAD. `git grep -n mark_completed master -- src` finds `src/engine/keys.rs:254` and `src/engine/mod.rs:901`, `:927`; the same grep at HEAD finds nothing; `git log --oneline master..HEAD -- src/engine/keys.rs` gives `49c0203 Engine: delete the completion mark and the outcome key lists` (-41 lines). The claim that a key with no record now keeps what the bindings ask is the repeat tail at `src/engine/mod.rs:963-1000`: a blocked record suppresses, a passed record passes, and without a record the decision is left as the bindings asked. The row's evidence link `bf549c0/src/engine/keys.rs#L181-L192` is in range (636 lines at that commit) and is the `mark_completed` function itself, so it points at the defect the row describes.

## 2. Findings in the delta

### R2-M1 (Minor): section 8.3 gives the wrong owner of a shared entry's action, in the configuration the new bullets document

- Commit: `0518996` (the R1-M2 fix). The two wrong sentences are pre-existing; the delta puts a new bullet directly above one of them and a matching bullet in the same list as the other.
- Where: `book/src/config/kinds.md:93` (The first binding in check order whose `when` holds and whose step matches starts or advances it, and its action is the one that runs) and `book/src/config/errors.md:294` (only the first binding whose `when` holds runs its action); engine `src/engine/sequences.rs:157-158` and `:196`.
- Confidence: CONFIRMED (traced `Sequences::on_key_down`).
- Problem: the engine fires the action stored when the entry was created, not the action of the binding that advances or completes it. `src/engine/sequences.rs:196` stores `action: action.clone()` of the starting binding; the advance path never replaces it; the completion path takes `done.action` at `:158`, and the engine pushes it at `src/engine/mod.rs:926-928`. So starts or advances it, and its action is the one that runs is false whenever the binding that starts the entry is not the binding that finishes it. That needs the first binding to fail step 0 and to match a later step, which is exactly what different `allow_extra_modifiers` values, or a `when:` that turns true between two key-downs, produce. The two bullets the delta adds describe only the abort half of this configuration, so section 8.3 now documents one half and states the opposite rule for the other.
- Failure: a config with
  ```ron
  ( sequence: (steps: ["F13", "S"]), action: SwitchLanguage ),
  ( sequence: (steps: ["F13", "S"]), action: PressKey("Backspace"), allow_extra_modifiers: true ),
  ```
  Press Shift+F13: the first binding's exact-modifier rule rejects it, the second starts the entry and swallows F13. Release Shift, press S: the first binding matches step 1 and completes the sequence, and the action that runs is `PressKey("Backspace")`, the second binding's. `kinds.md:93` says the first binding's action is the one that runs.
- Why it matters: this is the configuration R1-M2 sent to documentation. A reader who follows the new bullet and the note below it concludes that the first binding's action always wins; in this interleaving the first binding's action never runs, and nothing says so. The engine's behaviour is defensible (one shape, one owner: the starter); the book is not.
- What to do: say in section 8.3 and in the `errors.md` bullet that the action that fires is the one of the binding that started the entry, whatever binding advances or completes it, and that a binding which fails step 0 under its own flag or its own `when:` can therefore see its action replaced by the second binding's. Documentation only; if the intended rule is instead that the completing binding owns the action, that is an engine change and needs its own lane.

## 3. Checked and found correct

**The three new scenario tests** (`425e3bf`, `21b4d63`) pin documented behaviour, and no file outside `src/engine/scenarios.rs` changed in either commit.

- `src/engine/scenarios.rs:1761-1786`, `a_later_step_does_not_match_with_a_modifier_only_step_0_names`: with steps [Ctrl+F13, S], Ctrl held from before step 0 makes step 1 fail the exact-modifier rule, the entry is reset and S passes. That is `book/src/config/kinds.md` section 8.2 item 2 (a step with an unnamed modifier held does not match, and its key-down passes). Traced: step 0 matches with Ctrl held, `combo_matches` at `src/engine/sequences.rs:146` rejects step 1 with `allow_extra_modifiers` false, `:179` aborts, `:183` finds no fresh start. Under the named mutation (the next-step `combo_matches` passing `true`) the sequence completes, so S is suppressed and SwitchLanguage fires, and both `expect_passed` and `expect_nothing_fired` fail. The pin is not vacuous and does not encode a bug.
- `src/engine/scenarios.rs:3584-3606`, `held_hold_binding_with_repeating_action_fires_once_when_one_repeat_is_followed_by_quiet`: `book/src/config/triggers-conditions.md:66` states that auto-repeat does not re-arm the gesture, so `Hold` fires once per press. The repeat tail suppresses the repeat from the key-down's record (`src/engine/mod.rs:963-1000`) and the `if !was_repeat` guard at `src/engine/mod.rs:815` keeps `gestures.press` out of it. With that guard removed, the repeat at +500 ms re-arms a 200 ms term that fires during `advance_ms(400)`, so `expect_total_fired` sees two Backspaces. The older pin at `:3563` cannot show this, as its own comment says: ten repeats 33 ms apart replace the press before its term can elapse.
- `src/engine/scenarios.rs:3607-3631`, `a_repeat_inside_the_double_tap_window_does_not_restart_it`: `book/src/config/triggers-conditions.md:16` and `:79` put the window's end at press time + ms and require a second press of the key, and `:62` arms a gesture only on a non-repeat key-down. With the guard removed, the repeat at +300 ms replaces the press with a window ending at +900 ms, the press at +700 ms completes the DoubleTap, and `expect_nothing_fired` fails.

**House rules on the delta.** No non-ASCII byte in any changed `src/` line; the only non-ASCII characters in the delta are the section signs the book already uses in the changed book lines. All eight files are CRLF in the working tree with no lone LF (`git ls-files --eol` reports `i/lf w/crlf` for each, and a raw scan counts 0 lone LF). No `#[allow]`, no new dependency (`git diff --stat 9a75363..21b4d63 -- Cargo.toml Cargo.lock` is empty). The six subjects follow `<Area>: <what>`, one item per commit, on top of `9a75363` with nothing amended, and all six carry the `Co-Authored-By` trailer in the form round 1 accepted. The tests use the existing `Scenario::repeat` helper (`src/engine/scenarios.rs:3101-3107`) and the file's own style; the two new tests at `:3584` and `:3607` sit next to the pin they complete, inside the auto-repeat region that ends at the `Suppression symmetry` header (`:3680`).

**Permalinks.** No book link points at any sha of this delta or at `9a75363`, and none points into `src/engine/scenarios.rs`, so the 74 added lines cannot move a pinned anchor. The two new cross-references (`kinds.md#s8-3` from `errors.md:295`, `errors.md#s18-7` from `kinds.md:90`) reuse anchors the same pages already used.

**Other book statements.** The delta adds no other claim. `glossary.md:55`'s on a `sequence` it relaxes every step is true: `allow_extra_modifiers` is passed to `combo_matches` at `src/engine/sequences.rs:146` and `:183`, so every step of the consulted binding uses it. No statement about the flag still says `keys` only: the remaining mentions (`glossary.md:199`, `matching.md:187`, `known-issues.md:37`, `:124`, `:141`, `actions.md:261`, `:266`, `keys.md:187`, `roadmap.md:338`, `:979`) are about `keys` bindings or about history.

## 4. Noted, not findings

- **A load error on chord, without `true`.** `config/README.md:43`, `overview.md:24` and the parenthetical at `errors.md:195` say the flag on a `chord` is a load error, or that only `keys` and `sequence` bindings can set it. `src/config/loader.rs:499` rejects `true` only, so `allow_extra_modifiers: false` on a chord loads. The same phrasing is already the lane's own (`kinds.md:28`, root `README.md:315`, `:657`, `:748`, and the loader's own message at `src/config/loader.rs:501`), while `glossary.md:55`, `structure.md:151` and `:185` say `true` on a chord. Round 1 accepted the existing phrasing, the delta only carries it to three more lines, and `false` is the default, so nothing loads differently from what a reader expects in practice. Left to the phase book sync.
- **The commit bodies claim that no file changes its line count.** `errors.md` and `kinds.md` each gain a line, so that sentence is not accurate for them. The conclusion holds anyway: every permalink in the book is pinned to a sha older than this delta, so no anchor moved (checked above).
- **The trailer names `MiniMax-M4`.** Same as round 1 and as `master`'s own commits; not raised again.

## 5. Not examined

- `cargo test` and the red proofs. The reviewer does not run tests or mutate the tree, so the developer's claims (the O2 mutation fails only the new step pin; the L2/L3 mutation of the group guard plus two scratch accessors on `winner.rs` fails only the two new pins) were not re-run. The pins were verified by reading the effect of the mutation, as above. The scratch accessors are not in the committed tree; `impl.md` holds the scratch diff that would settle why they were needed.
- The bench run and the R19w/R19 gate: the tester's, and the delta changed no bench logic.
- The book build and `cfgcheck`: not re-run; the delta adds no RON example.
- The twelve permalinks already stale on `master` and the non-config pages outside the three lines the ruling named.
- The 1346-permalink audit the developer reports over 21 pages; only the delta's effect on anchors was checked here.

## 6. Open questions

- With `allow_extra_modifiers: true`, the wait branch at `src/engine/sequences.rs:169-175` waits for any modifier key-down (`names_modifier(...) || allow_extra_modifiers`), while `book/src/config/kinds.md:79` (section 8.2 item 6) says that a modifier the next step does not name resets the entry and that only a modifier the next step names waits. The cut states the wider rule (`cut.md`, question 4); the book contradicts the code for a flagged `sequence`. This is pre-existing and untouched by the delta. The fact that would settle it is the orchestrator's decision whether the merge step or the phase book sync adds the clause.

REVIEW DONE
