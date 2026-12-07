
### p3-3.5 tester parent 7b107c0 run 1

| Row | What | n | mean us | p50 us | p99 us | max us |
|---|---|---|---|---|---|---|
| R1 | Engine::on_key, typing script | 50000 | 0.049 | 0.000 | 0.100 | 19.300 |
| R2 | Engine::on_key, Tap/Hold and Hold presses | 10000 | 0.097 | 0.100 | 0.200 | 1.100 |
| R3 | Engine::on_timer, armed Holds | 10000 | 0.064 | 0.100 | 0.100 | 2.200 |
| R4 | keyboard_hook_callback, F13 DoNothing + A unbound | 10000 | 0.292 | 0.200 | 0.600 | 38.600 |
| R5 | keyboard_hook_callback, F13 Hold(50) key-down | 200 | 0.241 | 0.200 | 0.300 | 4.900 |
| R6/5 | Hold(5) lateness | 10 | 213.160 | 151.000 | 452.700 | 452.700 |
| R6/20 | Hold(20) lateness | 10 | 322.740 | 287.700 | 545.300 | 545.300 |
| R6/50 | Hold(50) lateness | 10 | 373.560 | 353.400 | 642.500 | 642.500 |
| R6/200 | Hold(200) lateness | 10 | 341.560 | 319.300 | 594.900 | 594.900 |
| R7 | SendMessageTimeoutW(WM_NULL) round trip to the loop | 1000 | 16.976 | 14.200 | 43.100 | 660.600 |
| R9 | keyboard_hook_callback, F13 key-down, when: AppEquals (no match) | 2000 | 0.158 | 0.100 | 0.200 | 8.900 |
| R10 | keyboard_hook_callback, F13 key-down, when: TitleContains (no match) | 2000 | 0.300 | 0.300 | 0.400 | 8.400 |
| R11 | keyboard_hook_callback, key-up of a swallowed F13 | 2000 | 0.966 | 0.800 | 5.400 | 50.400 |
| R12 | keyboard_hook_callback, unbound A down and up | 2000 | 0.208 | 0.200 | 0.300 | 0.800 |
| R12m | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl down | 2000 | 0.836 | 0.800 | 1.200 | 18.800 |
| R12m2 | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl and LShift down | 2000 | 1.571 | 1.400 | 1.800 | 46.800 |
| R13 | SendMessageTimeoutW(WM_NULL) round trip to the loop with the control window | 1000 | 18.417 | 17.300 | 51.200 | 190.800 |
| R14 | keyboard_hook_callback, unbound A down and up every 1 ms, hook watchdog ticking | 2000 | 0.398 | 0.200 | 3.100 | 9.700 |
| R14c | R14 with no watchdog: same pacing, same post to a queue nobody reads | 2000 | 0.465 | 0.200 | 4.900 | 10.600 |
| R15 | post + peek + dispatch of one message whose procedure reads raw input (rejected design) | 2000 | 3.088 | 2.600 | 4.200 | 45.400 |
| R16 | keyboard_hook_callback, A key-down that wakes the idle hook watchdog | 1000 | 1.866 | 1.600 | 7.800 | 14.100 |
| R17t | GetTickCount, per call (mean of 1000 per sample) | 2000 | 0.001 | 0.001 | 0.001 | 0.005 |
| R17a | GetAsyncKeyState(VK_F13), per call (mean of 1000 per sample) | 2000 | 0.443 | 0.415 | 0.827 | 1.401 |
| R18 | the main thread's read of the modifiers between key events (MainState::resync_if_due) | 2000 | 3.492 | 3.500 | 4.200 | 7.800 |
| R17c | GetClassWord(GCW_ATOM) of the foreground window, per call (mean of 1000 per sample) | 2000 | 0.008 | 0.008 | 0.011 | 0.013 |
| R17g | focus_window_of(the foreground window): GetWindowThreadProcessId + GetGUIThreadInfo, per call (mean of 1000 per sample) | 2000 | 0.325 | 0.295 | 0.788 | 7.487 |
| R27 | keyboard_hook_callback, F13 key-down bound to Text, queued for a recording executor | 2000 | 3.437 | 2.900 | 12.900 | 38.600 |
| R27l | R27 with Launch(exe: "no-such.exe"), its twin | 2000 | 3.326 | 2.800 | 8.700 | 31.400 |
| R28 | keyboard_hook_callback, F13 key-down bound to Paste, queued for a recording executor that drops it behind a waiting Paste (fake clipboard and desk) | 2000 | 2.947 | 2.200 | 11.600 | 63.500 |

