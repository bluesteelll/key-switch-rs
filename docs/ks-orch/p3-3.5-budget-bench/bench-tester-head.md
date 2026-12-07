
### p3-3.5 tester HEAD d8daabb run 1

| Row | What | n | mean us | p50 us | p99 us | max us |
|---|---|---|---|---|---|---|
| R1 | Engine::on_key, typing script | 50000 | 0.047 | 0.000 | 0.100 | 18.800 |
| R2 | Engine::on_key, Tap/Hold and Hold presses | 10000 | 0.077 | 0.100 | 0.100 | 2.800 |
| R3 | Engine::on_timer, armed Holds | 10000 | 0.054 | 0.100 | 0.100 | 0.500 |
| R4 | keyboard_hook_callback, F13 DoNothing + A unbound | 10000 | 0.284 | 0.200 | 0.600 | 48.300 |
| R5 | keyboard_hook_callback, F13 Hold(50) key-down | 200 | 0.231 | 0.200 | 0.300 | 4.900 |
| R6/5 | Hold(5) lateness | 10 | 269.400 | 263.800 | 491.500 | 491.500 |
| R6/20 | Hold(20) lateness | 10 | 277.470 | 255.000 | 449.300 | 449.300 |
| R6/50 | Hold(50) lateness | 10 | 387.260 | 412.400 | 579.700 | 579.700 |
| R6/200 | Hold(200) lateness | 10 | 310.640 | 302.600 | 554.200 | 554.200 |
| R7 | SendMessageTimeoutW(WM_NULL) round trip to the loop | 1000 | 9.554 | 9.500 | 19.000 | 27.200 |
| R9 | keyboard_hook_callback, F13 key-down, when: AppEquals (no match) | 2000 | 0.149 | 0.100 | 0.200 | 4.100 |
| R10 | keyboard_hook_callback, F13 key-down, when: TitleContains (no match) | 2000 | 0.290 | 0.300 | 0.400 | 5.300 |
| R11 | keyboard_hook_callback, key-up of a swallowed F13 | 2000 | 0.774 | 0.600 | 7.400 | 41.600 |
| R12 | keyboard_hook_callback, unbound A down and up | 2000 | 0.139 | 0.100 | 0.200 | 1.200 |
| R12m | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl down | 2000 | 0.568 | 0.600 | 0.600 | 0.800 |
| R12m2 | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl and LShift down | 2000 | 0.995 | 1.000 | 1.000 | 1.100 |
| R13 | SendMessageTimeoutW(WM_NULL) round trip to the loop with the control window | 1000 | 11.382 | 11.100 | 21.800 | 112.700 |
| R14 | keyboard_hook_callback, unbound A down and up every 1 ms, hook watchdog ticking | 2000 | 0.255 | 0.200 | 1.600 | 6.800 |
| R14c | R14 with no watchdog: same pacing, same post to a queue nobody reads | 2000 | 0.365 | 0.200 | 1.500 | 7.100 |
| R15 | post + peek + dispatch of one message whose procedure reads raw input (rejected design) | 2000 | 2.462 | 2.400 | 2.900 | 11.100 |
| R16 | keyboard_hook_callback, A key-down that wakes the idle hook watchdog | 1000 | 1.515 | 1.500 | 3.200 | 6.000 |
| R17t | GetTickCount, per call (mean of 1000 per sample) | 2000 | 0.001 | 0.001 | 0.001 | 0.006 |
| R17a | GetAsyncKeyState(VK_F13), per call (mean of 1000 per sample) | 2000 | 0.439 | 0.414 | 0.880 | 1.966 |
| R18 | the main thread's read of the modifiers between key events (MainState::resync_if_due) | 2000 | 3.515 | 3.400 | 4.700 | 15.600 |
| R19 | keyboard_hook_callback, unbound A down and up, 50 bindings | 2000 | 0.250 | 0.300 | 0.400 | 4.800 |
| R19b | keyboard_hook_callback, F5 key-down whose binding wins, 50 bindings | 2000 | 0.454 | 0.400 | 0.500 | 3.200 |
| R19c | keyboard_hook_callback, F9 key-down of a pending chord, 50 bindings | 2000 | 0.370 | 0.400 | 0.400 | 0.600 |
| R19w | keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions | 2000 | 0.409 | 0.200 | 0.700 | 2.000 |
| R19e | Engine::on_key, typing script, 50 bindings (mean of 1000 events per sample) | 2000 | 0.134 | 0.125 | 0.241 | 0.251 |
| R17c | GetClassWord(GCW_ATOM) of the foreground window, per call (mean of 1000 per sample) | 2000 | 0.009 | 0.008 | 0.011 | 0.018 |
| R17g | focus_window_of(the foreground window): GetWindowThreadProcessId + GetGUIThreadInfo, per call (mean of 1000 per sample) | 2000 | 0.309 | 0.292 | 0.753 | 1.556 |
| R17f | GetForegroundWindow, per call (mean of 1000 per sample) | 2000 | 0.002 | 0.002 | 0.002 | 0.013 |
| R17p | PostMessageW to the bench's own message-only window, drained outside the timing | 2000 | 0.960 | 1.000 | 1.300 | 4.700 |
| R27 | keyboard_hook_callback, F13 key-down bound to Text, queued for a recording executor | 2000 | 3.702 | 3.300 | 20.100 | 111.100 |
| R27l | R27 with Launch(exe: "no-such.exe"), its twin | 2000 | 3.035 | 2.700 | 7.400 | 50.300 |
| R28 | keyboard_hook_callback, F13 key-down bound to Paste, queued for a recording executor that drops it behind a waiting Paste (fake clipboard and desk) | 2000 | 2.549 | 2.100 | 7.600 | 92.100 |

