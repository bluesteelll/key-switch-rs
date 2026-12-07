
### H run 2

| Row | What | n | mean us | p50 us | p99 us | max us |
|---|---|---|---|---|---|---|
| R1 | Engine::on_key, typing script | 50000 | 0.046 | 0.000 | 0.100 | 14.000 |
| R2 | Engine::on_key, Tap/Hold and Hold presses | 10000 | 0.085 | 0.100 | 0.200 | 8.200 |
| R3 | Engine::on_timer, armed Holds | 10000 | 0.061 | 0.100 | 0.100 | 21.000 |
| R4 | keyboard_hook_callback, F13 DoNothing + A unbound | 10000 | 0.266 | 0.200 | 0.600 | 10.100 |
| R5 | keyboard_hook_callback, F13 Hold(50) key-down | 200 | 0.221 | 0.200 | 0.300 | 2.300 |
| R6/5 | Hold(5) lateness | 10 | 179.070 | 123.300 | 478.500 | 478.500 |
| R6/20 | Hold(20) lateness | 10 | 381.100 | 297.700 | 758.300 | 758.300 |
| R6/50 | Hold(50) lateness | 10 | 434.040 | 416.400 | 743.100 | 743.100 |
| R6/200 | Hold(200) lateness | 10 | 267.360 | 223.600 | 559.200 | 559.200 |
| R7 | SendMessageTimeoutW(WM_NULL) round trip to the loop | 1000 | 8.713 | 7.700 | 17.500 | 84.600 |
| R9 | keyboard_hook_callback, F13 key-down, when: AppEquals (no match) | 2000 | 0.156 | 0.200 | 0.200 | 5.500 |
| R10 | keyboard_hook_callback, F13 key-down, when: TitleContains (no match) | 2000 | 0.309 | 0.300 | 0.500 | 5.000 |
| R11 | keyboard_hook_callback, key-up of a swallowed F13 | 2000 | 0.599 | 0.600 | 0.700 | 5.300 |
| R12 | keyboard_hook_callback, unbound A down and up | 2000 | 0.140 | 0.100 | 0.200 | 0.400 |
| R12m | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl down | 2000 | 0.577 | 0.600 | 0.600 | 0.700 |
| R12m2 | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl and LShift down | 2000 | 1.008 | 1.000 | 1.100 | 3.400 |
| R13 | SendMessageTimeoutW(WM_NULL) round trip to the loop with the control window | 1000 | 9.674 | 10.300 | 16.500 | 86.700 |
| R14 | keyboard_hook_callback, unbound A down and up every 1 ms, hook watchdog ticking | 2000 | 0.251 | 0.200 | 1.700 | 10.600 |
| R14c | R14 with no watchdog: same pacing, same post to a queue nobody reads | 2000 | 0.426 | 0.200 | 2.500 | 6.600 |
| R15 | post + peek + dispatch of one message whose procedure reads raw input (rejected design) | 2000 | 2.849 | 2.500 | 7.000 | 65.400 |
| R16 | keyboard_hook_callback, A key-down that wakes the idle hook watchdog | 1000 | 1.529 | 1.500 | 5.700 | 9.500 |
| R17t | GetTickCount, per call (mean of 1000 per sample) | 2000 | 0.001 | 0.001 | 0.001 | 0.005 |
| R17a | GetAsyncKeyState(VK_F13), per call (mean of 1000 per sample) | 2000 | 0.447 | 0.411 | 0.828 | 1.138 |
| R18 | the main thread's read of the modifiers between key events (MainState::resync_if_due) | 2000 | 3.381 | 3.400 | 3.400 | 5.900 |
| R19 | keyboard_hook_callback, unbound A down and up, 50 bindings | 2000 | 0.264 | 0.300 | 0.700 | 5.500 |
| R19 (key-down samples) | keyboard_hook_callback, unbound A down and up, 50 bindings | 1000 | 0.381 | 0.300 | 0.800 | 5.500 |
| R19b | keyboard_hook_callback, F5 key-down whose binding wins, 50 bindings | 2000 | 0.433 | 0.400 | 0.500 | 3.100 |
| R19c | keyboard_hook_callback, F9 key-down of a pending chord, 50 bindings | 2000 | 0.362 | 0.400 | 0.400 | 0.700 |
| R19w | keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions | 2000 | 0.235 | 0.200 | 0.400 | 0.500 |
| R19w (key-down samples) | keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions | 1000 | 0.330 | 0.300 | 0.400 | 0.500 |
| R19e | Engine::on_key, typing script, 50 bindings (mean of 1000 events per sample) | 2000 | 0.115 | 0.112 | 0.178 | 0.226 |
| R20 | Engine::on_key, sequence start and completion (mean of 1000 events per sample) | 2000 | 0.070 | 0.069 | 0.110 | 0.136 |
| R17c | GetClassWord(GCW_ATOM) of the foreground window, per call (mean of 1000 per sample) | 2000 | 0.008 | 0.008 | 0.011 | 0.013 |
| R17g | focus_window_of(the foreground window): GetWindowThreadProcessId + GetGUIThreadInfo, per call (mean of 1000 per sample) | 2000 | 0.302 | 0.292 | 0.577 | 0.990 |
| R17f | GetForegroundWindow, per call (mean of 1000 per sample) | 2000 | 0.002 | 0.002 | 0.002 | 0.004 |
| R17p | PostMessageW to the bench's own message-only window, drained outside the timing | 2000 | 1.041 | 1.000 | 1.000 | 112.600 |
| R27 | keyboard_hook_callback, F13 key-down bound to Text, queued for a recording executor | 2000 | 2.951 | 2.800 | 8.200 | 37.700 |
| R27l | R27 with Launch(exe: "no-such.exe"), its twin | 2000 | 6.062 | 2.900 | 18.800 | 60.400 |
| R28 | keyboard_hook_callback, F13 key-down bound to Paste, queued for a recording executor that drops it behind a waiting Paste (fake clipboard and desk) | 2000 | 2.241 | 2.100 | 3.200 | 51.800 |
| R21 | the build of the masked PressKey(VK_LEFT) batch through input::build_records, no SendInput | 2000 | 0.030 | 0.000 | 0.100 | 0.300 |
| R21v | MapVirtualKeyW(VK_LEFT, MAPVK_VK_TO_VSC_EX), per call (mean of 1000 per sample) | 2000 | 0.286 | 0.276 | 0.554 | 0.797 |
| R22 | carry_out of Decision { mask: true, fire: [PressKey(VK_LEFT)] }, drained outside the timing | 2000 | 0.043 | 0.000 | 0.100 | 0.700 |
