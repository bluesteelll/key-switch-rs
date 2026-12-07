
### H run 6

| Row | What | n | mean us | p50 us | p99 us | max us |
|---|---|---|---|---|---|---|
| R1 | Engine::on_key, typing script | 50000 | 0.050 | 0.000 | 0.100 | 17.500 |
| R2 | Engine::on_key, Tap/Hold and Hold presses | 10000 | 0.092 | 0.100 | 0.200 | 9.300 |
| R3 | Engine::on_timer, armed Holds | 10000 | 0.068 | 0.100 | 0.100 | 27.900 |
| R4 | keyboard_hook_callback, F13 DoNothing + A unbound | 10000 | 0.348 | 0.200 | 1.000 | 73.200 |
| R5 | keyboard_hook_callback, F13 Hold(50) key-down | 200 | 0.345 | 0.300 | 0.400 | 8.400 |
| R6/5 | Hold(5) lateness | 10 | 350.110 | 411.500 | 699.100 | 699.100 |
| R6/20 | Hold(20) lateness | 10 | 401.900 | 465.500 | 539.200 | 539.200 |
| R6/50 | Hold(50) lateness | 10 | 323.690 | 336.200 | 728.700 | 728.700 |
| R6/200 | Hold(200) lateness | 10 | 383.310 | 398.100 | 574.400 | 574.400 |
| R7 | SendMessageTimeoutW(WM_NULL) round trip to the loop | 1000 | 24.477 | 21.200 | 65.300 | 375.700 |
| R9 | keyboard_hook_callback, F13 key-down, when: AppEquals (no match) | 2000 | 0.199 | 0.200 | 0.300 | 9.000 |
| R10 | keyboard_hook_callback, F13 key-down, when: TitleContains (no match) | 2000 | 0.359 | 0.300 | 0.700 | 9.600 |
| R11 | keyboard_hook_callback, key-up of a swallowed F13 | 2000 | 0.931 | 0.800 | 1.300 | 43.800 |
| R12 | keyboard_hook_callback, unbound A down and up | 2000 | 0.183 | 0.200 | 0.200 | 0.800 |
| R12m | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl down | 2000 | 0.861 | 0.900 | 0.900 | 8.100 |
| R12m2 | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl and LShift down | 2000 | 1.108 | 1.000 | 1.600 | 22.400 |
| R13 | SendMessageTimeoutW(WM_NULL) round trip to the loop with the control window | 1000 | 21.344 | 17.700 | 53.700 | 554.400 |
| R14 | keyboard_hook_callback, unbound A down and up every 1 ms, hook watchdog ticking | 2000 | 1.771 | 1.100 | 10.200 | 21.900 |
| R14c | R14 with no watchdog: same pacing, same post to a queue nobody reads | 2000 | 2.525 | 1.500 | 10.900 | 170.900 |
| R15 | post + peek + dispatch of one message whose procedure reads raw input (rejected design) | 2000 | 3.797 | 3.600 | 7.300 | 72.600 |
| R16 | keyboard_hook_callback, A key-down that wakes the idle hook watchdog | 1000 | 4.170 | 3.900 | 9.800 | 16.600 |
| R17t | GetTickCount, per call (mean of 1000 per sample) | 2000 | 0.001 | 0.001 | 0.001 | 0.010 |
| R17a | GetAsyncKeyState(VK_F13), per call (mean of 1000 per sample) | 2000 | 0.541 | 0.527 | 1.118 | 14.239 |
| R18 | the main thread's read of the modifiers between key events (MainState::resync_if_due) | 2000 | 3.875 | 3.600 | 7.100 | 72.600 |
| R19 | keyboard_hook_callback, unbound A down and up, 50 bindings | 2000 | 0.369 | 0.400 | 0.600 | 5.900 |
| R19 (key-down samples) | keyboard_hook_callback, unbound A down and up, 50 bindings | 1000 | 0.572 | 0.600 | 0.600 | 5.900 |
| R19b | keyboard_hook_callback, F5 key-down whose binding wins, 50 bindings | 2000 | 0.447 | 0.400 | 0.900 | 13.500 |
| R19c | keyboard_hook_callback, F9 key-down of a pending chord, 50 bindings | 2000 | 0.439 | 0.400 | 0.800 | 9.300 |
| R19w | keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions | 2000 | 0.298 | 0.300 | 0.600 | 13.300 |
| R19w (key-down samples) | keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions | 1000 | 0.444 | 0.500 | 0.600 | 13.300 |
| R19e | Engine::on_key, typing script, 50 bindings (mean of 1000 events per sample) | 2000 | 0.177 | 0.204 | 0.241 | 0.334 |
| R20 | Engine::on_key, sequence start and completion (mean of 1000 events per sample) | 2000 | 0.096 | 0.074 | 0.150 | 0.255 |
| R17c | GetClassWord(GCW_ATOM) of the foreground window, per call (mean of 1000 per sample) | 2000 | 0.011 | 0.011 | 0.014 | 0.066 |
| R17g | focus_window_of(the foreground window): GetWindowThreadProcessId + GetGUIThreadInfo, per call (mean of 1000 per sample) | 2000 | 0.383 | 0.365 | 0.816 | 15.076 |
| R17f | GetForegroundWindow, per call (mean of 1000 per sample) | 2000 | 0.002 | 0.002 | 0.004 | 0.012 |
| R17p | PostMessageW to the bench's own message-only window, drained outside the timing | 2000 | 1.463 | 1.400 | 3.200 | 62.100 |
| R27 | keyboard_hook_callback, F13 key-down bound to Text, queued for a recording executor | 2000 | 4.535 | 3.400 | 17.000 | 109.200 |
| R27l | R27 with Launch(exe: "no-such.exe"), its twin | 2000 | 5.220 | 4.000 | 21.200 | 81.800 |
| R28 | keyboard_hook_callback, F13 key-down bound to Paste, queued for a recording executor that drops it behind a waiting Paste (fake clipboard and desk) | 2000 | 3.578 | 2.500 | 15.400 | 94.700 |
| R21 | the build of the masked PressKey(VK_LEFT) batch through input::build_records, no SendInput | 2000 | 0.030 | 0.000 | 0.100 | 0.300 |
| R21v | MapVirtualKeyW(VK_LEFT, MAPVK_VK_TO_VSC_EX), per call (mean of 1000 per sample) | 2000 | 0.374 | 0.347 | 1.099 | 1.874 |
| R22 | carry_out of Decision { mask: true, fire: [PressKey(VK_LEFT)] }, drained outside the timing | 2000 | 0.066 | 0.100 | 0.200 | 2.200 |
