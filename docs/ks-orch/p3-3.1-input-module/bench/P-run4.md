
### P run 4

| Row | What | n | mean us | p50 us | p99 us | max us |
|---|---|---|---|---|---|---|
| R1 | Engine::on_key, typing script | 50000 | 0.072 | 0.100 | 0.300 | 17.100 |
| R2 | Engine::on_key, Tap/Hold and Hold presses | 10000 | 0.152 | 0.200 | 0.300 | 12.300 |
| R3 | Engine::on_timer, armed Holds | 10000 | 0.072 | 0.100 | 0.100 | 28.500 |
| R4 | keyboard_hook_callback, F13 DoNothing + A unbound | 10000 | 0.295 | 0.200 | 0.700 | 14.900 |
| R5 | keyboard_hook_callback, F13 Hold(50) key-down | 200 | 0.255 | 0.200 | 0.300 | 6.800 |
| R6/5 | Hold(5) lateness | 10 | 347.190 | 380.100 | 513.500 | 513.500 |
| R6/20 | Hold(20) lateness | 10 | 283.670 | 265.100 | 542.500 | 542.500 |
| R6/50 | Hold(50) lateness | 10 | 356.840 | 345.200 | 552.900 | 552.900 |
| R6/200 | Hold(200) lateness | 10 | 248.490 | 191.400 | 461.800 | 461.800 |
| R7 | SendMessageTimeoutW(WM_NULL) round trip to the loop | 1000 | 16.962 | 9.900 | 156.500 | 280.800 |
| R9 | keyboard_hook_callback, F13 key-down, when: AppEquals (no match) | 2000 | 0.148 | 0.100 | 0.200 | 6.700 |
| R10 | keyboard_hook_callback, F13 key-down, when: TitleContains (no match) | 2000 | 0.295 | 0.300 | 0.400 | 9.100 |
| R11 | keyboard_hook_callback, key-up of a swallowed F13 | 2000 | 1.507 | 0.600 | 17.300 | 36.600 |
| R12 | keyboard_hook_callback, unbound A down and up | 2000 | 0.140 | 0.100 | 0.200 | 2.900 |
| R12m | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl down | 2000 | 2.423 | 0.600 | 25.500 | 56.600 |
| R12m2 | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl and LShift down | 2000 | 2.441 | 1.000 | 36.600 | 65.400 |
| R13 | SendMessageTimeoutW(WM_NULL) round trip to the loop with the control window | 1000 | 18.999 | 10.300 | 154.100 | 309.500 |
| R14 | keyboard_hook_callback, unbound A down and up every 1 ms, hook watchdog ticking | 2000 | 0.707 | 0.700 | 2.400 | 5.600 |
| R14c | R14 with no watchdog: same pacing, same post to a queue nobody reads | 2000 | 0.787 | 0.700 | 2.600 | 12.600 |
| R15 | post + peek + dispatch of one message whose procedure reads raw input (rejected design) | 2000 | 2.594 | 2.400 | 6.400 | 65.600 |
| R16 | keyboard_hook_callback, A key-down that wakes the idle hook watchdog | 1000 | 1.865 | 1.800 | 3.500 | 5.700 |
| R17t | GetTickCount, per call (mean of 1000 per sample) | 2000 | 0.001 | 0.001 | 0.001 | 0.011 |
| R17a | GetAsyncKeyState(VK_F13), per call (mean of 1000 per sample) | 2000 | 0.583 | 0.428 | 2.459 | 4.380 |
| R18 | the main thread's read of the modifiers between key events (MainState::resync_if_due) | 2000 | 4.574 | 4.800 | 5.500 | 24.500 |
| R19 | keyboard_hook_callback, unbound A down and up, 50 bindings | 2000 | 0.274 | 0.300 | 0.700 | 16.700 |
| R19 (key-down samples) | keyboard_hook_callback, unbound A down and up, 50 bindings | 1000 | 0.397 | 0.400 | 0.700 | 5.700 |
| R19b | keyboard_hook_callback, F5 key-down whose binding wins, 50 bindings | 2000 | 0.440 | 0.400 | 0.700 | 3.600 |
| R19c | keyboard_hook_callback, F9 key-down of a pending chord, 50 bindings | 2000 | 0.350 | 0.300 | 0.400 | 0.600 |
| R19w | keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions | 2000 | 0.235 | 0.200 | 0.400 | 13.500 |
| R19w (key-down samples) | keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions | 1000 | 0.335 | 0.300 | 0.400 | 13.500 |
| R19e | Engine::on_key, typing script, 50 bindings (mean of 1000 events per sample) | 2000 | 0.134 | 0.115 | 0.224 | 0.311 |
| R20 | Engine::on_key, sequence start and completion (mean of 1000 events per sample) | 2000 | 0.083 | 0.067 | 0.142 | 0.196 |
| R17c | GetClassWord(GCW_ATOM) of the foreground window, per call (mean of 1000 per sample) | 2000 | 0.008 | 0.008 | 0.012 | 0.050 |
| R17g | focus_window_of(the foreground window): GetWindowThreadProcessId + GetGUIThreadInfo, per call (mean of 1000 per sample) | 2000 | 0.329 | 0.287 | 1.085 | 2.368 |
| R17f | GetForegroundWindow, per call (mean of 1000 per sample) | 2000 | 0.002 | 0.002 | 0.004 | 0.015 |
| R17p | PostMessageW to the bench's own message-only window, drained outside the timing | 2000 | 1.171 | 0.900 | 6.500 | 99.000 |
| R27 | keyboard_hook_callback, F13 key-down bound to Text, queued for a recording executor | 2000 | 3.770 | 2.900 | 18.300 | 92.400 |
| R27l | R27 with Launch(exe: "no-such.exe"), its twin | 2000 | 3.740 | 3.200 | 19.200 | 108.400 |
| R28 | keyboard_hook_callback, F13 key-down bound to Paste, queued for a recording executor that drops it behind a waiting Paste (fake clipboard and desk) | 2000 | 3.017 | 2.300 | 13.000 | 83.200 |
| R21v | MapVirtualKeyW(VK_LEFT, MAPVK_VK_TO_VSC_EX), per call (mean of 1000 per sample) | 2000 | 0.301 | 0.272 | 0.771 | 1.602 |
| R22 | carry_out of Decision { mask: true, fire: [PressKey(VK_LEFT)] }, drained outside the timing | 2000 | 0.052 | 0.000 | 0.100 | 1.800 |
