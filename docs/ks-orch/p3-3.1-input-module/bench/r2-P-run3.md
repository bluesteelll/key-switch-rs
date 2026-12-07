
### P run 3

| Row | What | n | mean us | p50 us | p99 us | max us |
|---|---|---|---|---|---|---|
| R1 | Engine::on_key, typing script | 50000 | 0.047 | 0.000 | 0.100 | 13.900 |
| R2 | Engine::on_key, Tap/Hold and Hold presses | 10000 | 0.089 | 0.100 | 0.200 | 8.100 |
| R3 | Engine::on_timer, armed Holds | 10000 | 0.061 | 0.100 | 0.100 | 19.100 |
| R4 | keyboard_hook_callback, F13 DoNothing + A unbound | 10000 | 0.265 | 0.200 | 0.600 | 9.500 |
| R5 | keyboard_hook_callback, F13 Hold(50) key-down | 200 | 0.233 | 0.200 | 0.300 | 4.300 |
| R6/5 | Hold(5) lateness | 10 | 301.890 | 244.100 | 907.500 | 907.500 |
| R6/20 | Hold(20) lateness | 10 | 316.880 | 181.500 | 633.200 | 633.200 |
| R6/50 | Hold(50) lateness | 10 | 350.980 | 346.500 | 623.100 | 623.100 |
| R6/200 | Hold(200) lateness | 10 | 278.870 | 253.500 | 472.600 | 472.600 |
| R7 | SendMessageTimeoutW(WM_NULL) round trip to the loop | 1000 | 9.423 | 8.400 | 22.300 | 120.800 |
| R9 | keyboard_hook_callback, F13 key-down, when: AppEquals (no match) | 2000 | 0.150 | 0.100 | 0.200 | 6.400 |
| R10 | keyboard_hook_callback, F13 key-down, when: TitleContains (no match) | 2000 | 0.310 | 0.300 | 0.400 | 29.500 |
| R11 | keyboard_hook_callback, key-up of a swallowed F13 | 2000 | 0.593 | 0.600 | 0.600 | 14.700 |
| R12 | keyboard_hook_callback, unbound A down and up | 2000 | 0.138 | 0.100 | 0.200 | 2.800 |
| R12m | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl down | 2000 | 0.561 | 0.600 | 0.600 | 4.600 |
| R12m2 | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl and LShift down | 2000 | 0.972 | 1.000 | 1.000 | 3.600 |
| R13 | SendMessageTimeoutW(WM_NULL) round trip to the loop with the control window | 1000 | 10.376 | 9.600 | 24.600 | 72.800 |
| R14 | keyboard_hook_callback, unbound A down and up every 1 ms, hook watchdog ticking | 2000 | 0.221 | 0.200 | 1.100 | 7.000 |
| R14c | R14 with no watchdog: same pacing, same post to a queue nobody reads | 2000 | 0.233 | 0.200 | 1.300 | 6.500 |
| R15 | post + peek + dispatch of one message whose procedure reads raw input (rejected design) | 2000 | 2.454 | 2.400 | 2.500 | 10.400 |
| R16 | keyboard_hook_callback, A key-down that wakes the idle hook watchdog | 1000 | 1.459 | 1.400 | 5.300 | 5.700 |
| R17t | GetTickCount, per call (mean of 1000 per sample) | 2000 | 0.001 | 0.001 | 0.002 | 0.010 |
| R17a | GetAsyncKeyState(VK_F13), per call (mean of 1000 per sample) | 2000 | 0.443 | 0.411 | 0.848 | 2.142 |
| R18 | the main thread's read of the modifiers between key events (MainState::resync_if_due) | 2000 | 4.600 | 4.500 | 5.500 | 74.200 |
| R19 | keyboard_hook_callback, unbound A down and up, 50 bindings | 2000 | 0.354 | 0.400 | 0.600 | 5.200 |
| R19 (key-down samples) | keyboard_hook_callback, unbound A down and up, 50 bindings | 1000 | 0.546 | 0.500 | 0.600 | 5.200 |
| R19b | keyboard_hook_callback, F5 key-down whose binding wins, 50 bindings | 2000 | 0.433 | 0.400 | 0.600 | 3.400 |
| R19c | keyboard_hook_callback, F9 key-down of a pending chord, 50 bindings | 2000 | 0.357 | 0.400 | 0.400 | 0.700 |
| R19w | keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions | 2000 | 0.253 | 0.300 | 0.600 | 4.100 |
| R19w (key-down samples) | keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions | 1000 | 0.360 | 0.300 | 0.700 | 0.900 |
| R19e | Engine::on_key, typing script, 50 bindings (mean of 1000 events per sample) | 2000 | 0.119 | 0.116 | 0.203 | 0.229 |
| R20 | Engine::on_key, sequence start and completion (mean of 1000 events per sample) | 2000 | 0.075 | 0.074 | 0.125 | 0.158 |
| R17c | GetClassWord(GCW_ATOM) of the foreground window, per call (mean of 1000 per sample) | 2000 | 0.008 | 0.008 | 0.010 | 0.017 |
| R17g | focus_window_of(the foreground window): GetWindowThreadProcessId + GetGUIThreadInfo, per call (mean of 1000 per sample) | 2000 | 0.302 | 0.291 | 0.554 | 1.500 |
| R17f | GetForegroundWindow, per call (mean of 1000 per sample) | 2000 | 0.002 | 0.002 | 0.003 | 0.025 |
| R17p | PostMessageW to the bench's own message-only window, drained outside the timing | 2000 | 0.968 | 1.000 | 1.000 | 4.800 |
| R27 | keyboard_hook_callback, F13 key-down bound to Text, queued for a recording executor | 2000 | 2.936 | 2.700 | 7.200 | 30.900 |
| R27l | R27 with Launch(exe: "no-such.exe"), its twin | 2000 | 2.840 | 2.700 | 3.500 | 71.200 |
| R28 | keyboard_hook_callback, F13 key-down bound to Paste, queued for a recording executor that drops it behind a waiting Paste (fake clipboard and desk) | 2000 | 2.339 | 2.100 | 6.600 | 88.800 |
| R21v | MapVirtualKeyW(VK_LEFT, MAPVK_VK_TO_VSC_EX), per call (mean of 1000 per sample) | 2000 | 0.289 | 0.276 | 0.605 | 1.619 |
| R22 | carry_out of Decision { mask: true, fire: [PressKey(VK_LEFT)] }, drained outside the timing | 2000 | 0.054 | 0.100 | 0.100 | 1.100 |
