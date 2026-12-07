
### P run 4

| Row | What | n | mean us | p50 us | p99 us | max us |
|---|---|---|---|---|---|---|
| R1 | Engine::on_key, typing script | 50000 | 0.047 | 0.000 | 0.100 | 13.900 |
| R2 | Engine::on_key, Tap/Hold and Hold presses | 10000 | 0.085 | 0.100 | 0.200 | 8.400 |
| R3 | Engine::on_timer, armed Holds | 10000 | 0.062 | 0.100 | 0.100 | 22.000 |
| R4 | keyboard_hook_callback, F13 DoNothing + A unbound | 10000 | 0.263 | 0.200 | 0.600 | 9.400 |
| R5 | keyboard_hook_callback, F13 Hold(50) key-down | 200 | 0.227 | 0.200 | 0.300 | 3.200 |
| R6/5 | Hold(5) lateness | 10 | 164.440 | 122.600 | 349.200 | 349.200 |
| R6/20 | Hold(20) lateness | 10 | 240.460 | 186.400 | 688.000 | 688.000 |
| R6/50 | Hold(50) lateness | 10 | 240.190 | 207.500 | 420.500 | 420.500 |
| R6/200 | Hold(200) lateness | 10 | 359.510 | 343.200 | 554.900 | 554.900 |
| R7 | SendMessageTimeoutW(WM_NULL) round trip to the loop | 1000 | 9.205 | 9.000 | 15.000 | 120.300 |
| R9 | keyboard_hook_callback, F13 key-down, when: AppEquals (no match) | 2000 | 0.150 | 0.100 | 0.200 | 5.700 |
| R10 | keyboard_hook_callback, F13 key-down, when: TitleContains (no match) | 2000 | 0.310 | 0.300 | 0.400 | 6.400 |
| R11 | keyboard_hook_callback, key-up of a swallowed F13 | 2000 | 0.593 | 0.600 | 0.600 | 6.000 |
| R12 | keyboard_hook_callback, unbound A down and up | 2000 | 0.142 | 0.100 | 0.200 | 1.300 |
| R12m | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl down | 2000 | 0.581 | 0.600 | 0.600 | 0.800 |
| R12m2 | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl and LShift down | 2000 | 1.019 | 1.000 | 1.100 | 2.400 |
| R13 | SendMessageTimeoutW(WM_NULL) round trip to the loop with the control window | 1000 | 8.986 | 7.900 | 23.000 | 49.000 |
| R14 | keyboard_hook_callback, unbound A down and up every 1 ms, hook watchdog ticking | 2000 | 0.207 | 0.200 | 1.100 | 6.800 |
| R14c | R14 with no watchdog: same pacing, same post to a queue nobody reads | 2000 | 0.213 | 0.200 | 1.000 | 6.500 |
| R15 | post + peek + dispatch of one message whose procedure reads raw input (rejected design) | 2000 | 2.562 | 2.500 | 2.800 | 116.300 |
| R16 | keyboard_hook_callback, A key-down that wakes the idle hook watchdog | 1000 | 1.502 | 1.400 | 5.300 | 8.600 |
| R17t | GetTickCount, per call (mean of 1000 per sample) | 2000 | 0.001 | 0.001 | 0.002 | 0.013 |
| R17a | GetAsyncKeyState(VK_F13), per call (mean of 1000 per sample) | 2000 | 0.436 | 0.414 | 0.814 | 1.047 |
| R18 | the main thread's read of the modifiers between key events (MainState::resync_if_due) | 2000 | 5.137 | 4.400 | 27.200 | 240.800 |
| R19 | keyboard_hook_callback, unbound A down and up, 50 bindings | 2000 | 0.238 | 0.300 | 0.400 | 5.400 |
| R19 (key-down samples) | keyboard_hook_callback, unbound A down and up, 50 bindings | 1000 | 0.338 | 0.300 | 0.400 | 5.400 |
| R19b | keyboard_hook_callback, F5 key-down whose binding wins, 50 bindings | 2000 | 0.699 | 0.700 | 1.000 | 13.300 |
| R19c | keyboard_hook_callback, F9 key-down of a pending chord, 50 bindings | 2000 | 0.601 | 0.600 | 0.700 | 7.700 |
| R19w | keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions | 2000 | 0.359 | 0.300 | 0.600 | 1.400 |
| R19w (key-down samples) | keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions | 1000 | 0.559 | 0.600 | 0.600 | 1.400 |
| R19e | Engine::on_key, typing script, 50 bindings (mean of 1000 events per sample) | 2000 | 0.215 | 0.222 | 0.239 | 0.260 |
| R20 | Engine::on_key, sequence start and completion (mean of 1000 events per sample) | 2000 | 0.101 | 0.076 | 0.150 | 0.163 |
| R17c | GetClassWord(GCW_ATOM) of the foreground window, per call (mean of 1000 per sample) | 2000 | 0.008 | 0.008 | 0.009 | 0.025 |
| R17g | focus_window_of(the foreground window): GetWindowThreadProcessId + GetGUIThreadInfo, per call (mean of 1000 per sample) | 2000 | 0.305 | 0.292 | 0.600 | 0.914 |
| R17f | GetForegroundWindow, per call (mean of 1000 per sample) | 2000 | 0.002 | 0.002 | 0.003 | 0.009 |
| R17p | PostMessageW to the bench's own message-only window, drained outside the timing | 2000 | 0.936 | 0.900 | 1.000 | 7.600 |
| R27 | keyboard_hook_callback, F13 key-down bound to Text, queued for a recording executor | 2000 | 3.310 | 2.900 | 8.000 | 42.400 |
| R27l | R27 with Launch(exe: "no-such.exe"), its twin | 2000 | 2.939 | 2.800 | 5.000 | 29.700 |
| R28 | keyboard_hook_callback, F13 key-down bound to Paste, queued for a recording executor that drops it behind a waiting Paste (fake clipboard and desk) | 2000 | 2.309 | 2.100 | 4.700 | 64.700 |
| R21v | MapVirtualKeyW(VK_LEFT, MAPVK_VK_TO_VSC_EX), per call (mean of 1000 per sample) | 2000 | 0.286 | 0.276 | 0.479 | 0.921 |
| R22 | carry_out of Decision { mask: true, fire: [PressKey(VK_LEFT)] }, drained outside the timing | 2000 | 0.052 | 0.100 | 0.100 | 0.900 |
