
### P run 6

| Row | What | n | mean us | p50 us | p99 us | max us |
|---|---|---|---|---|---|---|
| R1 | Engine::on_key, typing script | 50000 | 0.048 | 0.000 | 0.100 | 15.500 |
| R2 | Engine::on_key, Tap/Hold and Hold presses | 10000 | 0.088 | 0.100 | 0.200 | 12.300 |
| R3 | Engine::on_timer, armed Holds | 10000 | 0.066 | 0.100 | 0.100 | 22.800 |
| R4 | keyboard_hook_callback, F13 DoNothing + A unbound | 10000 | 0.273 | 0.200 | 0.600 | 18.200 |
| R5 | keyboard_hook_callback, F13 Hold(50) key-down | 200 | 0.251 | 0.200 | 0.400 | 6.800 |
| R6/5 | Hold(5) lateness | 10 | 329.620 | 291.300 | 536.700 | 536.700 |
| R6/20 | Hold(20) lateness | 10 | 379.070 | 349.900 | 723.500 | 723.500 |
| R6/50 | Hold(50) lateness | 10 | 534.610 | 518.900 | 845.900 | 845.900 |
| R6/200 | Hold(200) lateness | 10 | 345.200 | 360.700 | 548.900 | 548.900 |
| R7 | SendMessageTimeoutW(WM_NULL) round trip to the loop | 1000 | 11.960 | 10.800 | 34.100 | 83.000 |
| R9 | keyboard_hook_callback, F13 key-down, when: AppEquals (no match) | 2000 | 0.150 | 0.100 | 0.200 | 6.800 |
| R10 | keyboard_hook_callback, F13 key-down, when: TitleContains (no match) | 2000 | 0.332 | 0.300 | 0.500 | 8.600 |
| R11 | keyboard_hook_callback, key-up of a swallowed F13 | 2000 | 0.609 | 0.600 | 0.700 | 4.900 |
| R12 | keyboard_hook_callback, unbound A down and up | 2000 | 0.143 | 0.100 | 0.200 | 3.400 |
| R12m | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl down | 2000 | 0.583 | 0.600 | 0.600 | 0.800 |
| R12m2 | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl and LShift down | 2000 | 1.022 | 1.000 | 1.100 | 6.400 |
| R13 | SendMessageTimeoutW(WM_NULL) round trip to the loop with the control window | 1000 | 12.809 | 11.400 | 36.500 | 154.500 |
| R14 | keyboard_hook_callback, unbound A down and up every 1 ms, hook watchdog ticking | 2000 | 0.755 | 0.500 | 3.600 | 5.400 |
| R14c | R14 with no watchdog: same pacing, same post to a queue nobody reads | 2000 | 0.287 | 0.200 | 2.000 | 6.200 |
| R15 | post + peek + dispatch of one message whose procedure reads raw input (rejected design) | 2000 | 2.765 | 2.400 | 6.700 | 74.800 |
| R16 | keyboard_hook_callback, A key-down that wakes the idle hook watchdog | 1000 | 1.414 | 1.300 | 4.100 | 6.000 |
| R17t | GetTickCount, per call (mean of 1000 per sample) | 2000 | 0.001 | 0.001 | 0.001 | 0.005 |
| R17a | GetAsyncKeyState(VK_F13), per call (mean of 1000 per sample) | 2000 | 0.517 | 0.415 | 1.395 | 2.170 |
| R18 | the main thread's read of the modifiers between key events (MainState::resync_if_due) | 2000 | 4.863 | 3.400 | 56.400 | 178.800 |
| R19 | keyboard_hook_callback, unbound A down and up, 50 bindings | 2000 | 0.244 | 0.300 | 0.400 | 5.200 |
| R19 (key-down samples) | keyboard_hook_callback, unbound A down and up, 50 bindings | 1000 | 0.343 | 0.300 | 0.400 | 5.200 |
| R19b | keyboard_hook_callback, F5 key-down whose binding wins, 50 bindings | 2000 | 0.490 | 0.400 | 2.700 | 7.200 |
| R19c | keyboard_hook_callback, F9 key-down of a pending chord, 50 bindings | 2000 | 0.368 | 0.400 | 0.500 | 2.600 |
| R19w | keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions | 2000 | 0.239 | 0.200 | 0.400 | 0.800 |
| R19w (key-down samples) | keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions | 1000 | 0.337 | 0.300 | 0.400 | 0.800 |
| R19e | Engine::on_key, typing script, 50 bindings (mean of 1000 events per sample) | 2000 | 0.120 | 0.118 | 0.161 | 0.290 |
| R20 | Engine::on_key, sequence start and completion (mean of 1000 events per sample) | 2000 | 0.069 | 0.068 | 0.102 | 0.234 |
| R17c | GetClassWord(GCW_ATOM) of the foreground window, per call (mean of 1000 per sample) | 2000 | 0.009 | 0.009 | 0.016 | 0.175 |
| R17g | focus_window_of(the foreground window): GetWindowThreadProcessId + GetGUIThreadInfo, per call (mean of 1000 per sample) | 2000 | 0.339 | 0.295 | 0.917 | 1.727 |
| R17f | GetForegroundWindow, per call (mean of 1000 per sample) | 2000 | 0.002 | 0.002 | 0.002 | 0.042 |
| R17p | PostMessageW to the bench's own message-only window, drained outside the timing | 2000 | 1.268 | 1.000 | 2.000 | 82.200 |
| R27 | keyboard_hook_callback, F13 key-down bound to Text, queued for a recording executor | 2000 | 3.112 | 2.400 | 21.200 | 117.700 |
| R27l | R27 with Launch(exe: "no-such.exe"), its twin | 2000 | 2.988 | 2.600 | 16.500 | 58.800 |
| R28 | keyboard_hook_callback, F13 key-down bound to Paste, queued for a recording executor that drops it behind a waiting Paste (fake clipboard and desk) | 2000 | 4.021 | 2.400 | 34.600 | 220.300 |
| R21v | MapVirtualKeyW(VK_LEFT, MAPVK_VK_TO_VSC_EX), per call (mean of 1000 per sample) | 2000 | 0.310 | 0.281 | 0.809 | 2.380 |
| R22 | carry_out of Decision { mask: true, fire: [PressKey(VK_LEFT)] }, drained outside the timing | 2000 | 0.058 | 0.100 | 0.300 | 2.800 |
