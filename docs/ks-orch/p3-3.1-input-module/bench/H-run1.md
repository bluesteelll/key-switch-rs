
### H run 1

| Row | What | n | mean us | p50 us | p99 us | max us |
|---|---|---|---|---|---|---|
| R1 | Engine::on_key, typing script | 50000 | 0.048 | 0.000 | 0.100 | 17.700 |
| R2 | Engine::on_key, Tap/Hold and Hold presses | 10000 | 0.087 | 0.100 | 0.200 | 9.100 |
| R3 | Engine::on_timer, armed Holds | 10000 | 0.063 | 0.100 | 0.100 | 28.200 |
| R4 | keyboard_hook_callback, F13 DoNothing + A unbound | 10000 | 0.292 | 0.200 | 0.600 | 28.000 |
| R5 | keyboard_hook_callback, F13 Hold(50) key-down | 200 | 0.242 | 0.200 | 0.500 | 6.500 |
| R6/5 | Hold(5) lateness | 10 | 351.390 | 352.200 | 578.400 | 578.400 |
| R6/20 | Hold(20) lateness | 10 | 391.780 | 488.800 | 582.900 | 582.900 |
| R6/50 | Hold(50) lateness | 10 | 334.010 | 338.400 | 564.500 | 564.500 |
| R6/200 | Hold(200) lateness | 10 | 376.840 | 375.300 | 542.300 | 542.300 |
| R7 | SendMessageTimeoutW(WM_NULL) round trip to the loop | 1000 | 10.648 | 9.600 | 34.500 | 118.100 |
| R9 | keyboard_hook_callback, F13 key-down, when: AppEquals (no match) | 2000 | 0.148 | 0.100 | 0.200 | 7.700 |
| R10 | keyboard_hook_callback, F13 key-down, when: TitleContains (no match) | 2000 | 0.282 | 0.300 | 0.300 | 8.000 |
| R11 | keyboard_hook_callback, key-up of a swallowed F13 | 2000 | 0.572 | 0.600 | 0.600 | 3.300 |
| R12 | keyboard_hook_callback, unbound A down and up | 2000 | 0.138 | 0.100 | 0.200 | 0.500 |
| R12m | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl down | 2000 | 0.551 | 0.500 | 0.600 | 6.300 |
| R12m2 | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl and LShift down | 2000 | 1.025 | 1.000 | 1.000 | 57.500 |
| R13 | SendMessageTimeoutW(WM_NULL) round trip to the loop with the control window | 1000 | 12.273 | 11.000 | 45.800 | 378.100 |
| R14 | keyboard_hook_callback, unbound A down and up every 1 ms, hook watchdog ticking | 2000 | 0.233 | 0.200 | 1.800 | 6.500 |
| R14c | R14 with no watchdog: same pacing, same post to a queue nobody reads | 2000 | 0.235 | 0.200 | 1.800 | 4.100 |
| R15 | post + peek + dispatch of one message whose procedure reads raw input (rejected design) | 2000 | 2.777 | 2.400 | 4.800 | 325.100 |
| R16 | keyboard_hook_callback, A key-down that wakes the idle hook watchdog | 1000 | 1.564 | 1.300 | 5.000 | 9.200 |
| R17t | GetTickCount, per call (mean of 1000 per sample) | 2000 | 0.001 | 0.001 | 0.001 | 0.004 |
| R17a | GetAsyncKeyState(VK_F13), per call (mean of 1000 per sample) | 2000 | 0.415 | 0.394 | 0.820 | 1.262 |
| R18 | the main thread's read of the modifiers between key events (MainState::resync_if_due) | 2000 | 3.468 | 3.300 | 5.600 | 181.300 |
| R19 | keyboard_hook_callback, unbound A down and up, 50 bindings | 2000 | 0.231 | 0.300 | 0.400 | 6.100 |
| R19 (key-down samples) | keyboard_hook_callback, unbound A down and up, 50 bindings | 1000 | 0.327 | 0.300 | 0.400 | 6.100 |
| R19b | keyboard_hook_callback, F5 key-down whose binding wins, 50 bindings | 2000 | 0.389 | 0.400 | 0.600 | 3.800 |
| R19c | keyboard_hook_callback, F9 key-down of a pending chord, 50 bindings | 2000 | 0.342 | 0.300 | 0.400 | 2.100 |
| R19w | keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions | 2000 | 0.225 | 0.300 | 0.400 | 1.700 |
| R19w (key-down samples) | keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions | 1000 | 0.313 | 0.300 | 0.400 | 0.800 |
| R19e | Engine::on_key, typing script, 50 bindings (mean of 1000 events per sample) | 2000 | 0.116 | 0.114 | 0.169 | 0.297 |
| R20 | Engine::on_key, sequence start and completion (mean of 1000 events per sample) | 2000 | 0.070 | 0.069 | 0.087 | 0.230 |
| R17c | GetClassWord(GCW_ATOM) of the foreground window, per call (mean of 1000 per sample) | 2000 | 0.008 | 0.008 | 0.011 | 0.042 |
| R17g | focus_window_of(the foreground window): GetWindowThreadProcessId + GetGUIThreadInfo, per call (mean of 1000 per sample) | 2000 | 0.308 | 0.283 | 0.839 | 1.710 |
| R17f | GetForegroundWindow, per call (mean of 1000 per sample) | 2000 | 0.002 | 0.002 | 0.002 | 0.015 |
| R17p | PostMessageW to the bench's own message-only window, drained outside the timing | 2000 | 1.041 | 0.900 | 1.500 | 47.100 |
| R27 | keyboard_hook_callback, F13 key-down bound to Text, queued for a recording executor | 2000 | 2.424 | 2.100 | 9.700 | 31.600 |
| R27l | R27 with Launch(exe: "no-such.exe"), its twin | 2000 | 3.127 | 2.200 | 18.500 | 106.700 |
| R28 | keyboard_hook_callback, F13 key-down bound to Paste, queued for a recording executor that drops it behind a waiting Paste (fake clipboard and desk) | 2000 | 2.827 | 2.300 | 23.600 | 107.600 |
| R21 | the build of the masked PressKey(VK_LEFT) batch through input::build_records, no SendInput | 2000 | 0.026 | 0.000 | 0.100 | 0.300 |
| R21v | MapVirtualKeyW(VK_LEFT, MAPVK_VK_TO_VSC_EX), per call (mean of 1000 per sample) | 2000 | 0.288 | 0.271 | 0.664 | 1.134 |
| R22 | carry_out of Decision { mask: true, fire: [PressKey(VK_LEFT)] }, drained outside the timing | 2000 | 0.041 | 0.000 | 0.100 | 1.600 |
