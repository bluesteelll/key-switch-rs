
### P-run4

| Row | What | n | mean us | p50 us | p99 us | max us |
|---|---|---|---|---|---|---|
| R1 | Engine::on_key, typing script | 50000 | 0.048 | 0.000 | 0.100 | 18.700 |
| R2 | Engine::on_key, Tap/Hold and Hold presses | 10000 | 0.086 | 0.100 | 0.200 | 14.900 |
| R3 | Engine::on_timer, armed Holds | 10000 | 0.069 | 0.100 | 0.100 | 32.000 |
| R4 | keyboard_hook_callback, F13 DoNothing + A unbound | 10000 | 0.265 | 0.200 | 0.600 | 9.600 |
| R5 | keyboard_hook_callback, F13 Hold(50) key-down | 200 | 0.219 | 0.200 | 0.200 | 3.900 |
| R6/5 | Hold(5) lateness | 10 | 167.510 | 139.900 | 395.300 | 395.300 |
| R6/20 | Hold(20) lateness | 10 | 361.310 | 437.500 | 661.000 | 661.000 |
| R6/50 | Hold(50) lateness | 10 | 422.770 | 406.500 | 534.300 | 534.300 |
| R6/200 | Hold(200) lateness | 10 | 336.750 | 345.800 | 496.400 | 496.400 |
| R7 | SendMessageTimeoutW(WM_NULL) round trip to the loop | 1000 | 10.919 | 9.600 | 43.100 | 160.500 |
| R9 | keyboard_hook_callback, F13 key-down, when: AppEquals (no match) | 2000 | 0.169 | 0.100 | 0.200 | 35.700 |
| R10 | keyboard_hook_callback, F13 key-down, when: TitleContains (no match) | 2000 | 0.890 | 0.900 | 1.000 | 9.000 |
| R11 | keyboard_hook_callback, key-up of a swallowed F13 | 2000 | 0.611 | 0.600 | 0.700 | 18.700 |
| R12 | keyboard_hook_callback, unbound A down and up | 2000 | 0.141 | 0.100 | 0.200 | 0.300 |
| R12m | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl down | 2000 | 0.604 | 0.600 | 0.600 | 11.300 |
| R12m2 | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl and LShift down | 2000 | 1.012 | 1.000 | 1.100 | 7.100 |
| R13 | SendMessageTimeoutW(WM_NULL) round trip to the loop with the control window | 1000 | 11.281 | 10.900 | 28.000 | 190.600 |
| R14 | keyboard_hook_callback, unbound A down and up every 1 ms, hook watchdog ticking | 2000 | 0.358 | 0.200 | 3.100 | 7.300 |
| R14c | R14 with no watchdog: same pacing, same post to a queue nobody reads | 2000 | 0.331 | 0.200 | 2.400 | 6.700 |
| R15 | post + peek + dispatch of one message whose procedure reads raw input (rejected design) | 2000 | 2.543 | 2.400 | 4.200 | 42.100 |
| R16 | keyboard_hook_callback, A key-down that wakes the idle hook watchdog | 1000 | 1.532 | 1.500 | 5.200 | 6.800 |
| R17t | GetTickCount, per call (mean of 1000 per sample) | 2000 | 0.001 | 0.001 | 0.001 | 0.009 |
| R17a | GetAsyncKeyState(VK_F13), per call (mean of 1000 per sample) | 2000 | 0.493 | 0.416 | 1.459 | 7.938 |
| R18 | the main thread's read of the modifiers between key events (MainState::resync_if_due) | 2000 | 3.687 | 3.400 | 4.900 | 105.800 |
| R19 | keyboard_hook_callback, unbound A down and up, 50 bindings | 2000 | 0.268 | 0.300 | 0.600 | 5.700 |
| R19 (key-down samples) | keyboard_hook_callback, unbound A down and up, 50 bindings | 1000 | 0.393 | 0.400 | 0.700 | 5.700 |
| R19b | keyboard_hook_callback, F5 key-down whose binding wins, 50 bindings | 2000 | 0.464 | 0.500 | 0.500 | 3.900 |
| R19c | keyboard_hook_callback, F9 key-down of a pending chord, 50 bindings | 2000 | 0.393 | 0.400 | 0.700 | 5.900 |
| R19w | keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions | 2000 | 1.323 | 0.200 | 2.600 | 6.900 |
| R19w (key-down samples) | keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions | 1000 | 2.504 | 2.500 | 2.700 | 6.900 |
| R19e | Engine::on_key, typing script, 50 bindings (mean of 1000 events per sample) | 2000 | 0.134 | 0.129 | 0.231 | 0.498 |
| R20 | Engine::on_key, sequence start and completion (mean of 1000 events per sample) | 2000 | 0.074 | 0.072 | 0.121 | 0.130 |
| R17c | GetClassWord(GCW_ATOM) of the foreground window, per call (mean of 1000 per sample) | 2000 | 0.009 | 0.008 | 0.013 | 0.023 |
| R17g | focus_window_of(the foreground window): GetWindowThreadProcessId + GetGUIThreadInfo, per call (mean of 1000 per sample) | 2000 | 0.326 | 0.295 | 0.823 | 1.486 |
| R17f | GetForegroundWindow, per call (mean of 1000 per sample) | 2000 | 0.002 | 0.002 | 0.004 | 0.012 |
| R17p | PostMessageW to the bench's own message-only window, drained outside the timing | 2000 | 1.152 | 1.000 | 7.600 | 50.300 |
| R27 | keyboard_hook_callback, F13 key-down bound to Text, queued for a recording executor | 2000 | 3.584 | 2.700 | 17.600 | 154.600 |
| R27l | R27 with Launch(exe: "no-such.exe"), its twin | 2000 | 4.993 | 4.600 | 25.200 | 71.100 |
| R28 | keyboard_hook_callback, F13 key-down bound to Paste, queued for a recording executor that drops it behind a waiting Paste (fake clipboard and desk) | 2000 | 3.015 | 2.300 | 14.700 | 103.500 |
