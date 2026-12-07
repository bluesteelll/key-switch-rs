# State of p3-3.1-input-module at the interruption (2026-12-06)

The developer's task stopped on a provider limit ("Token Plan usage limit reached"), not on a problem with the work. Nothing is lost; this file says what is on disk.

## Repository

- Branch `fix/input-module` exists, cut from `master` `fc97949ba1037edf55eb24a41129fa2d460c8156`; `master` = `origin/master` = `fc97949`, untouched.
- No commit on the branch (`git log master..HEAD` is empty).
- The working tree carries an uncommitted, ungated C1 in three files:
  - `src/hook/keyboard_hook_callback.rs`: one word, `pub(super) fn carry_out` -> `pub(crate) fn carry_out` (the cut's K2-I1 mechanism, so `crate::bench` can time R22).
  - `CHANGELOG.md`: one `### Added` entry naming R21v and R22 (roadmap item 3.1).
  - `src/bench.rs`: +61/-2, the row docs and the two rows `r21v_map_virtual_key` (one `MapVirtualKeyW(VK_LEFT, MAPVK_VK_TO_VSC_EX)`) and `r22_carry_out` (`carry_out` of `Decision { mask: true, fire: [PressKey(VK_LEFT)] }` through the recorder), both registered with 2,000 samples.
- No gate was run on this tree, no bench probe was run, and `impl.md` and `bench-dev-probe.md` do not exist yet.

## What remains

1. C1: the three gates, the bench probe (`bench-dev-probe.md`), the C1 invariant check (`git diff master..C1 -- src/hook/keyboard_hook_callback.rs` shows one line), the commit.
2. C2 to C9 exactly as `cut.md` prescribes, each red-first and gated.
3. `impl.md` with the commit table, the gate results, the pin proofs with restore evidence, the bench probe numbers, the deviations, the C9 permalink record, the non-config pages left for the book sync, and the last line `DONE`.

## Rules that still hold

No daemon, `swch`, hook, `SendInput` or registry write; no `cargo test --release` except the `--lib` bench command of `src/bench.rs:10`; no ignored test; no amend, `--force`, `--no-verify`, `reset --hard`, `stash` or `clean`; CRLF and ASCII-only source.
