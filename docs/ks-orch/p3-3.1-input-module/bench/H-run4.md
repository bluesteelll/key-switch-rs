
### H run 4

| Row | What | n | mean us | p50 us | p99 us | max us |
|---|---|---|---|---|---|---|
| R1 | Engine::on_key, typing script | 50000 | 0.049 | 0.000 | 0.100 | 17.600 |
| R2 | Engine::on_key, Tap/Hold and Hold presses | 10000 | 0.088 | 0.100 | 0.200 | 9.500 |
| R3 | Engine::on_timer, armed Holds | 10000 | 0.065 | 0.100 | 0.100 | 23.000 |
| R4 | keyboard_hook_callback, F13 DoNothing + A unbound | 10000 | 0.321 | 0.200 | 0.700 | 46.800 |
| R5 | keyboard_hook_callback, F13 Hold(50) key-down | 200 | 0.246 | 0.200 | 0.300 | 7.900 |
| R6/5 | Hold(5) lateness | 10 | 415.010 | 474.800 | 533.600 | 533.600 |
| R6/20 | Hold(20) lateness | 10 | 448.790 | 448.400 | 702.900 | 702.900 |
| R6/50 | Hold(50) lateness | 10 | 315.410 | 247.500 | 677.100 | 677.100 |
| R6/200 | Hold(200) lateness | 10 | 418.360 | 462.000 | 704.500 | 704.500 |
| R7 | SendMessageTimeoutW(WM_NULL) round trip to the loop | 1000 | 12.171 | 10.100 | 46.400 | 147.200 |
| R9 | keyboard_hook_callback, F13 key-down, when: AppEquals (no match) | 2000 | 0.161 | 0.100 | 0.200 | 16.500 |
| R10 | keyboard_hook_callback, F13 key-down, when: TitleContains (no match) | 2000 | 0.293 | 0.300 | 0.400 | 6.500 |
| R11 | keyboard_hook_callback, key-up of a swallowed F13 | 2000 | 0.935 | 0.600 | 14.000 | 49.000 |
| R12 | keyboard_hook_callback, unbound A down and up | 2000 | 0.144 | 0.100 | 0.200 | 0.500 |
| R12m | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl down | 2000 | 0.780 | 0.600 | 10.900 | 36.000 |
| R12m2 | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl and LShift down | 2000 | 1.386 | 1.000 | 5.500 | 70.500 |
| R13 | SendMessageTimeoutW(WM_NULL) round trip to the loop with the control window | 1000 | 15.055 | 10.500 | 90.700 | 314.100 |
| R14 | keyboard_hook_callback, unbound A down and up every 1 ms, hook watchdog ticking | 2000 | 0.268 | 0.200 | 2.200 | 6.500 |
| R14c | R14 with no watchdog: same pacing, same post to a queue nobody reads | 2000 | 0.259 | 0.200 | 2.200 | 4.900 |
| R15 | post + peek + dispatch of one message whose procedure reads raw input (rejected design) | 2000 | 2.752 | 2.500 | 7.300 | 73.900 |
| R16 | keyboard_hook_callback, A key-down that wakes the idle hook watchdog | 1000 | 1.849 | 1.500 | 5.700 | 42.100 |
| R17t | GetTickCount, per call (mean of 1000 per sample) | 2000 | 0.001 | 0.001 | 0.001 | 0.007 |
| R17a | GetAsyncKeyState(VK_F13), per call (mean of 1000 per sample) | 2000 | 0.571 | 0.528 | 1.475 | 13.437 |
| R18 | the main thread's read of the modifiers between key events (MainState::resync_if_due) | 2000 | 4.484 | 4.400 | 5.500 | 109.900 |
| R19 | keyboard_hook_callback, unbound A down and up, 50 bindings | 2000 | 0.369 | 0.400 | 0.600 | 5.800 |
| R19 (key-down samples) | keyboard_hook_callback, unbound A down and up, 50 bindings | 1000 | 0.572 | 0.600 | 0.600 | 5.800 |
| R19b | keyboard_hook_callback, F5 key-down whose binding wins, 50 bindings | 2000 | 0.703 | 0.700 | 0.800 | 8.100 |
| R19c | keyboard_hook_callback, F9 key-down of a pending chord, 50 bindings | 2000 | 0.615 | 0.600 | 0.700 | 9.800 |
| R19w | keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions | 2000 | 0.364 | 0.400 | 0.600 | 1.500 |
| R19w (key-down samples) | keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions | 1000 | 0.564 | 0.600 | 0.700 | 1.500 |
| R19e | Engine::on_key, typing script, 50 bindings (mean of 1000 events per sample) | 2000 | 0.211 | 0.223 | 0.263 | 0.472 |
| R20 | Engine::on_key, sequence start and completion (mean of 1000 events per sample) | 2000 | 0.126 | 0.130 | 0.151 | 0.274 |
| R17c | GetClassWord(GCW_ATOM) of the foreground window, per call (mean of 1000 per sample) | 2000 | 0.010 | 0.010 | 0.015 | 0.024 |
| R17g | focus_window_of(the foreground window): GetWindowThreadProcessId + GetGUIThreadInfo, per call (mean of 1000 per sample) | 2000 | 0.394 | 0.386 | 0.835 | 1.255 |
| R17f | GetForegroundWindow, per call (mean of 1000 per sample) | 2000 | 0.004 | 0.004 | 0.004 | 0.140 |
| R17p | PostMessageW to the bench's own message-only window, drained outside the timing | 2000 | 1.426 | 1.300 | 3.000 | 56.300 |
| R27 | keyboard_hook_callback, F13 key-down bound to Text, queued for a recording executor | 2000 | 4.326 | 3.100 | 26.500 | 81.400 |
| R27l | R27 with Launch(exe: "no-such.exe"), its twin | 2000 | 4.524 | 3.200 | 22.200 | 105.900 |
| R28 | keyboard_hook_callback, F13 key-down bound to Paste, queued for a recording executor that drops it behind a waiting Paste (fake clipboard and desk) | 2000 | 3.827 | 3.100 | 20.100 | 55.700 |
| R21 | the build of the masked PressKey(VK_LEFT) batch through input::build_records, no SendInput | 2000 | 0.032 | 0.000 | 0.100 | 0.300 |
| R21v | MapVirtualKeyW(VK_LEFT, MAPVK_VK_TO_VSC_EX), per call (mean of 1000 per sample) | 2000 | 0.371 | 0.372 | 0.788 | 1.117 |
| R22 | carry_out of Decision { mask: true, fire: [PressKey(VK_LEFT)] }, drained outside the timing | 2000 | 0.059 | 0.100 | 0.100 | 1.900 |
