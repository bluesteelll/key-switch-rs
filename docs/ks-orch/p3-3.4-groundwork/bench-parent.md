
### P1

| Row | What | n | mean us | p50 us | p99 us | max us |
|---|---|---|---|---|---|---|
| R1 | Engine::on_key, typing script | 50000 | 0.071 | 0.100 | 0.200 | 18.600 |
| R2 | Engine::on_key, Tap/Hold and Hold presses | 10000 | 0.103 | 0.100 | 0.300 | 5.400 |
| R3 | Engine::on_timer, armed Holds | 10000 | 0.065 | 0.100 | 0.100 | 1.900 |
| R4 | keyboard_hook_callback, F13 DoNothing + A unbound | 10000 | 0.286 | 0.200 | 0.800 | 14.100 |
| R5 | keyboard_hook_callback, F13 Hold(50) key-down | 200 | 0.240 | 0.200 | 0.300 | 5.800 |
| R6/5 | Hold(5) lateness | 10 | 315.990 | 248.700 | 580.300 | 580.300 |
| R6/20 | Hold(20) lateness | 10 | 331.860 | 328.800 | 560.600 | 560.600 |
| R6/50 | Hold(50) lateness | 10 | 340.810 | 398.200 | 496.300 | 496.300 |
| R6/200 | Hold(200) lateness | 10 | 356.400 | 299.100 | 555.000 | 555.000 |
| R7 | SendMessageTimeoutW(WM_NULL) round trip to the loop | 1000 | 13.237 | 10.700 | 59.200 | 135.900 |
| R9 | keyboard_hook_callback, F13 key-down, when: AppEquals (no match) | 2000 | 0.147 | 0.100 | 0.200 | 5.600 |
| R10 | keyboard_hook_callback, F13 key-down, when: TitleContains (no match) | 2000 | 0.245 | 0.200 | 0.300 | 8.000 |
| R11 | keyboard_hook_callback, key-up of a swallowed F13 | 2000 | 0.721 | 0.600 | 1.500 | 31.600 |
| R12 | keyboard_hook_callback, unbound A down and up | 2000 | 0.140 | 0.100 | 0.200 | 0.700 |
| R12m | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl down | 2000 | 0.574 | 0.600 | 0.700 | 6.800 |
| R12m2 | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl and LShift down | 2000 | 1.122 | 1.000 | 1.500 | 48.500 |
| R13 | SendMessageTimeoutW(WM_NULL) round trip to the loop with the control window | 1000 | 14.242 | 11.400 | 62.600 | 150.700 |
| R14 | keyboard_hook_callback, unbound A down and up every 1 ms, hook watchdog ticking | 2000 | 0.728 | 0.700 | 2.500 | 4.800 |
| R14c | R14 with no watchdog: same pacing, same post to a queue nobody reads | 2000 | 0.730 | 0.600 | 2.400 | 4.500 |
| R15 | post + peek + dispatch of one message whose procedure reads raw input (rejected design) | 2000 | 3.190 | 3.200 | 7.700 | 44.900 |
| R16 | keyboard_hook_callback, A key-down that wakes the idle hook watchdog | 1000 | 2.811 | 2.600 | 5.300 | 60.400 |
| R17t | GetTickCount, per call (mean of 1000 per sample) | 2000 | 0.001 | 0.001 | 0.001 | 0.007 |
| R17a | GetAsyncKeyState(VK_F13), per call (mean of 1000 per sample) | 2000 | 0.496 | 0.440 | 1.098 | 2.211 |
| R18 | the main thread's read of the modifiers between key events (MainState::resync_if_due) | 2000 | 4.850 | 3.700 | 30.400 | 192.700 |
| R19 | keyboard_hook_callback, unbound A down and up, 50 bindings | 2000 | 0.265 | 0.300 | 0.600 | 5.700 |
| R19b | keyboard_hook_callback, F5 key-down whose binding wins, 50 bindings | 2000 | 0.530 | 0.500 | 1.200 | 6.000 |
| R19c | keyboard_hook_callback, F9 key-down of a pending chord, 50 bindings | 2000 | 0.390 | 0.400 | 0.900 | 4.000 |
| R19w | keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions | 2000 | 0.403 | 0.300 | 1.000 | 3.300 |
| R19e | Engine::on_key, typing script, 50 bindings (mean of 1000 events per sample) | 2000 | 0.175 | 0.178 | 0.236 | 0.261 |
| R17c | GetClassWord(GCW_ATOM) of the foreground window, per call (mean of 1000 per sample) | 2000 | 0.009 | 0.008 | 0.011 | 0.029 |
| R17g | focus_window_of(the foreground window): GetWindowThreadProcessId + GetGUIThreadInfo, per call (mean of 1000 per sample) | 2000 | 0.367 | 0.318 | 0.981 | 2.182 |
| R17f | GetForegroundWindow, per call (mean of 1000 per sample) | 2000 | 0.002 | 0.002 | 0.004 | 0.012 |
| R17p | PostMessageW to the bench's own message-only window, drained outside the timing | 2000 | 1.017 | 0.900 | 1.400 | 51.500 |
| R27 | keyboard_hook_callback, F13 key-down bound to Text, queued for a recording executor | 2000 | 4.654 | 3.300 | 23.700 | 145.800 |
| R27l | R27 with Launch(exe: "no-such.exe"), its twin | 2000 | 4.919 | 3.400 | 28.100 | 107.400 |
| R28 | keyboard_hook_callback, F13 key-down bound to Paste, queued for a recording executor that drops it behind a waiting Paste (fake clipboard and desk) | 2000 | 3.585 | 2.500 | 20.000 | 125.600 |

