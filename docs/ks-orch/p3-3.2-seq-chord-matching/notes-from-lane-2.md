# Notes from lane 2 (p3-3.4-groundwork) for lane 3 (p3-3.2-seq-chord-matching)

Written by the orchestrator on 2026-12-06, after the round-3 critique of lane 2's cut.

## FU-O1 - the claim-by-key rule needs one synthetic config

Lane 2's KS-25 oracle pairs a fire with an unclaimed `(key, press number)` identity whose key its binding names. The
architecture critic traced all nine configs of the property harness and found the rule **unreachable as a false red or
a missed double fire in lane 2**: no config has a multi-key gesture group sharing a key with a single-key gesture
binding that fires in the same timer step.

Lane 3 rewrites `src/engine/gestures.rs` and its matching. When it changes gesture groups, the shape that makes the
rule ambiguous can appear. Settle it there with **one synthetic config** that puts a multi-key group and a single-key
binding on the same key and fires both in one timer step, and state whether the oracle needs the binding identity in
the claim. Until then the rule is accepted as is.

## What lane 3 inherits from lane 2

- The `#[cfg(test)]` collector in `Gestures` and the harness press-number chain (accepted ruling Q1 of lane 2). If
  lane 3 moves or renames the fire pushes, the collector's five append sites move with them:
  `press` `:196`/`:199`, `other_key_down` `:346`, `on_timer` `:377`, `fire_closed_windows` `:401`,
  `release` `:285` in `src/engine/gestures.rs` at `51ad7d8`.
- The property net at 556 seeds and the 10,584 scripts under the KS-25 check, plus the purity scan over
  `src/engine/*.rs` that replaces the roadmap's literal `rg` acceptance line.
- The lexical scan helper in `src/scan.rs` (`code_lines`: exactly one entry per source line). Lane 3's scans should
  use it instead of a line-based helper.
- Three scans that lane 2 deliberately did **not** migrate (follow-up FU-S1): `keyboard_hook_callback.rs:1656`,
  `system/system_function.rs:362`, `hook/watchdog/mod.rs:2816`. Lane 4 is the natural place to absorb the two
  injection scans.
- Bench: lane 1's R19 family stays gated, and R19w may be `NOT MEASURED` with an untitled foreground window - see
  `notes-from-lane-1.md`.
