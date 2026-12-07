
### H run 2

| Row | What | n | mean us | p50 us | p99 us | max us |
|---|---|---|---|---|---|---|
| R1 | Engine::on_key, typing script | 50000 | 0.047 | 0.000 | 0.100 | 38.600 |
| R2 | Engine::on_key, Tap/Hold and Hold presses | 10000 | 0.086 | 0.100 | 0.200 | 8.300 |
| R3 | Engine::on_timer, armed Holds | 10000 | 0.061 | 0.100 | 0.100 | 17.600 |
| R4 | keyboard_hook_callback, F13 DoNothing + A unbound | 10000 | 0.305 | 0.200 | 0.700 | 64.000 |
| R5 | keyboard_hook_callback, F13 Hold(50) key-down | 200 | 0.232 | 0.200 | 0.400 | 5.400 |
| R6/5 | Hold(5) lateness | 10 | 258.240 | 141.200 | 568.000 | 568.000 |
| R6/20 | Hold(20) lateness | 10 | 283.250 | 244.500 | 570.700 | 570.700 |
| R6/50 | Hold(50) lateness | 10 | 355.010 | 347.800 | 543.000 | 543.000 |
| R6/200 | Hold(200) lateness | 10 | 364.540 | 261.800 | 723.500 | 723.500 |
| R7 | SendMessageTimeoutW(WM_NULL) round trip to the loop | 1000 | 11.793 | 9.700 | 67.000 | 288.800 |
| R9 | keyboard_hook_callback, F13 key-down, when: AppEquals (no match) | 2000 | 0.204 | 0.200 | 0.300 | 9.300 |
| R10 | keyboard_hook_callback, F13 key-down, when: TitleContains (no match) | 2000 | 0.292 | 0.300 | 0.400 | 8.900 |
| R11 | keyboard_hook_callback, key-up of a swallowed F13 | 2000 | 0.601 | 0.600 | 0.600 | 19.000 |
| R12 | keyboard_hook_callback, unbound A down and up | 2000 | 0.143 | 0.100 | 0.200 | 0.400 |
| R12m | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl down | 2000 | 0.567 | 0.600 | 0.600 | 6.500 |
| R12m2 | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl and LShift down | 2000 | 1.765 | 1.000 | 26.600 | 92.300 |
| R13 | SendMessageTimeoutW(WM_NULL) round trip to the loop with the control window | 1000 | 11.738 | 7.500 | 79.200 | 350.200 |
| R14 | keyboard_hook_callback, unbound A down and up every 1 ms, hook watchdog ticking | 2000 | 0.280 | 0.200 | 2.100 | 6.700 |
| R14c | R14 with no watchdog: same pacing, same post to a queue nobody reads | 2000 | 0.273 | 0.200 | 2.100 | 4.100 |
| R15 | post + peek + dispatch of one message whose procedure reads raw input (rejected design) | 2000 | 2.781 | 2.400 | 5.900 | 217.200 |
| R16 | keyboard_hook_callback, A key-down that wakes the idle hook watchdog | 1000 | 1.462 | 1.300 | 4.600 | 6.300 |
| R17t | GetTickCount, per call (mean of 1000 per sample) | 2000 | 0.001 | 0.001 | 0.001 | 0.013 |
| R17a | GetAsyncKeyState(VK_F13), per call (mean of 1000 per sample) | 2000 | 0.458 | 0.398 | 1.122 | 2.168 |
| R18 | the main thread's read of the modifiers between key events (MainState::resync_if_due) | 2000 | 3.703 | 3.300 | 3.900 | 278.800 |
| R19 | keyboard_hook_callback, unbound A down and up, 50 bindings | 2000 | 0.227 | 0.300 | 0.400 | 5.800 |
| R19 (key-down samples) | keyboard_hook_callback, unbound A down and up, 50 bindings | 1000 | 0.319 | 0.300 | 0.400 | 5.800 |
| R19b | keyboard_hook_callback, F5 key-down whose binding wins, 50 bindings | 2000 | 0.395 | 0.400 | 0.800 | 6.200 |
| R19c | keyboard_hook_callback, F9 key-down of a pending chord, 50 bindings | 2000 | 0.335 | 0.300 | 0.400 | 0.700 |
| R19w | keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions | 2000 | 0.222 | 0.200 | 0.400 | 0.700 |
| R19w (key-down samples) | keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions | 1000 | 0.313 | 0.300 | 0.400 | 0.700 |
| R19e | Engine::on_key, typing script, 50 bindings (mean of 1000 events per sample) | 2000 | 0.112 | 0.111 | 0.131 | 0.217 |
| R20 | Engine::on_key, sequence start and completion (mean of 1000 events per sample) | 2000 | 0.070 | 0.070 | 0.073 | 0.119 |
| R17c | GetClassWord(GCW_ATOM) of the foreground window, per call (mean of 1000 per sample) | 2000 | 0.008 | 0.008 | 0.011 | 0.012 |
| R17g | focus_window_of(the foreground window): GetWindowThreadProcessId + GetGUIThreadInfo, per call (mean of 1000 per sample) | 2000 | 0.296 | 0.280 | 0.653 | 0.973 |
| R17f | GetForegroundWindow, per call (mean of 1000 per sample) | 2000 | 0.002 | 0.002 | 0.004 | 0.049 |
| R17p | PostMessageW to the bench's own message-only window, drained outside the timing | 2000 | 1.005 | 0.900 | 1.100 | 49.600 |
| R27 | keyboard_hook_callback, F13 key-down bound to Text, queued for a recording executor | 2000 | 2.682 | 2.100 | 15.900 | 123.200 |
| R27l | R27 with Launch(exe: "no-such.exe"), its twin | 2000 | 2.935 | 2.400 | 16.200 | 42.700 |
| R28 | keyboard_hook_callback, F13 key-down bound to Paste, queued for a recording executor that drops it behind a waiting Paste (fake clipboard and desk) | 2000 | 2.770 | 2.200 | 21.200 | 81.600 |
| R21 | the build of the masked PressKey(VK_LEFT) batch through input::build_records, no SendInput | 2000 | 0.026 | 0.000 | 0.100 | 0.300 |
| R21v | MapVirtualKeyW(VK_LEFT, MAPVK_VK_TO_VSC_EX), per call (mean of 1000 per sample) | 2000 | 0.283 | 0.267 | 0.564 | 1.428 |
| R22 | carry_out of Decision { mask: true, fire: [PressKey(VK_LEFT)] }, drained outside the timing | 2000 | 0.041 | 0.000 | 0.100 | 1.800 |