### p3-3.5 tester parent 7b107c0 run 2

| Row | What | n | mean us | p50 us | p99 us | max us |
|---|---|---|---|---|---|---|
| R1 | Engine::on_key, typing script | 50000 | 0.048 | 0.000 | 0.100 | 16.000 |
| R2 | Engine::on_key, Tap/Hold and Hold presses | 10000 | 0.093 | 0.100 | 0.200 | 1.400 |
| R3 | Engine::on_timer, armed Holds | 10000 | 0.056 | 0.100 | 0.100 | 1.700 |
| R4 | keyboard_hook_callback, F13 DoNothing + A unbound | 10000 | 0.263 | 0.200 | 0.600 | 12.700 |
| R5 | keyboard_hook_callback, F13 Hold(50) key-down | 200 | 0.233 | 0.200 | 0.300 | 3.200 |
| R6/5 | Hold(5) lateness | 10 | 269.910 | 263.500 | 478.200 | 478.200 |
| R6/20 | Hold(20) lateness | 10 | 298.950 | 248.900 | 500.000 | 500.000 |
| R6/50 | Hold(50) lateness | 10 | 416.170 | 457.400 | 533.400 | 533.400 |
| R6/200 | Hold(200) lateness | 10 | 321.540 | 301.800 | 485.200 | 485.200 |
| R7 | SendMessageTimeoutW(WM_NULL) round trip to the loop | 1000 | 9.959 | 8.400 | 27.700 | 229.900 |
| R9 | keyboard_hook_callback, F13 key-down, when: AppEquals (no match) | 2000 | 0.149 | 0.100 | 0.200 | 5.200 |
| R10 | keyboard_hook_callback, F13 key-down, when: TitleContains (no match) | 2000 | 0.290 | 0.300 | 0.300 | 5.800 |
| R11 | keyboard_hook_callback, key-up of a swallowed F13 | 2000 | 0.573 | 0.600 | 0.600 | 2.100 |
| R12 | keyboard_hook_callback, unbound A down and up | 2000 | 0.138 | 0.100 | 0.200 | 0.400 |
| R12m | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl down | 2000 | 0.553 | 0.600 | 0.600 | 3.700 |
| R12m2 | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl and LShift down | 2000 | 0.958 | 1.000 | 1.000 | 4.400 |
| R13 | SendMessageTimeoutW(WM_NULL) round trip to the loop with the control window | 1000 | 12.189 | 11.200 | 47.300 | 160.900 |
| R14 | keyboard_hook_callback, unbound A down and up every 1 ms, hook watchdog ticking | 2000 | 0.275 | 0.200 | 2.200 | 8.400 |
| R14c | R14 with no watchdog: same pacing, same post to a queue nobody reads | 2000 | 0.247 | 0.200 | 1.600 | 7.700 |
| R15 | post + peek + dispatch of one message whose procedure reads raw input (rejected design) | 2000 | 2.457 | 2.400 | 2.500 | 10.400 |
| R16 | keyboard_hook_callback, A key-down that wakes the idle hook watchdog | 1000 | 1.694 | 1.500 | 5.000 | 8.800 |
| R17t | GetTickCount, per call (mean of 1000 per sample) | 2000 | 0.001 | 0.001 | 0.001 | 0.006 |
| R17a | GetAsyncKeyState(VK_F13), per call (mean of 1000 per sample) | 2000 | 0.430 | 0.412 | 0.871 | 1.269 |
| R18 | the main thread's read of the modifiers between key events (MainState::resync_if_due) | 2000 | 3.435 | 3.400 | 3.500 | 6.700 |
| R17c | GetClassWord(GCW_ATOM) of the foreground window, per call (mean of 1000 per sample) | 2000 | 0.009 | 0.008 | 0.011 | 0.018 |
| R17g | focus_window_of(the foreground window): GetWindowThreadProcessId + GetGUIThreadInfo, per call (mean of 1000 per sample) | 2000 | 0.307 | 0.292 | 0.697 | 1.206 |
| R27 | keyboard_hook_callback, F13 key-down bound to Text, queued for a recording executor | 2000 | 3.332 | 3.100 | 6.700 | 49.300 |
| R27l | R27 with Launch(exe: "no-such.exe"), its twin | 2000 | 3.678 | 2.800 | 11.500 | 48.300 |
| R28 | keyboard_hook_callback, F13 key-down bound to Paste, queued for a recording executor that drops it behind a waiting Paste (fake clipboard and desk) | 2000 | 2.462 | 2.100 | 5.900 | 46.300 |

