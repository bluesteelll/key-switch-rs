
### P-run1

| Row | What | n | mean us | p50 us | p99 us | max us |
|---|---|---|---|---|---|---|
| R1 | Engine::on_key, typing script | 50000 | 0.048 | 0.000 | 0.100 | 18.500 |
| R2 | Engine::on_key, Tap/Hold and Hold presses | 10000 | 0.085 | 0.100 | 0.200 | 8.300 |
| R3 | Engine::on_timer, armed Holds | 10000 | 0.064 | 0.100 | 0.100 | 20.900 |
| R4 | keyboard_hook_callback, F13 DoNothing + A unbound | 10000 | 0.262 | 0.200 | 0.600 | 28.100 |
| R5 | keyboard_hook_callback, F13 Hold(50) key-down | 200 | 0.218 | 0.200 | 0.300 | 3.200 |
| R6/5 | Hold(5) lateness | 10 | 228.020 | 135.700 | 497.500 | 497.500 |
| R6/20 | Hold(20) lateness | 10 | 284.150 | 199.000 | 490.400 | 490.400 |
| R6/50 | Hold(50) lateness | 10 | 341.070 | 257.400 | 695.600 | 695.600 |
| R6/200 | Hold(200) lateness | 10 | 327.920 | 300.800 | 582.100 | 582.100 |
| R7 | SendMessageTimeoutW(WM_NULL) round trip to the loop | 1000 | 10.595 | 9.700 | 33.300 | 275.700 |
| R9 | keyboard_hook_callback, F13 key-down, when: AppEquals (no match) | 2000 | 0.152 | 0.100 | 0.200 | 5.700 |
| R10 | keyboard_hook_callback, F13 key-down, when: TitleContains (no match) | 2000 | 0.888 | 0.900 | 1.800 | 8.000 |
| R11 | keyboard_hook_callback, key-up of a swallowed F13 | 2000 | 0.610 | 0.600 | 0.900 | 17.500 |
| R12 | keyboard_hook_callback, unbound A down and up | 2000 | 0.140 | 0.100 | 0.200 | 0.400 |
| R12m | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl down | 2000 | 0.584 | 0.600 | 0.600 | 16.200 |
| R12m2 | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl and LShift down | 2000 | 1.001 | 1.000 | 1.100 | 6.000 |
| R13 | SendMessageTimeoutW(WM_NULL) round trip to the loop with the control window | 1000 | 10.862 | 9.700 | 40.900 | 83.600 |
| R14 | keyboard_hook_callback, unbound A down and up every 1 ms, hook watchdog ticking | 2000 | 0.344 | 0.200 | 3.800 | 49.200 |
| R14c | R14 with no watchdog: same pacing, same post to a queue nobody reads | 2000 | 0.373 | 0.200 | 3.300 | 6.900 |
| R15 | post + peek + dispatch of one message whose procedure reads raw input (rejected design) | 2000 | 2.491 | 2.400 | 2.800 | 24.200 |
| R16 | keyboard_hook_callback, A key-down that wakes the idle hook watchdog | 1000 | 1.653 | 1.500 | 5.100 | 7.700 |
| R17t | GetTickCount, per call (mean of 1000 per sample) | 2000 | 0.001 | 0.001 | 0.001 | 0.005 |
| R17a | GetAsyncKeyState(VK_F13), per call (mean of 1000 per sample) | 2000 | 0.441 | 0.410 | 0.935 | 1.405 |
| R18 | the main thread's read of the modifiers between key events (MainState::resync_if_due) | 2000 | 3.633 | 3.400 | 5.500 | 175.800 |
| R19 | keyboard_hook_callback, unbound A down and up, 50 bindings | 2000 | 0.267 | 0.300 | 0.600 | 5.200 |
| R19 (key-down samples) | keyboard_hook_callback, unbound A down and up, 50 bindings | 1000 | 0.390 | 0.400 | 0.700 | 5.200 |
| R19b | keyboard_hook_callback, F5 key-down whose binding wins, 50 bindings | 2000 | 0.462 | 0.500 | 0.600 | 6.200 |
| R19c | keyboard_hook_callback, F9 key-down of a pending chord, 50 bindings | 2000 | 0.367 | 0.400 | 0.400 | 0.700 |
| R19w | keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions | 2000 | 1.306 | 0.200 | 2.600 | 23.300 |
| R19w (key-down samples) | keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions | 1000 | 2.469 | 2.400 | 2.600 | 23.300 |
| R19e | Engine::on_key, typing script, 50 bindings (mean of 1000 events per sample) | 2000 | 0.131 | 0.128 | 0.231 | 0.253 |
| R20 | Engine::on_key, sequence start and completion (mean of 1000 events per sample) | 2000 | 0.076 | 0.072 | 0.128 | 0.139 |
| R17c | GetClassWord(GCW_ATOM) of the foreground window, per call (mean of 1000 per sample) | 2000 | 0.008 | 0.008 | 0.012 | 0.015 |
| R17g | focus_window_of(the foreground window): GetWindowThreadProcessId + GetGUIThreadInfo, per call (mean of 1000 per sample) | 2000 | 0.314 | 0.292 | 0.724 | 1.401 |
| R17f | GetForegroundWindow, per call (mean of 1000 per sample) | 2000 | 0.002 | 0.002 | 0.004 | 0.007 |
| R17p | PostMessageW to the bench's own message-only window, drained outside the timing | 2000 | 0.991 | 1.000 | 1.100 | 17.100 |
| R27 | keyboard_hook_callback, F13 key-down bound to Text, queued for a recording executor | 2000 | 3.562 | 2.700 | 17.900 | 45.500 |
| R27l | R27 with Launch(exe: "no-such.exe"), its twin | 2000 | 3.738 | 2.800 | 22.500 | 143.800 |
| R28 | keyboard_hook_callback, F13 key-down bound to Paste, queued for a recording executor that drops it behind a waiting Paste (fake clipboard and desk) | 2000 | 3.035 | 2.100 | 20.200 | 123.300 |
