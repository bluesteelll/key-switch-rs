
### H run 3

| Row | What | n | mean us | p50 us | p99 us | max us |
|---|---|---|---|---|---|---|
| R1 | Engine::on_key, typing script | 50000 | 0.047 | 0.000 | 0.100 | 15.900 |
| R2 | Engine::on_key, Tap/Hold and Hold presses | 10000 | 0.092 | 0.100 | 0.200 | 9.800 |
| R3 | Engine::on_timer, armed Holds | 10000 | 0.060 | 0.100 | 0.100 | 17.700 |
| R4 | keyboard_hook_callback, F13 DoNothing + A unbound | 10000 | 0.274 | 0.200 | 0.700 | 20.300 |
| R5 | keyboard_hook_callback, F13 Hold(50) key-down | 200 | 0.223 | 0.200 | 0.300 | 4.600 |
| R6/5 | Hold(5) lateness | 10 | 318.780 | 419.900 | 546.200 | 546.200 |
| R6/20 | Hold(20) lateness | 10 | 343.400 | 267.800 | 781.500 | 781.500 |
| R6/50 | Hold(50) lateness | 10 | 316.160 | 241.900 | 837.800 | 837.800 |
| R6/200 | Hold(200) lateness | 10 | 203.140 | 88.800 | 571.100 | 571.100 |
| R7 | SendMessageTimeoutW(WM_NULL) round trip to the loop | 1000 | 24.593 | 10.900 | 250.000 | 492.300 |
| R9 | keyboard_hook_callback, F13 key-down, when: AppEquals (no match) | 2000 | 0.151 | 0.100 | 0.200 | 7.500 |
| R10 | keyboard_hook_callback, F13 key-down, when: TitleContains (no match) | 2000 | 0.291 | 0.300 | 0.400 | 6.100 |
| R11 | keyboard_hook_callback, key-up of a swallowed F13 | 2000 | 0.596 | 0.600 | 0.600 | 5.700 |
| R12 | keyboard_hook_callback, unbound A down and up | 2000 | 0.143 | 0.100 | 0.200 | 0.300 |
| R12m | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl down | 2000 | 0.936 | 0.600 | 11.600 | 174.300 |
| R12m2 | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl and LShift down | 2000 | 1.045 | 1.000 | 1.200 | 22.100 |
| R13 | SendMessageTimeoutW(WM_NULL) round trip to the loop with the control window | 1000 | 11.420 | 9.800 | 25.800 | 294.600 |
| R14 | keyboard_hook_callback, unbound A down and up every 1 ms, hook watchdog ticking | 2000 | 0.246 | 0.200 | 1.700 | 3.000 |
| R14c | R14 with no watchdog: same pacing, same post to a queue nobody reads | 2000 | 0.255 | 0.200 | 1.800 | 4.500 |
| R15 | post + peek + dispatch of one message whose procedure reads raw input (rejected design) | 2000 | 6.020 | 2.400 | 96.500 | 220.700 |
| R16 | keyboard_hook_callback, A key-down that wakes the idle hook watchdog | 1000 | 1.453 | 1.200 | 4.900 | 6.400 |
| R17t | GetTickCount, per call (mean of 1000 per sample) | 2000 | 0.001 | 0.001 | 0.001 | 0.005 |
| R17a | GetAsyncKeyState(VK_F13), per call (mean of 1000 per sample) | 2000 | 0.416 | 0.395 | 0.764 | 1.231 |
| R18 | the main thread's read of the modifiers between key events (MainState::resync_if_due) | 2000 | 3.796 | 3.300 | 3.500 | 249.900 |
| R19 | keyboard_hook_callback, unbound A down and up, 50 bindings | 2000 | 0.228 | 0.300 | 0.400 | 5.900 |
| R19 (key-down samples) | keyboard_hook_callback, unbound A down and up, 50 bindings | 1000 | 0.314 | 0.300 | 0.400 | 5.900 |
| R19b | keyboard_hook_callback, F5 key-down whose binding wins, 50 bindings | 2000 | 0.418 | 0.400 | 0.700 | 8.600 |
| R19c | keyboard_hook_callback, F9 key-down of a pending chord, 50 bindings | 2000 | 0.352 | 0.300 | 0.400 | 7.600 |
| R19w | keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions | 2000 | 0.227 | 0.300 | 0.400 | 1.000 |
| R19w (key-down samples) | keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions | 1000 | 0.318 | 0.300 | 0.400 | 1.000 |
| R19e | Engine::on_key, typing script, 50 bindings (mean of 1000 events per sample) | 2000 | 0.112 | 0.111 | 0.122 | 0.212 |
| R20 | Engine::on_key, sequence start and completion (mean of 1000 events per sample) | 2000 | 0.070 | 0.069 | 0.086 | 0.141 |
| R17c | GetClassWord(GCW_ATOM) of the foreground window, per call (mean of 1000 per sample) | 2000 | 0.008 | 0.008 | 0.009 | 0.013 |
| R17g | focus_window_of(the foreground window): GetWindowThreadProcessId + GetGUIThreadInfo, per call (mean of 1000 per sample) | 2000 | 0.312 | 0.281 | 0.841 | 1.558 |
| R17f | GetForegroundWindow, per call (mean of 1000 per sample) | 2000 | 0.002 | 0.002 | 0.002 | 0.009 |
| R17p | PostMessageW to the bench's own message-only window, drained outside the timing | 2000 | 1.229 | 0.900 | 5.300 | 96.800 |
| R27 | keyboard_hook_callback, F13 key-down bound to Text, queued for a recording executor | 2000 | 3.187 | 2.100 | 20.700 | 88.100 |
| R27l | R27 with Launch(exe: "no-such.exe"), its twin | 2000 | 2.833 | 2.500 | 11.300 | 45.100 |
| R28 | keyboard_hook_callback, F13 key-down bound to Paste, queued for a recording executor that drops it behind a waiting Paste (fake clipboard and desk) | 2000 | 2.765 | 2.300 | 15.600 | 98.900 |
| R21 | the build of the masked PressKey(VK_LEFT) batch through input::build_records, no SendInput | 2000 | 0.026 | 0.000 | 0.100 | 0.400 |
| R21v | MapVirtualKeyW(VK_LEFT, MAPVK_VK_TO_VSC_EX), per call (mean of 1000 per sample) | 2000 | 0.282 | 0.266 | 0.582 | 1.184 |
| R22 | carry_out of Decision { mask: true, fire: [PressKey(VK_LEFT)] }, drained outside the timing | 2000 | 0.044 | 0.000 | 0.200 | 1.800 |
