# Code review (delta): p3-3.4-groundwork @ 79335bc

APPROVED (Critical 0, Important 0, Minor 0)

Delta only: `git diff d692b65..79335bc` - two commits, `cfd2c5e` and `79335bc`, one file,
`src/hook/main_thread.rs`, +50 / -5. Round 1's `review_r1.md` examined `d692b65`; nothing outside
the delta was re-reviewed.

## Gate: fmt ✅ · clippy ✅

- `cargo fmt --check` - exit 0.
- `cargo clippy --all-targets --locked -- -D warnings` - exit 0. Cargo reported a cached finish
  (`Finished dev profile ... in 0.10s`), which means its content fingerprint matched an earlier
  successful clippy run; the sources are those of the clean `79335bc` tree, so that clean result is
  a result for this HEAD.

## Tests I ran (targeted; the full suite is the tester's)

| Filter | Result |
|---|---|
| `hook::main_thread::tests::` (`--test-threads=1`) | 41 passed, 0 failed, 4.97 s |
| `hook::main_thread::tests::` (default parallelism) | 41 passed, 0 failed, 2.01 s |
| `platform::message_loop::tests::` | 2 passed, 0 failed |
| `hook::installer::tests::` | 5 passed, 0 failed |
| `logging::tests::` | 9 passed, 0 failed |

41 is round 1's 39 plus the two new tests. The last three are the scans that read
`src/hook/main_thread.rs`; they stay green, so the new test code does not leak into the
`production_lines` of any scan.

## Remarks

### 🔴 Critical (UB, data race, lost/stuck keys, hook loss, safety-rule breach, injection loop)

None.

### 🟡 Important (wrong under realistic conditions, roadmap criterion unmet, missing pinning test)

None.

### 🟢 Minor (optional)

None.

## Previous remarks

| # | Status |
|---|---|
| M1 - two of the three request error paths had no test | ✅ **closed** by `cfd2c5e`. `Busy` is asserted at `src/hook/main_thread.rs:2210` and `NoAnswer` at `:2224`; `ShuttingDown` keeps its two assertions at `:2191` and `:2327`. Acceptance line A3 is now met in full: each of the three error paths has a test that asserts it. |

## The checks the brief asked for

**Test code only.** `git diff --stat d692b65..79335bc` names one file, `src/hook/main_thread.rs`.
Every hunk header is inside `mod tests {` (`src/hook/main_thread.rs:999`): `@@ -1344,0 +1345 @@`,
`@@ -1361 +1362,3 @@`, `@@ -1382,4 +1385,5 @@`, `@@ -1389,0 +1394,5 @@`, `@@ -2187,0 +2197,36 @@`.
No production line, no book page, no `Cargo.toml` / `Cargo.lock`.

**Nothing weakened.** The five removed lines are the four-line `looper.join()...` chain, moved
after the assertions, and `main.run(&hook)`, replaced by `let outcome = main.run(&hook);`,
`let _ = done_tx.send(());`, `outcome` (`:1362-1364`). The `closed` assertion and its message are
byte-identical (`:1390-1393`), and
`looper.join().expect("the loop thread does not panic").expect("the loop ends on WM_QUIT without an error")`
is preserved at `:1395-1398`. Grep over the added lines finds no `#[ignore]`, no `#[allow]`, no
`unwrap`, no print macro and no non-ASCII byte. No test was disabled and no expectation was
changed; the two new tests and the `ended` assertion are additions.

**`cfd2c5e` - the two tests really exercise `Busy` and `NoAnswer`.**

- `a_request_to_a_full_queue_is_busy` (`src/hook/main_thread.rs:2198`) fills the queue with
  `REQUEST_CAPACITY` (`:111`, 8) `request_reinstall` calls and asserts that the next one returns
  `Some(MainThreadError::Busy)` (`:2210`). The main thread is alive, so `try_send` returns `Full`
  and not `Disconnected`: this is `send`'s `Err(TrySendError::Full(_)) => Busy` arm (`:634`), not
  the `ShuttingDown` arm (`:635`).
- `a_request_that_nobody_answers_times_out` (`:2216`) calls `set_enabled(false)` with no loop
  running and asserts `Err(MainThreadError::NoAnswer)` (`:2224`) plus `begun.elapsed() >=
  REPLY_TIMEOUT` (`:108`, 2 s). The channel is connected, so `recv_timeout` returns `Timeout` and
  this is `answer`'s `RecvTimeoutError::Timeout => NoAnswer` arm (`:647`), not `Disconnected`
  (`:648`).
