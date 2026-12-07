
### P run 1

| Row | What | n | mean us | p50 us | p99 us | max us |
|---|---|---|---|---|---|---|
| R1 | Engine::on_key, typing script | 50000 | 0.047 | 0.000 | 0.100 | 13.900 |
| R2 | Engine::on_key, Tap/Hold and Hold presses | 10000 | 0.088 | 0.100 | 0.200 | 8.300 |
| R3 | Engine::on_timer, armed Holds | 10000 | 0.060 | 0.100 | 0.100 | 20.800 |
| R4 | keyboard_hook_callback, F13 DoNothing + A unbound | 10000 | 0.264 | 0.200 | 0.600 | 10.800 |
| R5 | keyboard_hook_callback, F13 Hold(50) key-down | 200 | 0.229 | 0.200 | 0.300 | 3.000 |
| R6/5 | Hold(5) lateness | 10 | 131.060 | 90.800 | 464.600 | 464.600 |
| R6/20 | Hold(20) lateness | 10 | 396.160 | 328.300 | 1008.100 | 1008.100 |
| R6/50 | Hold(50) lateness | 10 | 369.080 | 372.200 | 540.500 | 540.500 |
| R6/200 | Hold(200) lateness | 10 | 357.860 | 378.800 | 819.000 | 819.000 |
| R7 | SendMessageTimeoutW(WM_NULL) round trip to the loop | 1000 | 9.889 | 8.800 | 19.900 | 112.200 |
| R9 | keyboard_hook_callback, F13 key-down, when: AppEquals (no match) | 2000 | 0.149 | 0.100 | 0.200 | 4.300 |
| R10 | keyboard_hook_callback, F13 key-down, when: TitleContains (no match) | 2000 | 0.300 | 0.300 | 0.400 | 6.100 |
| R11 | keyboard_hook_callback, key-up of a swallowed F13 | 2000 | 0.576 | 0.600 | 0.600 | 5.600 |
| R12 | keyboard_hook_callback, unbound A down and up | 2000 | 0.138 | 0.100 | 0.200 | 0.400 |
| R12m | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl down | 2000 | 0.562 | 0.600 | 0.600 | 3.100 |
| R12m2 | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl and LShift down | 2000 | 0.986 | 1.000 | 1.000 | 3.600 |
| R13 | SendMessageTimeoutW(WM_NULL) round trip to the loop with the control window | 1000 | 12.088 | 11.200 | 31.200 | 60.000 |
| R14 | keyboard_hook_callback, unbound A down and up every 1 ms, hook watchdog ticking | 2000 | 0.377 | 0.200 | 3.900 | 7.100 |
| R14c | R14 with no watchdog: same pacing, same post to a queue nobody reads | 2000 | 0.395 | 0.200 | 4.000 | 6.800 |
| R15 | post + peek + dispatch of one message whose procedure reads raw input (rejected design) | 2000 | 2.521 | 2.500 | 3.300 | 11.400 |
| R16 | keyboard_hook_callback, A key-down that wakes the idle hook watchdog | 1000 | 1.778 | 1.500 | 5.800 | 8.200 |
| R17t | GetTickCount, per call (mean of 1000 per sample) | 2000 | 0.001 | 0.001 | 0.001 | 0.005 |
| R17a | GetAsyncKeyState(VK_F13), per call (mean of 1000 per sample) | 2000 | 0.447 | 0.413 | 0.953 | 2.211 |
| R18 | the main thread's read of the modifiers between key events (MainState::resync_if_due) | 2000 | 3.605 | 3.400 | 4.500 | 217.000 |
| R19 | keyboard_hook_callback, unbound A down and up, 50 bindings | 2000 | 0.237 | 0.300 | 0.400 | 4.700 |
| R19 (key-down samples) | keyboard_hook_callback, unbound A down and up, 50 bindings | 1000 | 0.336 | 0.300 | 0.400 | 4.700 |
| R19b | keyboard_hook_callback, F5 key-down whose binding wins, 50 bindings | 2000 | 0.459 | 0.400 | 0.500 | 26.000 |
| R19c | keyboard_hook_callback, F9 key-down of a pending chord, 50 bindings | 2000 | 0.362 | 0.400 | 0.400 | 0.700 |
| R19w | keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions | 2000 | 0.236 | 0.200 | 0.400 | 0.500 |
| R19w (key-down samples) | keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions | 1000 | 0.331 | 0.300 | 0.400 | 0.500 |
| R19e | Engine::on_key, typing script, 50 bindings (mean of 1000 events per sample) | 2000 | 0.120 | 0.117 | 0.220 | 0.254 |
| R20 | Engine::on_key, sequence start and completion (mean of 1000 events per sample) | 2000 | 0.075 | 0.073 | 0.125 | 0.144 |
| R17c | GetClassWord(GCW_ATOM) of the foreground window, per call (mean of 1000 per sample) | 2000 | 0.008 | 0.008 | 0.011 | 0.031 |
| R17g | focus_window_of(the foreground window): GetWindowThreadProcessId + GetGUIThreadInfo, per call (mean of 1000 per sample) | 2000 | 0.322 | 0.307 | 0.595 | 1.446 |
| R17f | GetForegroundWindow, per call (mean of 1000 per sample) | 2000 | 0.003 | 0.002 | 0.004 | 0.010 |
| R17p | PostMessageW to the bench's own message-only window, drained outside the timing | 2000 | 1.003 | 1.000 | 1.300 | 4.300 |
| R27 | keyboard_hook_callback, F13 key-down bound to Text, queued for a recording executor | 2000 | 3.477 | 3.100 | 9.200 | 80.300 |
| R27l | R27 with Launch(exe: "no-such.exe"), its twin | 2000 | 3.859 | 2.800 | 11.900 | 31.700 |
| R28 | keyboard_hook_callback, F13 key-down bound to Paste, queued for a recording executor that drops it behind a waiting Paste (fake clipboard and desk) | 2000 | 2.280 | 2.100 | 4.700 | 44.800 |
| R21v | MapVirtualKeyW(VK_LEFT, MAPVK_VK_TO_VSC_EX), per call (mean of 1000 per sample) | 2000 | 0.288 | 0.276 | 0.531 | 0.768 |
| R22 | carry_out of Decision { mask: true, fire: [PressKey(VK_LEFT)] }, drained outside the timing | 2000 | 0.053 | 0.100 | 0.100 | 1.000 |
