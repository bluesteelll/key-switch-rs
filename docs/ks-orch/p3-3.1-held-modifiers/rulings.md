# Rulings of the orchestrator: lane p3-3.1-held-modifiers

## Cut round 1: the five questions of section 12

Ruled as the cut recommends, before the critique. All five are technical forks inside the approved scope; none reopens an owner decision.

| ID | Ruling |
|---|---|
| Q-A | The Ctrl+Shift waiting-Tap scenario does not flip on `a3eea5a`: it keeps `expect_down_in_windows("LCtrl")`, gains the isolation check, and its comment and known issue 68 change. The orchestrator corrects the parenthetical in `spec.md`; the code is not changed to force a flip. |
| Q-B | `PressKey` with a combination is capped at 8 keys, with the error text `PressKey: a combination may name at most 8 keys, got 9`. The cap is what `BATCH_CAPACITY = 40` pays for. |
| Q-C | The wrap batch's own `E8` pairs do not count against the once-per-press mask: they belong to the batch, not to the press. |
| Q-D | The new bench rows (R21m, R22m, R22h, R23, R23w) carry H-internal gates; only the rows that exist on both trees, R1, R2 and R3 included, are compared P against H. |
| Q-E | The orchestrator writes the second sentinel value into `CLAUDE.md` principle 3 at the merge step of this lane, when the code exists; the lane does not edit `CLAUDE.md`. |

## Critique round 1

Critique: `critique.md` (793 lines), `Critical 0 / Important 8 / Minor 12`, verdict `CHANGES_REQUESTED`. About 260 anchors were read and compared; 11 are wrong, 13 ranges are loose, one count is wrong, four documentation lines are missing from the docs table. Every finding is accepted as a requirement. The architect patches the cut; the critic then checks the twenty findings and the patched regions (round 2).

| ID | Ruling |
|---|---|
| I-1 | The repair rule gets one reading: a key-down is owed only when a key-up for the same code exists later in the same `strokes` slice. The test that only that reading produces is added to C19/C20: a batch cut after its restore key-down owes nothing. |
| I-2 | The owner's rule forbids turning a lost state into a stuck one, so rewriting residual (b) is not an acceptable closure. Either the guard stops trusting a record that no OS read has confirmed since the modifier's last key-down on a decision that reads no OS state (the timer path), so that the guard's question and `held`'s source are the same question on every path; or the cut enumerates the reset paths and the missed-key-up path and proves that `on_timer` can never see a stale `active` flag. The critic's unverified point (which `ResetReason`s run on a session switch or a hook timeout) is settled by reading the tree, not by assumption. |
| I-3 | The own-key adjustment is stated per event kind (key-down, auto-repeat, key-up of a passed key), and the scenario that pins the repeat is added: a passing modifier's repeats must not fire wrapped output with that modifier down, or the cut says what happens and why it cannot stick. |
| I-4 | The three tests that break in commits the cut declares green are named in those commits with their new values: the 640-byte buffer pin, the sentinel count of 2, and the constant that becomes dead. |
| I-5 | One sentence fixes the shape of a masked decision that fires one wrapped action -- one `SendInput` of 8 strokes, or two of 2 + 8 -- and C5 asserts the counts of that shape. |
| I-6 | The docs table gains the four `actions.md` lines that state the old behaviour (`:173`, `:174`, `:175`, `:487`), each with its commit and its new text. |
| I-7 | The eight acceptance scenarios are added in a commit where they can read `held` and `Fired::release`; either the harness API moves earlier or the scenarios move to C7. That commit's red is stated. |
| I-8 | The release set gets an assertion of its own, independent of `Fired::release` (the expected release for a binding kind and a held set), and clause (a) of `check_output_isolation` is expressed in terms of the payload and the modelled OS, so that an over-release fails. |
| M-1 | The mask function's call sites are cited at their real lines (`src/engine/mod.rs:1001`, `:1051`). |
| M-2 | D2 says five fire sites in `gestures.rs`, and lists five. |
| M-3 | One sentence says which predicate the oracle models: `ModifierSet::MENU` is five codes with the generic Alt, `held` is the eight sided codes. |
| M-4 | The four loose `keys.rs` ranges are tightened. |
| M-5 | D7 lists both exhaustive matches that need a new arm (`src/core/windows_actions.rs:218-234`, `src/core/executor/mod.rs:150-172`) and says what `FastAction::PressCombo` does in `run`. |
| M-6 | A unit test on `key_event` or `decide_event` with `scanCode: 0x21D` pins the adapter's copy, so that Q9 cannot be a no-op. |
| M-7 | D9's "nothing was pasted" boundary reads "at or below the number of strokes before the payload". |
| M-8 | The one-directional compatibility claim gets one `CHANGELOG.md` line under Changed. |
| M-9 | The four wrong anchors and five loose ranges of D2, D3, D4, D4a, D5, D6, D9, D11, D15 and D17 are corrected. |
| M-10 | C11's predicted red names both expectation changes and says which test produces which line. |
| M-11 | The five wrong anchors, three loose ranges and the undescribed row change of D1, D5, D12, section 8 and section 9 are corrected; the change at `architecture.md:26` is described. |
| M-12 | The "mask before the actions" follow-up either names the order test that pins it, or stays open. |

Process: the architect appends a revision section to `cut.md` (the approved text is not rewritten; each patched decision gets a pointer), the critic runs round 2 on the twenty findings and the patched regions, and no third round is run unless round 2 finds a Critical or an Important.