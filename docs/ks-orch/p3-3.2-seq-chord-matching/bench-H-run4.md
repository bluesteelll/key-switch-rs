
### H-run4

| Row | What | n | mean us | p50 us | p99 us | max us |
|---|---|---|---|---|---|---|
| R1 | Engine::on_key, typing script | 50000 | 0.048 | 0.000 | 0.100 | 17.400 |
| R2 | Engine::on_key, Tap/Hold and Hold presses | 10000 | 0.090 | 0.100 | 0.200 | 8.500 |
| R3 | Engine::on_timer, armed Holds | 10000 | 0.062 | 0.100 | 0.100 | 21.800 |
| R4 | keyboard_hook_callback, F13 DoNothing + A unbound | 10000 | 0.322 | 0.200 | 0.600 | 167.900 |
| R5 | keyboard_hook_callback, F13 Hold(50) key-down | 200 | 0.247 | 0.200 | 0.300 | 7.800 |
| R6/5 | Hold(5) lateness | 10 | 285.350 | 158.700 | 507.400 | 507.400 |
| R6/20 | Hold(20) lateness | 10 | 296.120 | 319.000 | 525.300 | 525.300 |
| R6/50 | Hold(50) lateness | 10 | 324.570 | 259.700 | 600.300 | 600.300 |
| R6/200 | Hold(200) lateness | 10 | 296.270 | 248.100 | 552.100 | 552.100 |
| R7 | SendMessageTimeoutW(WM_NULL) round trip to the loop | 1000 | 11.048 | 9.800 | 30.100 | 135.000 |
| R9 | keyboard_hook_callback, F13 key-down, when: AppEquals (no match) | 2000 | 0.151 | 0.100 | 0.200 | 5.600 |
| R10 | keyboard_hook_callback, F13 key-down, when: TitleContains (no match) | 2000 | 0.880 | 0.900 | 0.900 | 39.500 |
| R11 | keyboard_hook_callback, key-up of a swallowed F13 | 2000 | 0.613 | 0.600 | 0.900 | 17.900 |
| R12 | keyboard_hook_callback, unbound A down and up | 2000 | 0.147 | 0.100 | 0.200 | 4.500 |
| R12m | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl down | 2000 | 0.736 | 0.600 | 6.700 | 31.900 |
| R12m2 | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl and LShift down | 2000 | 1.019 | 1.000 | 1.600 | 4.200 |
| R13 | SendMessageTimeoutW(WM_NULL) round trip to the loop with the control window | 1000 | 9.935 | 7.700 | 34.800 | 118.400 |
| R14 | keyboard_hook_callback, unbound A down and up every 1 ms, hook watchdog ticking | 2000 | 0.339 | 0.200 | 3.100 | 8.500 |
| R14c | R14 with no watchdog: same pacing, same post to a queue nobody reads | 2000 | 0.354 | 0.200 | 4.200 | 8.300 |
| R15 | post + peek + dispatch of one message whose procedure reads raw input (rejected design) | 2000 | 2.977 | 2.400 | 7.400 | 171.300 |
| R16 | keyboard_hook_callback, A key-down that wakes the idle hook watchdog | 1000 | 1.654 | 1.600 | 5.200 | 10.300 |
| R17t | GetTickCount, per call (mean of 1000 per sample) | 2000 | 0.001 | 0.001 | 0.002 | 0.018 |
| R17a | GetAsyncKeyState(VK_F13), per call (mean of 1000 per sample) | 2000 | 0.460 | 0.416 | 1.038 | 1.370 |
| R18 | the main thread's read of the modifiers between key events (MainState::resync_if_due) | 2000 | 3.764 | 3.400 | 5.000 | 249.800 |
| R19 | keyboard_hook_callback, unbound A down and up, 50 bindings | 2000 | 0.232 | 0.300 | 0.400 | 4.600 |
| R19 (key-down samples) | keyboard_hook_callback, unbound A down and up, 50 bindings | 1000 | 0.322 | 0.300 | 0.400 | 4.600 |
| R19b | keyboard_hook_callback, F5 key-down whose binding wins, 50 bindings | 2000 | 0.433 | 0.400 | 0.700 | 11.000 |
| R19c | keyboard_hook_callback, F9 key-down of a pending chord, 50 bindings | 2000 | 0.343 | 0.300 | 0.400 | 0.800 |
| R19w | keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions | 2000 | 0.228 | 0.200 | 0.400 | 0.500 |
| R19w (key-down samples) | keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions | 1000 | 0.320 | 0.300 | 0.400 | 0.500 |
| R19e | Engine::on_key, typing script, 50 bindings (mean of 1000 events per sample) | 2000 | 0.119 | 0.117 | 0.202 | 0.223 |
| R20 | Engine::on_key, sequence start and completion (mean of 1000 events per sample) | 2000 | 0.073 | 0.071 | 0.124 | 0.145 |
| R17c | GetClassWord(GCW_ATOM) of the foreground window, per call (mean of 1000 per sample) | 2000 | 0.008 | 0.008 | 0.011 | 0.035 |
| R17g | focus_window_of(the foreground window): GetWindowThreadProcessId + GetGUIThreadInfo, per call (mean of 1000 per sample) | 2000 | 0.329 | 0.293 | 0.952 | 2.080 |
| R17f | GetForegroundWindow, per call (mean of 1000 per sample) | 2000 | 0.002 | 0.002 | 0.002 | 0.023 |
| R17p | PostMessageW to the bench's own message-only window, drained outside the timing | 2000 | 0.955 | 0.900 | 1.000 | 5.100 |
| R27 | keyboard_hook_callback, F13 key-down bound to Text, queued for a recording executor | 2000 | 4.153 | 3.000 | 25.900 | 196.100 |
| R27l | R27 with Launch(exe: "no-such.exe"), its twin | 2000 | 3.583 | 2.800 | 19.900 | 147.600 |
| R28 | keyboard_hook_callback, F13 key-down bound to Paste, queued for a recording executor that drops it behind a waiting Paste (fake clipboard and desk) | 2000 | 2.847 | 2.100 | 16.200 | 137.700 |