### p3-3.5 tester HEAD d8daabb run 2

| Row | What | n | mean us | p50 us | p99 us | max us |
|---|---|---|---|---|---|---|
| R1 | Engine::on_key, typing script | 50000 | 0.047 | 0.000 | 0.100 | 17.000 |
| R2 | Engine::on_key, Tap/Hold and Hold presses | 10000 | 0.074 | 0.100 | 0.100 | 1.300 |
| R3 | Engine::on_timer, armed Holds | 10000 | 0.054 | 0.100 | 0.100 | 0.400 |
| R4 | keyboard_hook_callback, F13 DoNothing + A unbound | 10000 | 0.257 | 0.200 | 0.600 | 10.700 |
| R5 | keyboard_hook_callback, F13 Hold(50) key-down | 200 | 0.217 | 0.200 | 0.300 | 3.000 |
| R6/5 | Hold(5) lateness | 10 | 161.610 | 147.900 | 412.300 | 412.300 |
| R6/20 | Hold(20) lateness | 10 | 293.440 | 251.900 | 621.500 | 621.500 |
| R6/50 | Hold(50) lateness | 10 | 278.730 | 289.400 | 415.700 | 415.700 |
| R6/200 | Hold(200) lateness | 10 | 518.600 | 253.800 | 2391.400 | 2391.400 |
| R7 | SendMessageTimeoutW(WM_NULL) round trip to the loop | 1000 | 9.799 | 9.400 | 23.000 | 67.900 |
| R9 | keyboard_hook_callback, F13 key-down, when: AppEquals (no match) | 2000 | 0.149 | 0.100 | 0.200 | 4.400 |
| R10 | keyboard_hook_callback, F13 key-down, when: TitleContains (no match) | 2000 | 0.295 | 0.300 | 0.400 | 5.200 |
| R11 | keyboard_hook_callback, key-up of a swallowed F13 | 2000 | 0.590 | 0.600 | 0.600 | 4.700 |
| R12 | keyboard_hook_callback, unbound A down and up | 2000 | 0.141 | 0.100 | 0.200 | 1.100 |
| R12m | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl down | 2000 | 0.576 | 0.600 | 0.600 | 3.600 |
| R12m2 | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl and LShift down | 2000 | 1.010 | 1.000 | 1.100 | 2.900 |
| R13 | SendMessageTimeoutW(WM_NULL) round trip to the loop with the control window | 1000 | 10.834 | 10.100 | 23.800 | 150.400 |
| R14 | keyboard_hook_callback, unbound A down and up every 1 ms, hook watchdog ticking | 2000 | 0.227 | 0.200 | 1.400 | 5.800 |
| R14c | R14 with no watchdog: same pacing, same post to a queue nobody reads | 2000 | 0.252 | 0.200 | 1.500 | 5.100 |
| R15 | post + peek + dispatch of one message whose procedure reads raw input (rejected design) | 2000 | 2.512 | 2.500 | 2.800 | 17.400 |
| R16 | keyboard_hook_callback, A key-down that wakes the idle hook watchdog | 1000 | 1.501 | 1.500 | 3.100 | 4.900 |
| R17t | GetTickCount, per call (mean of 1000 per sample) | 2000 | 0.001 | 0.001 | 0.001 | 0.004 |
| R17a | GetAsyncKeyState(VK_F13), per call (mean of 1000 per sample) | 2000 | 0.424 | 0.409 | 0.882 | 1.432 |
| R18 | the main thread's read of the modifiers between key events (MainState::resync_if_due) | 2000 | 3.312 | 3.300 | 3.400 | 8.800 |
| R19 | keyboard_hook_callback, unbound A down and up, 50 bindings | 2000 | 0.238 | 0.300 | 0.400 | 5.500 |
| R19b | keyboard_hook_callback, F5 key-down whose binding wins, 50 bindings | 2000 | 0.450 | 0.400 | 0.800 | 11.000 |
| R19c | keyboard_hook_callback, F9 key-down of a pending chord, 50 bindings | 2000 | 0.379 | 0.400 | 0.600 | 3.700 |
| R19w | keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions | 2000 | 0.407 | 0.200 | 0.700 | 2.100 |
| R19e | Engine::on_key, typing script, 50 bindings (mean of 1000 events per sample) | 2000 | 0.125 | 0.123 | 0.169 | 0.234 |
| R17c | GetClassWord(GCW_ATOM) of the foreground window, per call (mean of 1000 per sample) | 2000 | 0.008 | 0.008 | 0.011 | 0.016 |
| R17g | focus_window_of(the foreground window): GetWindowThreadProcessId + GetGUIThreadInfo, per call (mean of 1000 per sample) | 2000 | 0.306 | 0.291 | 0.722 | 1.759 |
| R17f | GetForegroundWindow, per call (mean of 1000 per sample) | 2000 | 0.002 | 0.002 | 0.004 | 0.019 |
| R17p | PostMessageW to the bench's own message-only window, drained outside the timing | 2000 | 1.156 | 1.000 | 2.000 | 21.200 |
| R27 | keyboard_hook_callback, F13 key-down bound to Text, queued for a recording executor | 2000 | 3.105 | 2.700 | 9.200 | 150.500 |
| R27l | R27 with Launch(exe: "no-such.exe"), its twin | 2000 | 2.872 | 2.700 | 4.900 | 65.100 |
| R28 | keyboard_hook_callback, F13 key-down bound to Paste, queued for a recording executor that drops it behind a waiting Paste (fake clipboard and desk) | 2000 | 2.303 | 2.100 | 4.700 | 55.900 |