### P2

| Row | What | n | mean us | p50 us | p99 us | max us |
|---|---|---|---|---|---|---|
| R1 | Engine::on_key, typing script | 50000 | 0.057 | 0.100 | 0.200 | 19.400 |
| R2 | Engine::on_key, Tap/Hold and Hold presses | 10000 | 0.096 | 0.100 | 0.200 | 1.800 |
| R3 | Engine::on_timer, armed Holds | 10000 | 0.065 | 0.100 | 0.100 | 5.500 |
| R4 | keyboard_hook_callback, F13 DoNothing + A unbound | 10000 | 0.353 | 0.200 | 0.900 | 69.100 |
| R5 | keyboard_hook_callback, F13 Hold(50) key-down | 200 | 0.312 | 0.200 | 1.800 | 13.000 |
| R6/5 | Hold(5) lateness | 10 | 376.400 | 193.100 | 887.300 | 887.300 |
| R6/20 | Hold(20) lateness | 10 | 391.960 | 372.200 | 647.500 | 647.500 |
| R6/50 | Hold(50) lateness | 10 | 405.320 | 432.600 | 558.500 | 558.500 |
| R6/200 | Hold(200) lateness | 10 | 297.640 | 257.400 | 473.300 | 473.300 |
| R7 | SendMessageTimeoutW(WM_NULL) round trip to the loop | 1000 | 15.526 | 11.700 | 89.900 | 194.500 |
| R9 | keyboard_hook_callback, F13 key-down, when: AppEquals (no match) | 2000 | 0.152 | 0.100 | 0.200 | 6.600 |
| R10 | keyboard_hook_callback, F13 key-down, when: TitleContains (no match) | 2000 | 0.251 | 0.200 | 0.300 | 7.400 |
| R11 | keyboard_hook_callback, key-up of a swallowed F13 | 2000 | 0.695 | 0.600 | 1.100 | 26.200 |
| R12 | keyboard_hook_callback, unbound A down and up | 2000 | 0.143 | 0.100 | 0.200 | 0.600 |
| R12m | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl down | 2000 | 1.006 | 0.600 | 14.500 | 230.100 |
| R12m2 | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl and LShift down | 2000 | 1.397 | 1.000 | 22.100 | 44.600 |
| R13 | SendMessageTimeoutW(WM_NULL) round trip to the loop with the control window | 1000 | 15.849 | 11.700 | 99.800 | 168.800 |
| R14 | keyboard_hook_callback, unbound A down and up every 1 ms, hook watchdog ticking | 2000 | 0.917 | 0.800 | 3.600 | 7.100 |
| R14c | R14 with no watchdog: same pacing, same post to a queue nobody reads | 2000 | 0.914 | 0.800 | 3.200 | 5.600 |
| R15 | post + peek + dispatch of one message whose procedure reads raw input (rejected design) | 2000 | 2.966 | 2.400 | 9.900 | 112.000 |
| R16 | keyboard_hook_callback, A key-down that wakes the idle hook watchdog | 1000 | 2.053 | 1.600 | 5.500 | 8.600 |
| R17t | GetTickCount, per call (mean of 1000 per sample) | 2000 | 0.001 | 0.001 | 0.001 | 0.016 |
| R17a | GetAsyncKeyState(VK_F13), per call (mean of 1000 per sample) | 2000 | 0.447 | 0.419 | 0.997 | 2.412 |
| R18 | the main thread's read of the modifiers between key events (MainState::resync_if_due) | 2000 | 3.760 | 3.400 | 4.900 | 208.600 |
| R19 | keyboard_hook_callback, unbound A down and up, 50 bindings | 2000 | 0.245 | 0.300 | 0.400 | 6.400 |
| R19b | keyboard_hook_callback, F5 key-down whose binding wins, 50 bindings | 2000 | 0.463 | 0.400 | 0.800 | 6.200 |
| R19c | keyboard_hook_callback, F9 key-down of a pending chord, 50 bindings | 2000 | 0.365 | 0.400 | 0.600 | 3.100 |
| R19w | keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions | 2000 | 0.379 | 0.300 | 0.700 | 4.100 |
| R19e | Engine::on_key, typing script, 50 bindings (mean of 1000 events per sample) | 2000 | 0.128 | 0.123 | 0.217 | 0.237 |
| R17c | GetClassWord(GCW_ATOM) of the foreground window, per call (mean of 1000 per sample) | 2000 | 0.009 | 0.009 | 0.010 | 0.018 |
| R17g | focus_window_of(the foreground window): GetWindowThreadProcessId + GetGUIThreadInfo, per call (mean of 1000 per sample) | 2000 | 0.324 | 0.303 | 0.809 | 1.699 |
| R17f | GetForegroundWindow, per call (mean of 1000 per sample) | 2000 | 0.002 | 0.002 | 0.004 | 0.007 |
| R17p | PostMessageW to the bench's own message-only window, drained outside the timing | 2000 | 1.005 | 1.000 | 1.400 | 3.800 |
| R27 | keyboard_hook_callback, F13 key-down bound to Text, queued for a recording executor | 2000 | 4.061 | 3.300 | 17.200 | 121.600 |
| R27l | R27 with Launch(exe: "no-such.exe"), its twin | 2000 | 3.538 | 2.900 | 17.000 | 86.900 |
| R28 | keyboard_hook_callback, F13 key-down bound to Paste, queued for a recording executor that drops it behind a waiting Paste (fake clipboard and desk) | 2000 | 3.043 | 2.500 | 13.600 | 113.800 |

