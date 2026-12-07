**README.md?plain=1** - 1 links

| Page:line | Range | First cited line |
|---|---|---|
| book/src/build-and-run.md:318 | L907-L911 | is not 0, or that callback took 5 ms or more, one |

**src/bench.rs** - 1 links

| Page:line | Range | First cited line |
|---|---|---|
| book/src/glossary.md:339 | L1-L30 | //! The latency bench of roadmap item 2.2: the cost of the key path, how late |

**src/config/default_config.ron** - 5 links

| Page:line | Range | First cited line |
|---|---|---|
| book/src/config/known-issues.md:111 | L139-L147 | // Multiple bindings on the same combo and when: with different triggers |
| book/src/config/known-issues.md:113 | L305-L305 | // ( keys: "Ctrl+Pause",  action: Media(Next) ), |
| book/src/config/known-issues.md:114 | L345-L356 | // // Double-tap LShift to toggle CapsLock state. Made only of |
| book/src/glossary.md:93 | L253-L263 | ( |
| book/src/glossary.md:161 | L253-L263 | ( |

**src/core/windows_actions.rs** - 20 links

| Page:line | Range | First cited line |
|---|---|---|
| book/src/architecture.md:223 | L252-L280 | impl BindAction { |
| book/src/architecture.md:494 | L252-L280 | impl BindAction { |
| book/src/architecture.md:503 | L328-L342 | pub(crate) fn launch_process(exe: &str, args: &[String]) { |
| book/src/architecture.md:504 | L344-L367 | pub(crate) fn shell_open(target: &str) { |
| book/src/architecture.md:509 | L205-L236 |  |
| book/src/architecture.md:511 | L282-L289 | pub fn to_system_function(&self) -> Option<SystemFunction> { |
| book/src/architecture.md:629 | L328-L342 | pub(crate) fn launch_process(exe: &str, args: &[String]) { |
| book/src/config/actions.md:192 | L328-L342 | pub(crate) fn launch_process(exe: &str, args: &[String]) { |
| book/src/config/actions.md:204 | L334-L334 | match std::process::Command::new(exe).args(args).spawn() { |
| book/src/config/actions.md:207 | L33-L36 | /// Spawn a process with `Command::spawn`. The child outlives the daemon |
| book/src/config/actions.md:207 | L334-L334 | match std::process::Command::new(exe).args(args).spawn() { |
| book/src/config/actions.md:224 | L344-L367 | pub(crate) fn shell_open(target: &str) { |
| book/src/config/actions.md:236 | L351-L351 | ShellExecuteW( |
| book/src/config/actions.md:247 | L230-L232 | FastAction::Media(key) => { |
| book/src/config/actions.md:247 | L116-L128 | impl MediaKey { |
| book/src/config/actions.md:257 | L233-L233 | FastAction::DoNothing => {} |
| book/src/config/known-issues.md:76 | L351-L351 | ShellExecuteW( |
| book/src/config/known-issues.md:76 | L334-L334 | match std::process::Command::new(exe).args(args).spawn() { |
| book/src/config/known-issues.md:77 | L334-L334 | match std::process::Command::new(exe).args(args).spawn() { |
| book/src/glossary.md:209 | L169-L236 | /// An action that runs on the thread that fires it, the main thread, in the |

**src/data/sequence.rs** - 14 links

| Page:line | Range | First cited line |
|---|---|---|
| book/src/architecture.md:515 | L207-L240 | fn apply_window_op(op: WindowOp, target: HWND) { |
| book/src/architecture.md:515 | L114-L132 | /// Runs one step against `target`, on the calling thread. |
| book/src/architecture.md:523 | L134-L180 | /// Emits `s` as one batch: one Enter press for `\r\n`, `\n` and `\r`, one |
| book/src/config/actions.md:65 | L169 | if keys.is_empty() { |
| book/src/config/actions.md:428 | L134-L152 | /// Emits `s` as one batch: one Enter press for `\r\n`, `\n` and `\r`, one |
| book/src/config/actions.md:460 | L154-L160 | /// The key-down and key-up of `vk`, in one `SendInput`: the macro steps |
| book/src/config/actions.md:487 | L169 | if keys.is_empty() { |
| book/src/config/actions.md:492 | L128-L130 | SequenceStep::Launch { exe, args } => launch_process(exe, args), |
| book/src/config/keys.md:223 | L162-L180 | /// Press a chord: modifiers go down first, payload key(s) tap, modifiers |
| book/src/config/keys.md:229 | L169 | if keys.is_empty() { |
| book/src/config/keys.md:229 | L157 | let strokes = [Stroke::key_down(vk), Stroke::key_up(vk)]; |
| book/src/config/known-issues.md:74 | L169 | if keys.is_empty() { |
| book/src/config/known-issues.md:74 | L157 | let strokes = [Stroke::key_down(vk), Stroke::key_up(vk)]; |
| book/src/glossary.md:405 | L162-L180 | /// Press a chord: modifiers go down first, payload key(s) tap, modifiers |

**src/engine/modifiers.rs** - 3 links

| Page:line | Range | First cited line |
|---|---|---|
| book/src/architecture.md:239 | L13-L28 | /// The modifier codes the engine keeps flags for: both sides of Shift, Ctrl, |
| book/src/config/keys.md:194 | file link, no range | PLAIN-LINK |
| book/src/glossary.md:385 | L13-L28 | /// The modifier codes the engine keeps flags for: both sides of Shift, Ctrl, |

**src/hook/keyboard_hook_callback.rs** - 41 links

| Page:line | Range | First cited line |
|---|---|---|
| book/src/architecture.md:194 | L99-L136 | //! # Re-entry |
| book/src/architecture.md:212 | L385-L394 | let hook = get_hook(); |
| book/src/architecture.md:223 | L303-L371 | /// Carries out a decision on the calling thread, outside the main state's |
| book/src/architecture.md:230 | L1-L69 | //! The hook adapter: where Win32 keyboard events meet the decision core in |
| book/src/architecture.md:230 | L373-L446 | pub(crate) unsafe extern "system" fn keyboard_hook_callback( |
| book/src/architecture.md:232 | L378-L383 | if code < 0 { |
| book/src/architecture.md:233 | L385-L388 | let hook = get_hook(); |
| book/src/architecture.md:234 | L389-L394 | if !hook.is_enabled() { |
| book/src/architecture.md:235 | L417-L417 | let ran = started.elapsed(); |
| book/src/architecture.md:235 | L396-L400 | // Our own work only: from here until the decision is carried out, not |
| book/src/architecture.md:236 | L404-L409 | let event = unsafe { &*(lparam.0 as *const KBDLLHOOKSTRUCT) }; |
| book/src/architecture.md:236 | L286-L301 | /// One of the daemon's own injected events (the sentinel): Windows applies |
| book/src/architecture.md:236 | L245-L254 | pub(super) fn decide_event( |
| book/src/architecture.md:237 | L225-L235 | /// Translates a hook message into an engine event, or `None` for anything |
| book/src/architecture.md:238 | L182-L223 | /// The engine's [`Env`], backed by the OS key state and the main thread's |
| book/src/architecture.md:238 | L237-L301 | /// Asks the engine about one hook event, on this thread's main state, and |
| book/src/architecture.md:251 | L303-L371 | /// Carries out a decision on the calling thread, outside the main state's |
| book/src/architecture.md:252 | L439-L445 | if suppress { |
| book/src/architecture.md:252 | L448-L462 | /// How long ago a key event stamped `stamp_ms` happened, at tick `now_ms` |
| book/src/architecture.md:252 | L417-L438 | let ran = started.elapsed(); |
| book/src/architecture.md:298 | L464-L492 | /// Foreground-window-change callback installed via `SetWinEventHook`. The |
| book/src/architecture.md:301 | L494-L536 | /// What a desktop switch tells the main loop (roadmap item 2.3). |
| book/src/architecture.md:354 | L161-L173 | /// Process-wide hook singleton, lazily initialised on first access. `LazyLock` |
| book/src/architecture.md:523 | L303-L371 | /// Carries out a decision on the calling thread, outside the main state's |
| book/src/architecture.md:621 | L464-L492 | /// Foreground-window-change callback installed via `SetWinEventHook`. The |
| book/src/config/actions.md:68 | L303-L371 | /// Carries out a decision on the calling thread, outside the main state's |
| book/src/config/actions.md:72 | L251-L254 | if constants::is_injected_event(extra_info) { |
| book/src/config/keys.md:178 | L404-L409 | let event = unsafe { &*(lparam.0 as *const KBDLLHOOKSTRUCT) }; |
| book/src/config/known-issues.md:41 | L404-L409 | let event = unsafe { &*(lparam.0 as *const KBDLLHOOKSTRUCT) }; |
| book/src/config/known-issues.md:42 | L404-L409 | let event = unsafe { &*(lparam.0 as *const KBDLLHOOKSTRUCT) }; |
| book/src/config/known-issues.md:64 | L303-L371 | /// Carries out a decision on the calling thread, outside the main state's |
| book/src/config/known-issues.md:127 | L385-L394 | let hook = get_hook(); |
| book/src/config/known-issues.md:158 | L417-L438 | let ran = started.elapsed(); |
| book/src/gaps.md:168 | L99-L136 | //! # Re-entry |
| book/src/glossary.md:173 | L251-L254 | if constants::is_injected_event(extra_info) { |
| book/src/glossary.md:261 | L439-L445 | if suppress { |
| book/src/glossary.md:291 | L429-L435 | // An injected event's stamp is its injector's own unless it passed 0 |
| book/src/glossary.md:305 | L404-L409 | let event = unsafe { &*(lparam.0 as *const KBDLLHOOKSTRUCT) }; |
| book/src/glossary.md:317 | L161-L173 | /// Process-wide hook singleton, lazily initialised on first access. `LazyLock` |
| book/src/glossary.md:577 | L464-L536 | /// Foreground-window-change callback installed via `SetWinEventHook`. The |
| book/src/glossary.md:593 | L225-L235 | /// Translates a hook message into an engine event, or `None` for anything |

**src/hook/main_thread.rs** - 35 links

| Page:line | Range | First cited line |
|---|---|---|
| book/src/architecture.md:128 | L1-L73 | //! The daemon's main thread (roadmap item 2.2, KS-11, KS-25, KS-33): the |
| book/src/architecture.md:190 | L277-L309 | /// What the main thread owns: the engine and its gesture timers. |
| book/src/architecture.md:193 | L8-L23 | //! The engine, the gesture timers and the foreground cache of `when:` |
| book/src/architecture.md:195 | L592-L689 | /// How another thread reaches the main thread: the IPC connection workers, |
| book/src/architecture.md:195 | L540-L560 | /// A request to the main thread. |
| book/src/architecture.md:198 | L782-L858 | /// Runs the main loop (see the module docs) until `WM_QUIT`, carrying |
| book/src/architecture.md:200 | L832-L858 | /// Step 1 of the loop: serves the requests, answers the noted input |
| book/src/architecture.md:201 | L803-L811 | // E5 (roadmap item 2.5): a stretch away from the messages that |
| book/src/architecture.md:203 | L823-L828 | // A message waits. MWMO_INPUTAVAILABLE also counts one queued |
| book/src/architecture.md:210 | L311-L335 | impl MainState { |
| book/src/architecture.md:224 | L946-L986 | /// Serves a reinstall request of the hook watchdog (roadmap item 2.4, cut |
| book/src/architecture.md:298 | L359-L366 | /// `window` took the foreground (`EVENT_SYSTEM_FOREGROUND`): the cache |
| book/src/architecture.md:301 | L874-L904 | /// Step 1 of the loop, for the input signals noted since the last drain |
| book/src/architecture.md:314 | L377-L391 | /// The drain's read of the modifiers from the OS key state (roadmap |
| book/src/architecture.md:332 | L123-L144 | /// How many times something on this thread noticed that a key event |
| book/src/architecture.md:364 | L113-L115 | thread_local! { |
| book/src/architecture.md:366 | L123-L144 | /// How many times something on this thread noticed that a key event |
| book/src/architecture.md:375 | L403-L411 | /// The main thread's gesture timers: the queue of every timer the engine |
| book/src/architecture.md:375 | L277-L284 | /// What the main thread owns: the engine and its gesture timers. |
| book/src/architecture.md:389 | L337-L345 | /// Makes `bindings` the live list and resets the engine with it, on the |
| book/src/architecture.md:457 | L470-L508 | /// Step 2 of the loop: drops the timers no entry of `engine` waits for |
| book/src/architecture.md:536 | L918-L944 | /// Carries out one request. The answer never blocks: a requester that gave |
| book/src/architecture.md:575 | L651-L659 | /// Ends the main loop: posts `WM_QUIT` to the main thread, which then |
| book/src/architecture.md:580 | L562-L584 | /// Why a request to the main thread got no answer. |
| book/src/build-and-run.md:146 | L929-L938 | Request::Reload { bindings, reply } => { |
| book/src/build-and-run.md:151 | L874-L904 | /// Step 1 of the loop, for the input signals noted since the last drain |
| book/src/build-and-run.md:152 | L946-L986 | /// Serves a reinstall request of the hook watchdog (roadmap item 2.4, cut |
| book/src/build-and-run.md:254 | L562-L584 | /// Why a request to the main thread got no answer. |
| book/src/config/known-issues.md:145 | L337-L345 | /// Makes `bindings` the live list and resets the engine with it, on the |
| book/src/config/known-issues.md:147 | L874-L904 | /// Step 1 of the loop, for the input signals noted since the last drain |
| book/src/config/known-issues.md:154 | L393-L400 | /// The keyboard hook was reinstalled (roadmap item 2.4): the engine is |
| book/src/config/known-issues.md:158 | L146-L166 | /// A keyboard callback that ends this long after its key event, or a main |
| book/src/glossary.md:277 | L337-L345 | /// Makes `bindings` the live list and resets the engine with it, on the |
| book/src/glossary.md:365 | L277-L309 | /// What the main thread owns: the engine and its gesture timers. |
| book/src/glossary.md:381 | L782-L858 | /// Runs the main loop (see the module docs) until `WM_QUIT`, carrying |

**src/hook/watchdog/mod.rs** - 11 links

| Page:line | Range | First cited line |
|---|---|---|
| book/src/architecture.md:178 | L1-L63 | //! The hook watchdog (roadmap item 2.4, KS-08): it finds a keyboard hook |
| book/src/architecture.md:178 | L281-L286 | // Raw key events that no callback explains may have changed what |
| book/src/architecture.md:178 | L476-L499 | fn spawn<R: RequestReinstall>( |
| book/src/build-and-run.md:153 | L260-L265 | if raw_keys > 0 && context.health.hook_installed() { |
| book/src/build-and-run.md:158 | L695-L703 | // Once per run, in every build: the release daemon's evidence that the |
| book/src/config/known-issues.md:149 | L43-L47 | //! That is the worst order. Whether a key's raw input reaches this thread |
| book/src/config/known-issues.md:151 | L4-L8 | //! Windows calls a low-level keyboard hook by sending a message to the |
| book/src/config/known-issues.md:152 | L309-L338 | /// Sends `request` if keyboard input is on this desktop, where the hook |
| book/src/config/known-issues.md:155 | L49-L54 | //! # Raw input in this process |
| book/src/glossary.md:269 | L1-L63 | //! The hook watchdog (roadmap item 2.4, KS-08): it finds a keyboard hook |
| book/src/glossary.md:419 | L49-L63 | //! # Raw input in this process |

**src/logging/counters.rs** - 3 links

| Page:line | Range | First cited line |
|---|---|---|
| book/src/architecture.md:370 | L173-L195 | /// One count per [`Counter`], and the longest keyboard callback. |
| book/src/config/errors.md:272 | file link, no range | PLAIN-LINK |
| book/src/glossary.md:135 | L1-L86 | //! Counts of the diagnostics that must not be logged where they happen. |

**src/logging/mod.rs** - 5 links

| Page:line | Range | First cited line |
|---|---|---|
| book/src/architecture.md:29 | L1-L19 | //! Diagnostics through the `log` facade, with an in-house sink (roadmap |
| book/src/architecture.md:101 | L106-L131 | /// Installs the logger, at level [`MAX_LEVEL`], and starts the `log-writer` |
| book/src/architecture.md:369 | L51-L59 | struct DaemonLogger { |
| book/src/build-and-run.md:166 | file link, no range | PLAIN-LINK |
| book/src/glossary.md:347 | L1-L19 | //! Diagnostics through the `log` facade, with an in-house sink (roadmap |

**src/platform/input.rs** - 6 links

| Page:line | Range | First cited line |
|---|---|---|
| book/src/config/actions.md:469 | L370-L388 | /// The strokes of a combo of `keys`, in the order it sends them: the |
| book/src/config/actions.md:485 | L370-L388 | /// The strokes of a combo of `keys`, in the order it sends them: the |
| book/src/config/keys.md:219 | L158-L198 | /// The `INPUT` record of `stroke`: the only place in `src` that writes a |
| book/src/config/keys.md:223 | L351-L368 | /// Whether `vk` is a Shift, Ctrl, Alt or Win code, generic or sided: what a |
| book/src/config/known-issues.md:79 | L370-L388 | /// The strokes of a combo of `keys`, in the order it sends them: the |
| book/src/glossary.md:321 | L300-L333 | /// The strokes of `text`, in the order of the text: one Enter press for |

**src/platform/mod.rs** - 1 links

| Page:line | Range | First cited line |
|---|---|---|
| book/src/architecture.md:30 | L17-L24 | pub mod clipboard; |

**src/system/system_function.rs** - 2 links

| Page:line | Range | First cited line |
|---|---|---|
| book/src/architecture.md:511 | L84-L119 | fn lock_workstation() { |
| book/src/config/actions.md:25 | L18-L25 | pub enum SystemFunction { |