### p3-3.5 tester HEAD d8daabb run 3

| Row | What | n | mean us | p50 us | p99 us | max us |
|---|---|---|---|---|---|---|
| R1 | Engine::on_key, typing script | 50000 | 0.048 | 0.000 | 0.100 | 17.300 |
| R2 | Engine::on_key, Tap/Hold and Hold presses | 10000 | 0.079 | 0.100 | 0.100 | 1.400 |
| R3 | Engine::on_timer, armed Holds | 10000 | 0.054 | 0.100 | 0.100 | 3.100 |
| R4 | keyboard_hook_callback, F13 DoNothing + A unbound | 10000 | 0.258 | 0.200 | 0.600 | 13.400 |
| R5 | keyboard_hook_callback, F13 Hold(50) key-down | 200 | 0.217 | 0.200 | 0.300 | 3.100 |
| R6/5 | Hold(5) lateness | 10 | 214.740 | 134.100 | 696.900 | 696.900 |
| R6/20 | Hold(20) lateness | 10 | 355.120 | 312.200 | 577.100 | 577.100 |
| R6/50 | Hold(50) lateness | 10 | 328.510 | 325.600 | 721.900 | 721.900 |
| R6/200 | Hold(200) lateness | 10 | 744.740 | 518.200 | 3347.500 | 3347.500 |
| R7 | SendMessageTimeoutW(WM_NULL) round trip to the loop | 1000 | 9.958 | 9.400 | 25.400 | 227.700 |
| R9 | keyboard_hook_callback, F13 key-down, when: AppEquals (no match) | 2000 | 0.153 | 0.200 | 0.200 | 4.400 |
| R10 | keyboard_hook_callback, F13 key-down, when: TitleContains (no match) | 2000 | 0.293 | 0.300 | 0.400 | 5.400 |
| R11 | keyboard_hook_callback, key-up of a swallowed F13 | 2000 | 0.583 | 0.600 | 0.600 | 2.400 |
| R12 | keyboard_hook_callback, unbound A down and up | 2000 | 0.140 | 0.100 | 0.200 | 1.100 |
| R12m | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl down | 2000 | 0.570 | 0.600 | 0.600 | 0.900 |
| R12m2 | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl and LShift down | 2000 | 0.999 | 1.000 | 1.100 | 3.500 |
| R13 | SendMessageTimeoutW(WM_NULL) round trip to the loop with the control window | 1000 | 10.586 | 9.800 | 21.800 | 131.500 |
| R14 | keyboard_hook_callback, unbound A down and up every 1 ms, hook watchdog ticking | 2000 | 0.233 | 0.200 | 1.100 | 6.300 |
| R14c | R14 with no watchdog: same pacing, same post to a queue nobody reads | 2000 | 0.355 | 0.200 | 2.900 | 12.900 |
| R15 | post + peek + dispatch of one message whose procedure reads raw input (rejected design) | 2000 | 2.473 | 2.500 | 2.600 | 10.800 |
| R16 | keyboard_hook_callback, A key-down that wakes the idle hook watchdog | 1000 | 1.489 | 1.400 | 3.700 | 6.200 |
| R17t | GetTickCount, per call (mean of 1000 per sample) | 2000 | 0.001 | 0.001 | 0.001 | 0.006 |
| R17a | GetAsyncKeyState(VK_F13), per call (mean of 1000 per sample) | 2000 | 0.449 | 0.411 | 0.923 | 2.133 |
| R18 | the main thread's read of the modifiers between key events (MainState::resync_if_due) | 2000 | 3.441 | 3.400 | 3.500 | 6.000 |
| R19 | keyboard_hook_callback, unbound A down and up, 50 bindings | 2000 | 0.244 | 0.300 | 0.400 | 5.300 |
| R19b | keyboard_hook_callback, F5 key-down whose binding wins, 50 bindings | 2000 | 0.553 | 0.500 | 1.200 | 12.700 |
| R19c | keyboard_hook_callback, F9 key-down of a pending chord, 50 bindings | 2000 | 0.378 | 0.400 | 0.700 | 5.500 |
| R19w | keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions | 2000 | 0.402 | 0.300 | 0.700 | 2.300 |
| R19e | Engine::on_key, typing script, 50 bindings (mean of 1000 events per sample) | 2000 | 0.130 | 0.124 | 0.221 | 0.236 |
| R17c | GetClassWord(GCW_ATOM) of the foreground window, per call (mean of 1000 per sample) | 2000 | 0.009 | 0.008 | 0.011 | 0.016 |
| R17g | focus_window_of(the foreground window): GetWindowThreadProcessId + GetGUIThreadInfo, per call (mean of 1000 per sample) | 2000 | 0.305 | 0.292 | 0.668 | 0.940 |
| R17f | GetForegroundWindow, per call (mean of 1000 per sample) | 2000 | 0.002 | 0.002 | 0.002 | 0.004 |
| R17p | PostMessageW to the bench's own message-only window, drained outside the timing | 2000 | 1.017 | 1.000 | 1.000 | 45.000 |
| R27 | keyboard_hook_callback, F13 key-down bound to Text, queued for a recording executor | 2000 | 2.982 | 2.800 | 10.900 | 54.400 |
| R27l | R27 with Launch(exe: "no-such.exe"), its twin | 2000 | 2.935 | 2.900 | 3.700 | 61.200 |
| R28 | keyboard_hook_callback, F13 key-down bound to Paste, queued for a recording executor that drops it behind a waiting Paste (fake clipboard and desk) | 2000 | 2.452 | 2.100 | 5.900 | 47.900 |