### P3

| Row | What | n | mean us | p50 us | p99 us | max us |
|---|---|---|---|---|---|---|
| R1 | Engine::on_key, typing script | 50000 | 0.053 | 0.100 | 0.200 | 19.300 |
| R2 | Engine::on_key, Tap/Hold and Hold presses | 10000 | 0.090 | 0.100 | 0.200 | 1.400 |
| R3 | Engine::on_timer, armed Holds | 10000 | 0.058 | 0.100 | 0.100 | 2.200 |
| R4 | keyboard_hook_callback, F13 DoNothing + A unbound | 10000 | 0.352 | 0.200 | 0.900 | 67.600 |
| R5 | keyboard_hook_callback, F13 Hold(50) key-down | 200 | 0.251 | 0.200 | 0.400 | 8.500 |
| R6/5 | Hold(5) lateness | 10 | 408.460 | 222.900 | 960.800 | 960.800 |
| R6/20 | Hold(20) lateness | 10 | 434.380 | 458.600 | 557.900 | 557.900 |
| R6/50 | Hold(50) lateness | 10 | 340.830 | 280.000 | 538.400 | 538.400 |
| R6/200 | Hold(200) lateness | 10 | 249.390 | 233.100 | 420.000 | 420.000 |
| R7 | SendMessageTimeoutW(WM_NULL) round trip to the loop | 1000 | 20.824 | 15.100 | 142.800 | 319.000 |
| R9 | keyboard_hook_callback, F13 key-down, when: AppEquals (no match) | 2000 | 0.153 | 0.100 | 0.200 | 7.500 |
| R10 | keyboard_hook_callback, F13 key-down, when: TitleContains (no match) | 2000 | 0.255 | 0.200 | 0.400 | 9.000 |
| R11 | keyboard_hook_callback, key-up of a swallowed F13 | 2000 | 0.676 | 0.600 | 1.000 | 17.600 |
| R12 | keyboard_hook_callback, unbound A down and up | 2000 | 0.145 | 0.100 | 0.200 | 0.700 |
| R12m | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl down | 2000 | 0.662 | 0.600 | 1.000 | 31.400 |
| R12m2 | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl and LShift down | 2000 | 1.260 | 1.000 | 1.800 | 72.600 |
| R13 | SendMessageTimeoutW(WM_NULL) round trip to the loop with the control window | 1000 | 18.822 | 13.700 | 97.700 | 208.500 |
| R14 | keyboard_hook_callback, unbound A down and up every 1 ms, hook watchdog ticking | 2000 | 2.260 | 1.200 | 13.400 | 166.300 |
| R14c | R14 with no watchdog: same pacing, same post to a queue nobody reads | 2000 | 2.839 | 1.400 | 14.000 | 258.200 |
| R15 | post + peek + dispatch of one message whose procedure reads raw input (rejected design) | 2000 | 5.110 | 3.500 | 56.600 | 213.600 |
| R16 | keyboard_hook_callback, A key-down that wakes the idle hook watchdog | 1000 | 2.778 | 1.800 | 8.800 | 25.400 |
| R17t | GetTickCount, per call (mean of 1000 per sample) | 2000 | 0.001 | 0.001 | 0.001 | 0.143 |
| R17a | GetAsyncKeyState(VK_F13), per call (mean of 1000 per sample) | 2000 | 0.625 | 0.594 | 1.519 | 2.861 |
| R18 | the main thread's read of the modifiers between key events (MainState::resync_if_due) | 2000 | 5.010 | 4.600 | 5.900 | 172.000 |
| R19 | keyboard_hook_callback, unbound A down and up, 50 bindings | 2000 | 0.381 | 0.500 | 0.600 | 6.900 |
| R19b | keyboard_hook_callback, F5 key-down whose binding wins, 50 bindings | 2000 | 0.698 | 0.700 | 1.000 | 4.600 |
| R19c | keyboard_hook_callback, F9 key-down of a pending chord, 50 bindings | 2000 | 0.546 | 0.600 | 0.800 | 7.400 |
| R19w | keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions | 2000 | 0.484 | 0.600 | 1.400 | 14.900 |
| R19e | Engine::on_key, typing script, 50 bindings (mean of 1000 events per sample) | 2000 | 0.181 | 0.157 | 0.285 | 3.906 |
| R17c | GetClassWord(GCW_ATOM) of the foreground window, per call (mean of 1000 per sample) | 2000 | 0.010 | 0.009 | 0.014 | 0.443 |
| R17g | focus_window_of(the foreground window): GetWindowThreadProcessId + GetGUIThreadInfo, per call (mean of 1000 per sample) | 2000 | 0.447 | 0.411 | 1.268 | 4.184 |
| R17f | GetForegroundWindow, per call (mean of 1000 per sample) | 2000 | 0.003 | 0.003 | 0.004 | 0.017 |
| R17p | PostMessageW to the bench's own message-only window, drained outside the timing | 2000 | 1.519 | 1.400 | 2.100 | 61.000 |
| R27 | keyboard_hook_callback, F13 key-down bound to Text, queued for a recording executor | 2000 | 5.047 | 4.600 | 19.100 | 94.900 |
| R27l | R27 with Launch(exe: "no-such.exe"), its twin | 2000 | 5.946 | 3.900 | 45.000 | 204.300 |
| R28 | keyboard_hook_callback, F13 key-down bound to Paste, queued for a recording executor that drops it behind a waiting Paste (fake clipboard and desk) | 2000 | 5.659 | 4.200 | 43.100 | 110.900 |