- Both sit in `#[cfg(test)] mod tests`, use the real `MainThread::new()`, `main.handle()`,
  `request_reinstall` and `set_enabled` and real constants, and mock nothing.
- **Can they fail?** `MainThreadError` derives `PartialEq`, so a wrong mapping fails the
  `assert_eq!`; a capacity constant larger than the channel's would make the fill loop's
  `.expect("the queue takes the request")` panic; a handle that gave up before `REPLY_TIMEOUT`
  would fail the `elapsed` assertion. I did not replay the mutations myself (I do not mutate the
  tree); the brief reports that the tester proved both able to fail.

**`79335bc` - the bound reports instead of masking a hang, and the test keeps its meaning.**
`done` is sent only after `main.run` returns (`:1363`), `ended` is
`done.recv_timeout(Duration::from_secs(5)).is_ok()` (`:1389`), and the assertions run before the
`join()` (`:1390-1398`). The four outcomes, against the test before the change:

| Outcome | Before | Now |
|---|---|---|
| correct pump | green | green |
| a pump that never consumes the wake (spins) | **hung for ever** in `join()` | `closed` false after 1 s, `ended` false after 5 s, red on the `WM_CLOSE` message |
| the loop thread panics | red, "the loop thread does not panic" | red, "the loop thread did not end on WM_QUIT within 5 s" (the panic text is still printed by the panic hook) |
| `main.run` returns `Err` | red on the second `expect` | red on the same `expect`, after both new assertions pass |

So the red/green verdict is identical for every outcome; the only change is the first message in
the panic case, and the hang is now bounded. The meaning of the test - a `WM_CLOSE` posted behind
a `MAIN_WAKE` must be dispatched without more input - is carried by the unchanged `closed`
assertion, which is still asserted first. The bound is exactly the executor's twin
(`src/core/executor/mod.rs:898-903`: same 5 s, same message, same order), so the two twins now
report the same way.

**5 s is not too long.** Under a planted pump mutation the test takes about 5 s and then fails; a
5 s red in one test is not a hang, and the five lanes after this one pay 5 s rather than an
unbounded wait. On the failure path the loop thread is left unjoined and spins until the process
exits - the same as the executor's twin, and libtest does not wait for detached threads.

**House style.** `expect` with a concrete reason and no `unwrap`; ASCII; no logging added, so no
path-qualified-logging question arises; no print macro. The subjects are `Tests: main thread:
cover the Busy and NoAnswer error paths` and `Tests: main thread: bound the twin test's wait for
the loop to end` - `<Area>: <what>` with `Tests` as the area, the form the tester's commits on
`master` use, and `main thread:` as a sub-area. One coherent item per commit; `cfd2c5e`'s parent
is `d692b65`, so nothing was amended. Both trailers name `Claude MiniMax-M3.1-Flash 5.5`; the
ruling says the tester wrote these two commits, and the tester's commits on `master` carry the
same model name, so the trailer names the model that wrote them.

**Repository state.** `master` and `origin/master` are
`51ad7d86cc5f17d53909a2f34613b2612d47338b`; HEAD is
`79335bc42b5399396509a8f3762406908cf7310a`; `git status --short` is empty.

## Checklist walked (items with no reachable failure, one line each)

- **R1 / hook path**: no production line changed, so the callback, its latency budget and its
  `code < 0` / sentinel / one-outcome structure are as round 1 found them.
- **R3 shared state**: the two new tests build `MainThread::new()` on their own thread and drop
  it; no new shared state, no `static mut`, no lock.
- **R4 atomics**: none touched.
- **R10 message loop and shutdown**: the only change to a loop test is a bound; the production
  loop, its one wait, its E5 check and the FU-1 guard are untouched.
- **Unsafe**: no `unsafe` block added or changed in the delta.
- **Tests**: no ignored test added; the module passes serially and in parallel; the added suite
  time is about 2 s, the second new test's `REPLY_TIMEOUT`, stated in `cfd2c5e`'s body.

## Positive

- FU-E1 and FU-T1 are closed inside the lane with test-only commits, and the two twins now report
  identically - the main loop's twin no longer hangs the gate of this lane or of the five after
  it.
- `a_request_that_nobody_answers_times_out` pins the wait itself (`elapsed >= REPLY_TIMEOUT`), not
  only the error value, so a handle that gave up early would be caught too.

## Open questions

None blocks the merge. Two facts belong to the tester rather than to this review: the full
`cargo test --locked` and `mdbook build` on `79335bc` (M-B3), and the mutation proofs that the two
new tests fail. I verified that each new assertion can fail by reading the code path it names,
not by replaying a mutation.