### p3-3.5 tester parent 7b107c0 run 3

| Row | What | n | mean us | p50 us | p99 us | max us |
|---|---|---|---|---|---|---|
| R1 | Engine::on_key, typing script | 50000 | 0.049 | 0.000 | 0.100 | 15.800 |
| R2 | Engine::on_key, Tap/Hold and Hold presses | 10000 | 0.094 | 0.100 | 0.200 | 1.100 |
| R3 | Engine::on_timer, armed Holds | 10000 | 0.056 | 0.100 | 0.100 | 1.400 |
| R4 | keyboard_hook_callback, F13 DoNothing + A unbound | 10000 | 0.333 | 0.200 | 1.200 | 94.800 |
| R5 | keyboard_hook_callback, F13 Hold(50) key-down | 200 | 0.238 | 0.200 | 0.300 | 5.600 |
| R6/5 | Hold(5) lateness | 10 | 165.440 | 163.800 | 353.200 | 353.200 |
| R6/20 | Hold(20) lateness | 10 | 406.390 | 326.900 | 960.500 | 960.500 |
| R6/50 | Hold(50) lateness | 10 | 326.130 | 339.200 | 520.200 | 520.200 |
| R6/200 | Hold(200) lateness | 10 | 409.330 | 369.800 | 660.500 | 660.500 |
| R7 | SendMessageTimeoutW(WM_NULL) round trip to the loop | 1000 | 9.067 | 8.000 | 20.600 | 54.400 |
| R9 | keyboard_hook_callback, F13 key-down, when: AppEquals (no match) | 2000 | 0.289 | 0.300 | 0.300 | 6.900 |
| R10 | keyboard_hook_callback, F13 key-down, when: TitleContains (no match) | 2000 | 0.315 | 0.300 | 0.600 | 12.100 |
| R11 | keyboard_hook_callback, key-up of a swallowed F13 | 2000 | 0.573 | 0.600 | 0.600 | 5.100 |
| R12 | keyboard_hook_callback, unbound A down and up | 2000 | 0.135 | 0.100 | 0.200 | 0.300 |
| R12m | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl down | 2000 | 0.731 | 0.600 | 9.600 | 53.000 |
| R12m2 | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl and LShift down | 2000 | 0.985 | 1.000 | 1.000 | 13.200 |
| R13 | SendMessageTimeoutW(WM_NULL) round trip to the loop with the control window | 1000 | 12.179 | 11.300 | 29.400 | 160.400 |
| R14 | keyboard_hook_callback, unbound A down and up every 1 ms, hook watchdog ticking | 2000 | 0.268 | 0.200 | 1.800 | 8.500 |
| R14c | R14 with no watchdog: same pacing, same post to a queue nobody reads | 2000 | 0.275 | 0.200 | 1.400 | 8.400 |
| R15 | post + peek + dispatch of one message whose procedure reads raw input (rejected design) | 2000 | 2.590 | 2.400 | 3.100 | 94.700 |
| R16 | keyboard_hook_callback, A key-down that wakes the idle hook watchdog | 1000 | 1.548 | 1.500 | 3.900 | 5.100 |
| R17t | GetTickCount, per call (mean of 1000 per sample) | 2000 | 0.001 | 0.001 | 0.001 | 0.004 |
| R17a | GetAsyncKeyState(VK_F13), per call (mean of 1000 per sample) | 2000 | 0.445 | 0.412 | 0.914 | 1.648 |
| R18 | the main thread's read of the modifiers between key events (MainState::resync_if_due) | 2000 | 4.225 | 4.200 | 5.500 | 237.000 |
| R17c | GetClassWord(GCW_ATOM) of the foreground window, per call (mean of 1000 per sample) | 2000 | 0.011 | 0.011 | 0.015 | 0.024 |
| R17g | focus_window_of(the foreground window): GetWindowThreadProcessId + GetGUIThreadInfo, per call (mean of 1000 per sample) | 2000 | 0.309 | 0.292 | 0.629 | 0.916 |
| R27 | keyboard_hook_callback, F13 key-down bound to Text, queued for a recording executor | 2000 | 3.371 | 2.700 | 9.400 | 62.400 |
| R27l | R27 with Launch(exe: "no-such.exe"), its twin | 2000 | 3.326 | 2.800 | 8.900 | 69.900 |
| R28 | keyboard_hook_callback, F13 key-down bound to Paste, queued for a recording executor that drops it behind a waiting Paste (fake clipboard and desk) | 2000 | 2.700 | 2.100 | 6.400 | 68.100 |
