
### H run 4

| Row | What | n | mean us | p50 us | p99 us | max us |
|---|---|---|---|---|---|---|
| R1 | Engine::on_key, typing script | 50000 | 0.048 | 0.000 | 0.100 | 16.600 |
| R2 | Engine::on_key, Tap/Hold and Hold presses | 10000 | 0.089 | 0.100 | 0.200 | 8.700 |
| R3 | Engine::on_timer, armed Holds | 10000 | 0.068 | 0.100 | 0.100 | 18.800 |
| R4 | keyboard_hook_callback, F13 DoNothing + A unbound | 10000 | 0.278 | 0.200 | 0.700 | 12.100 |
| R5 | keyboard_hook_callback, F13 Hold(50) key-down | 200 | 0.224 | 0.200 | 0.300 | 2.800 |
| R6/5 | Hold(5) lateness | 10 | 129.490 | 95.700 | 275.200 | 275.200 |
| R6/20 | Hold(20) lateness | 10 | 305.420 | 310.100 | 476.400 | 476.400 |
| R6/50 | Hold(50) lateness | 10 | 406.110 | 437.800 | 591.600 | 591.600 |
| R6/200 | Hold(200) lateness | 10 | 340.200 | 373.900 | 510.700 | 510.700 |
| R7 | SendMessageTimeoutW(WM_NULL) round trip to the loop | 1000 | 10.337 | 9.500 | 23.800 | 41.100 |
| R9 | keyboard_hook_callback, F13 key-down, when: AppEquals (no match) | 2000 | 0.152 | 0.100 | 0.200 | 6.600 |
| R10 | keyboard_hook_callback, F13 key-down, when: TitleContains (no match) | 2000 | 0.311 | 0.300 | 0.400 | 6.200 |
| R11 | keyboard_hook_callback, key-up of a swallowed F13 | 2000 | 0.584 | 0.600 | 0.600 | 2.700 |
| R12 | keyboard_hook_callback, unbound A down and up | 2000 | 0.138 | 0.100 | 0.200 | 0.300 |
| R12m | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl down | 2000 | 0.569 | 0.600 | 0.600 | 3.000 |
| R12m2 | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl and LShift down | 2000 | 1.122 | 1.000 | 1.600 | 37.200 |
| R13 | SendMessageTimeoutW(WM_NULL) round trip to the loop with the control window | 1000 | 11.270 | 10.900 | 28.300 | 85.700 |
| R14 | keyboard_hook_callback, unbound A down and up every 1 ms, hook watchdog ticking | 2000 | 0.255 | 0.200 | 1.300 | 37.000 |
| R14c | R14 with no watchdog: same pacing, same post to a queue nobody reads | 2000 | 0.230 | 0.200 | 1.200 | 8.100 |
| R15 | post + peek + dispatch of one message whose procedure reads raw input (rejected design) | 2000 | 3.054 | 2.500 | 6.700 | 44.300 |
| R16 | keyboard_hook_callback, A key-down that wakes the idle hook watchdog | 1000 | 1.556 | 1.400 | 5.800 | 9.500 |
| R17t | GetTickCount, per call (mean of 1000 per sample) | 2000 | 0.001 | 0.001 | 0.001 | 0.005 |
| R17a | GetAsyncKeyState(VK_F13), per call (mean of 1000 per sample) | 2000 | 0.429 | 0.413 | 0.751 | 1.713 |
| R18 | the main thread's read of the modifiers between key events (MainState::resync_if_due) | 2000 | 3.492 | 3.400 | 4.500 | 7.100 |
| R19 | keyboard_hook_callback, unbound A down and up, 50 bindings | 2000 | 0.235 | 0.300 | 0.400 | 4.000 |
| R19 (key-down samples) | keyboard_hook_callback, unbound A down and up, 50 bindings | 1000 | 0.329 | 0.300 | 0.500 | 4.000 |
| R19b | keyboard_hook_callback, F5 key-down whose binding wins, 50 bindings | 2000 | 0.454 | 0.400 | 0.800 | 3.100 |
| R19c | keyboard_hook_callback, F9 key-down of a pending chord, 50 bindings | 2000 | 0.353 | 0.400 | 0.400 | 0.700 |
| R19w | keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions | 2000 | 0.231 | 0.200 | 0.400 | 0.600 |
| R19w (key-down samples) | keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions | 1000 | 0.322 | 0.300 | 0.400 | 0.600 |
| R19e | Engine::on_key, typing script, 50 bindings (mean of 1000 events per sample) | 2000 | 0.117 | 0.113 | 0.202 | 0.231 |
| R20 | Engine::on_key, sequence start and completion (mean of 1000 events per sample) | 2000 | 0.071 | 0.070 | 0.110 | 0.138 |
| R17c | GetClassWord(GCW_ATOM) of the foreground window, per call (mean of 1000 per sample) | 2000 | 0.008 | 0.008 | 0.009 | 0.013 |
| R17g | focus_window_of(the foreground window): GetWindowThreadProcessId + GetGUIThreadInfo, per call (mean of 1000 per sample) | 2000 | 0.306 | 0.294 | 0.610 | 1.423 |
| R17f | GetForegroundWindow, per call (mean of 1000 per sample) | 2000 | 0.002 | 0.002 | 0.002 | 0.006 |
| R17p | PostMessageW to the bench's own message-only window, drained outside the timing | 2000 | 0.985 | 1.000 | 1.400 | 3.700 |
| R27 | keyboard_hook_callback, F13 key-down bound to Text, queued for a recording executor | 2000 | 6.492 | 3.500 | 35.900 | 166.900 |
| R27l | R27 with Launch(exe: "no-such.exe"), its twin | 2000 | 7.240 | 3.800 | 29.600 | 204.400 |
| R28 | keyboard_hook_callback, F13 key-down bound to Paste, queued for a recording executor that drops it behind a waiting Paste (fake clipboard and desk) | 2000 | 3.733 | 3.300 | 11.400 | 199.400 |
| R21 | the build of the masked PressKey(VK_LEFT) batch through input::build_records, no SendInput | 2000 | 0.026 | 0.000 | 0.100 | 0.200 |
| R21v | MapVirtualKeyW(VK_LEFT, MAPVK_VK_TO_VSC_EX), per call (mean of 1000 per sample) | 2000 | 0.311 | 0.282 | 0.644 | 4.457 |
| R22 | carry_out of Decision { mask: true, fire: [PressKey(VK_LEFT)] }, drained outside the timing | 2000 | 0.042 | 0.000 | 0.100 | 1.500 |