### PL

| Row | What | n | mean us | p50 us | p99 us | max us |
|---|---|---|---|---|---|---|
| R1 | Engine::on_key, typing script | 50000 | 0.053 | 0.100 | 0.200 | 19.300 |
| R2 | Engine::on_key, Tap/Hold and Hold presses | 10000 | 0.085 | 0.100 | 0.200 | 1.600 |
| R3 | Engine::on_timer, armed Holds | 10000 | 0.060 | 0.100 | 0.100 | 2.000 |
| R4 | keyboard_hook_callback, F13 DoNothing + A unbound | 10000 | 0.309 | 0.200 | 0.800 | 64.800 |
| R5 | keyboard_hook_callback, F13 Hold(50) key-down | 200 | 0.283 | 0.200 | 0.800 | 12.100 |
| R6/5 | Hold(5) lateness | 10 | 879.290 | 278.800 | 5205.700 | 5205.700 |
| R6/20 | Hold(20) lateness | 10 | 366.070 | 382.200 | 548.900 | 548.900 |
| R6/50 | Hold(50) lateness | 10 | 231.470 | 197.100 | 466.200 | 466.200 |
| R6/200 | Hold(200) lateness | 10 | 315.300 | 290.900 | 529.500 | 529.500 |
| R7 | SendMessageTimeoutW(WM_NULL) round trip to the loop | 1000 | 23.016 | 19.200 | 115.000 | 209.800 |
| R8/normal | one-way delivery under load, loop at NORMAL | 300 | 30.398 | 13.100 | 317.400 | 786.300 |
| R8/highest | one-way delivery under load, loop at HIGHEST | 300 | 22.524 | 12.500 | 234.900 | 249.300 |
| R8/normal-rt | round trip under load, loop at NORMAL | 300 | 41.488 | 20.200 | 359.700 | 793.800 |
| R8/highest-rt | round trip under load, loop at HIGHEST | 300 | 33.902 | 20.200 | 292.600 | 423.800 |
| R9 | keyboard_hook_callback, F13 key-down, when: AppEquals (no match) | 2000 | 0.186 | 0.200 | 0.300 | 18.900 |
| R10 | keyboard_hook_callback, F13 key-down, when: TitleContains (no match) | 2000 | 0.355 | 0.300 | 0.600 | 27.400 |
| R11 | keyboard_hook_callback, key-up of a swallowed F13 | 2000 | 0.982 | 0.700 | 2.400 | 56.200 |
| R12 | keyboard_hook_callback, unbound A down and up | 2000 | 0.163 | 0.200 | 0.300 | 22.100 |
| R12m | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl down | 2000 | 0.747 | 0.700 | 1.100 | 30.400 |
| R12m2 | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl and LShift down | 2000 | 1.235 | 1.200 | 1.800 | 22.000 |
| R13 | SendMessageTimeoutW(WM_NULL) round trip to the loop with the control window | 1000 | 23.322 | 17.100 | 106.000 | 290.600 |
| R14 | keyboard_hook_callback, unbound A down and up every 1 ms, hook watchdog ticking | 2000 | 3.036 | 1.500 | 18.200 | 180.000 |
| R14c | R14 with no watchdog: same pacing, same post to a queue nobody reads | 2000 | 2.738 | 1.400 | 12.700 | 194.400 |
| R15 | post + peek + dispatch of one message whose procedure reads raw input (rejected design) | 2000 | 7.674 | 3.700 | 106.500 | 284.800 |
| R16 | keyboard_hook_callback, A key-down that wakes the idle hook watchdog | 1000 | 2.708 | 1.800 | 9.600 | 26.600 |
| R17t | GetTickCount, per call (mean of 1000 per sample) | 2000 | 0.001 | 0.001 | 0.001 | 0.007 |
| R17a | GetAsyncKeyState(VK_F13), per call (mean of 1000 per sample) | 2000 | 0.628 | 0.585 | 1.593 | 10.106 |
| R18 | the main thread's read of the modifiers between key events (MainState::resync_if_due) | 2000 | 4.878 | 4.900 | 5.600 | 200.900 |
| R19 | keyboard_hook_callback, unbound A down and up, 50 bindings | 2000 | 0.376 | 0.300 | 0.700 | 18.100 |
| R19b | keyboard_hook_callback, F5 key-down whose binding wins, 50 bindings | 2000 | 0.684 | 0.700 | 1.200 | 12.300 |
| R19c | keyboard_hook_callback, F9 key-down of a pending chord, 50 bindings | 2000 | 0.471 | 0.400 | 0.700 | 4.700 |
| R19w | keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions | 2000 | 0.572 | 0.400 | 1.300 | 7.600 |
| R19e | Engine::on_key, typing script, 50 bindings (mean of 1000 events per sample) | 2000 | 0.202 | 0.230 | 0.279 | 0.555 |
| R17c | GetClassWord(GCW_ATOM) of the foreground window, per call (mean of 1000 per sample) | 2000 | 0.011 | 0.010 | 0.019 | 0.147 |
| R17g | focus_window_of(the foreground window): GetWindowThreadProcessId + GetGUIThreadInfo, per call (mean of 1000 per sample) | 2000 | 0.449 | 0.402 | 1.211 | 2.731 |
| R17f | GetForegroundWindow, per call (mean of 1000 per sample) | 2000 | 0.004 | 0.004 | 0.004 | 0.012 |
| R17p | PostMessageW to the bench's own message-only window, drained outside the timing | 2000 | 1.725 | 1.400 | 17.000 | 143.200 |
| R27 | keyboard_hook_callback, F13 key-down bound to Text, queued for a recording executor | 2000 | 5.921 | 3.400 | 49.800 | 317.500 |
| R27l | R27 with Launch(exe: "no-such.exe"), its twin | 2000 | 6.253 | 3.400 | 47.500 | 1352.400 |
| R28 | keyboard_hook_callback, F13 key-down bound to Paste, queued for a recording executor that drops it behind a waiting Paste (fake clipboard and desk) | 2000 | 4.430 | 3.200 | 49.100 | 123.200 |
