
### p3-3.5 probe run 1 (HEAD a538404)

| Row | What | n | mean us | p50 us | p99 us | max us |
|---|---|---|---|---|---|---|
| R1 | Engine::on_key, typing script | 50000 | 0.050 | 0.000 | 0.100 | 19.700 |
| R2 | Engine::on_key, Tap/Hold and Hold presses | 10000 | 0.082 | 0.100 | 0.200 | 22.000 |
| R3 | Engine::on_timer, armed Holds | 10000 | 0.055 | 0.100 | 0.100 | 0.400 |
| R4 | keyboard_hook_callback, F13 DoNothing + A unbound | 10000 | 0.260 | 0.200 | 0.600 | 10.900 |
| R5 | keyboard_hook_callback, F13 Hold(50) key-down | 200 | 0.211 | 0.200 | 0.300 | 2.800 |
| R6/5 | Hold(5) lateness | 10 | 221.110 | 162.200 | 509.800 | 509.800 |
| R6/20 | Hold(20) lateness | 10 | 365.870 | 388.900 | 552.800 | 552.800 |
| R6/50 | Hold(50) lateness | 10 | 318.650 | 285.000 | 536.300 | 536.300 |
| R6/200 | Hold(200) lateness | 10 | 428.510 | 288.700 | 1165.700 | 1165.700 |
| R7 | SendMessageTimeoutW(WM_NULL) round trip to the loop | 1000 | 8.715 | 8.100 | 15.200 | 25.900 |
| R9 | keyboard_hook_callback, F13 key-down, when: AppEquals (no match) | 2000 | 0.150 | 0.100 | 0.200 | 3.000 |
| R10 | keyboard_hook_callback, F13 key-down, when: TitleContains (no match) | 2000 | 0.293 | 0.300 | 0.300 | 6.200 |
| R11 | keyboard_hook_callback, key-up of a swallowed F13 | 2000 | 0.593 | 0.600 | 0.600 | 6.000 |
| R12 | keyboard_hook_callback, unbound A down and up | 2000 | 0.140 | 0.100 | 0.200 | 0.300 |
| R12m | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl down | 2000 | 0.579 | 0.600 | 0.600 | 0.800 |
| R12m2 | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl and LShift down | 2000 | 1.333 | 1.000 | 2.200 | 259.300 |
| R13 | SendMessageTimeoutW(WM_NULL) round trip to the loop with the control window | 1000 | 9.725 | 9.700 | 17.400 | 145.100 |
| R14 | keyboard_hook_callback, unbound A down and up every 1 ms, hook watchdog ticking | 2000 | 0.219 | 0.200 | 1.500 | 5.100 |
| R14c | R14 with no watchdog: same pacing, same post to a queue nobody reads | 2000 | 0.225 | 0.200 | 1.200 | 6.700 |
| R15 | post + peek + dispatch of one message whose procedure reads raw input (rejected design) | 2000 | 2.471 | 2.500 | 2.600 | 9.100 |
| R16 | keyboard_hook_callback, A key-down that wakes the idle hook watchdog | 1000 | 1.450 | 1.400 | 2.400 | 4.600 |
| R17t | GetTickCount, per call (mean of 1000 per sample) | 2000 | 0.001 | 0.001 | 0.001 | 0.005 |
| R17a | GetAsyncKeyState(VK_F13), per call (mean of 1000 per sample) | 2000 | 0.452 | 0.410 | 0.979 | 1.537 |
| R18 | the main thread's read of the modifiers between key events (MainState::resync_if_due) | 2000 | 3.841 | 3.400 | 4.400 | 192.400 |
| R19 | keyboard_hook_callback, unbound A down and up, 50 bindings | 2000 | 0.357 | 0.400 | 0.600 | 5.600 |
| R19b | keyboard_hook_callback, F5 key-down whose binding wins, 50 bindings | 2000 | 0.527 | 0.500 | 0.900 | 5.500 |
| R19c | keyboard_hook_callback, F9 key-down of a pending chord, 50 bindings | 2000 | 0.362 | 0.400 | 0.400 | 0.600 |
| R19w | keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions | 2000 | 0.418 | 0.200 | 0.800 | 22.100 |
| R19e | Engine::on_key, typing script, 50 bindings (mean of 1000 events per sample) | 2000 | 0.130 | 0.128 | 0.223 | 0.254 |
| R17c | GetClassWord(GCW_ATOM) of the foreground window, per call (mean of 1000 per sample) | 2000 | 0.008 | 0.008 | 0.011 | 0.030 |
| R17g | focus_window_of(the foreground window): GetWindowThreadProcessId + GetGUIThreadInfo, per call (mean of 1000 per sample) | 2000 | 0.305 | 0.291 | 0.640 | 1.573 |
| R17f | GetForegroundWindow, per call (mean of 1000 per sample) | 2000 | 0.002 | 0.002 | 0.004 | 0.008 |
| R17p | PostMessageW to the bench's own message-only window, drained outside the timing | 2000 | 0.968 | 1.000 | 1.100 | 5.900 |
| R27 | keyboard_hook_callback, F13 key-down bound to Text, queued for a recording executor | 2000 | 2.934 | 2.700 | 8.300 | 111.400 |
| R27l | R27 with Launch(exe: "no-such.exe"), its twin | 2000 | 3.154 | 2.800 | 8.800 | 85.400 |
| R28 | keyboard_hook_callback, F13 key-down bound to Paste, queued for a recording executor that drops it behind a waiting Paste (fake clipboard and desk) | 2000 | 2.646 | 2.100 | 7.200 | 120.300 |

### p3-3.5 probe run 2 (HEAD a538404)

| Row | What | n | mean us | p50 us | p99 us | max us |
|---|---|---|---|---|---|---|
| R1 | Engine::on_key, typing script | 50000 | 0.050 | 0.000 | 0.100 | 13.500 |
| R2 | Engine::on_key, Tap/Hold and Hold presses | 10000 | 0.094 | 0.100 | 0.200 | 1.700 |
| R3 | Engine::on_timer, armed Holds | 10000 | 0.056 | 0.100 | 0.100 | 3.300 |
| R4 | keyboard_hook_callback, F13 DoNothing + A unbound | 10000 | 0.273 | 0.200 | 0.600 | 16.600 |
| R5 | keyboard_hook_callback, F13 Hold(50) key-down | 200 | 0.227 | 0.200 | 0.300 | 3.500 |
| R6/5 | Hold(5) lateness | 10 | 205.740 | 158.700 | 464.300 | 464.300 |
| R6/20 | Hold(20) lateness | 10 | 359.910 | 320.700 | 565.500 | 565.500 |
| R6/50 | Hold(50) lateness | 10 | 332.850 | 312.900 | 722.900 | 722.900 |
| R6/200 | Hold(200) lateness | 10 | 398.370 | 398.000 | 617.600 | 617.600 |
| R7 | SendMessageTimeoutW(WM_NULL) round trip to the loop | 1000 | 9.128 | 9.200 | 16.500 | 42.400 |
| R9 | keyboard_hook_callback, F13 key-down, when: AppEquals (no match) | 2000 | 0.147 | 0.100 | 0.200 | 3.000 |
| R10 | keyboard_hook_callback, F13 key-down, when: TitleContains (no match) | 2000 | 0.289 | 0.300 | 0.300 | 6.100 |
| R11 | keyboard_hook_callback, key-up of a swallowed F13 | 2000 | 0.598 | 0.600 | 0.600 | 7.500 |
| R12 | keyboard_hook_callback, unbound A down and up | 2000 | 0.138 | 0.100 | 0.200 | 0.300 |
| R12m | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl down | 2000 | 0.585 | 0.600 | 0.600 | 6.100 |
| R12m2 | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl and LShift down | 2000 | 1.004 | 1.000 | 1.100 | 3.400 |
| R13 | SendMessageTimeoutW(WM_NULL) round trip to the loop with the control window | 1000 | 11.461 | 11.000 | 25.200 | 170.200 |
| R14 | keyboard_hook_callback, unbound A down and up every 1 ms, hook watchdog ticking | 2000 | 0.207 | 0.200 | 1.300 | 6.300 |
| R14c | R14 with no watchdog: same pacing, same post to a queue nobody reads | 2000 | 0.212 | 0.200 | 1.200 | 5.100 |
| R15 | post + peek + dispatch of one message whose procedure reads raw input (rejected design) | 2000 | 2.470 | 2.400 | 3.100 | 9.600 |
| R16 | keyboard_hook_callback, A key-down that wakes the idle hook watchdog | 1000 | 1.397 | 1.400 | 3.000 | 4.500 |
| R17t | GetTickCount, per call (mean of 1000 per sample) | 2000 | 0.001 | 0.001 | 0.001 | 0.008 |
| R17a | GetAsyncKeyState(VK_F13), per call (mean of 1000 per sample) | 2000 | 0.428 | 0.408 | 0.822 | 2.284 |
| R18 | the main thread's read of the modifiers between key events (MainState::resync_if_due) | 2000 | 3.546 | 3.400 | 4.100 | 205.600 |
| R19 | keyboard_hook_callback, unbound A down and up, 50 bindings | 2000 | 0.247 | 0.200 | 0.400 | 4.100 |
| R19b | keyboard_hook_callback, F5 key-down whose binding wins, 50 bindings | 2000 | 0.443 | 0.400 | 0.500 | 2.800 |
| R19c | keyboard_hook_callback, F9 key-down of a pending chord, 50 bindings | 2000 | 0.360 | 0.400 | 0.400 | 0.500 |
| R19w | keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions | 2000 | 0.405 | 0.200 | 0.700 | 1.800 |
| R19e | Engine::on_key, typing script, 50 bindings (mean of 1000 events per sample) | 2000 | 0.127 | 0.127 | 0.156 | 0.241 |
| R17c | GetClassWord(GCW_ATOM) of the foreground window, per call (mean of 1000 per sample) | 2000 | 0.008 | 0.008 | 0.011 | 0.027 |
| R17g | focus_window_of(the foreground window): GetWindowThreadProcessId + GetGUIThreadInfo, per call (mean of 1000 per sample) | 2000 | 0.309 | 0.292 | 0.657 | 1.110 |
| R17f | GetForegroundWindow, per call (mean of 1000 per sample) | 2000 | 0.002 | 0.002 | 0.002 | 0.018 |
| R17p | PostMessageW to the bench's own message-only window, drained outside the timing | 2000 | 1.037 | 1.000 | 1.000 | 42.400 |
| R27 | keyboard_hook_callback, F13 key-down bound to Text, queued for a recording executor | 2000 | 3.013 | 2.800 | 6.400 | 58.200 |
| R27l | R27 with Launch(exe: "no-such.exe"), its twin | 2000 | 3.199 | 2.900 | 10.500 | 134.500 |
| R28 | keyboard_hook_callback, F13 key-down bound to Paste, queued for a recording executor that drops it behind a waiting Paste (fake clipboard and desk) | 2000 | 2.552 | 2.100 | 5.500 | 186.200 |

### p3-3.5 probe run 3 (HEAD a538404)

| Row | What | n | mean us | p50 us | p99 us | max us |
|---|---|---|---|---|---|---|
| R1 | Engine::on_key, typing script | 50000 | 0.050 | 0.000 | 0.100 | 31.300 |
| R2 | Engine::on_key, Tap/Hold and Hold presses | 10000 | 0.084 | 0.100 | 0.200 | 1.700 |
| R3 | Engine::on_timer, armed Holds | 10000 | 0.058 | 0.100 | 0.100 | 0.400 |
| R4 | keyboard_hook_callback, F13 DoNothing + A unbound | 10000 | 0.347 | 0.200 | 1.200 | 81.100 |
| R5 | keyboard_hook_callback, F13 Hold(50) key-down | 200 | 0.231 | 0.200 | 0.300 | 4.800 |
| R6/5 | Hold(5) lateness | 10 | 292.040 | 268.300 | 534.000 | 534.000 |
| R6/20 | Hold(20) lateness | 10 | 290.100 | 268.900 | 568.300 | 568.300 |
| R6/50 | Hold(50) lateness | 10 | 311.760 | 307.300 | 510.100 | 510.100 |
| R6/200 | Hold(200) lateness | 10 | 295.810 | 215.300 | 651.000 | 651.000 |
| R7 | SendMessageTimeoutW(WM_NULL) round trip to the loop | 1000 | 8.905 | 8.300 | 15.300 | 24.800 |
| R9 | keyboard_hook_callback, F13 key-down, when: AppEquals (no match) | 2000 | 0.146 | 0.100 | 0.200 | 2.800 |
| R10 | keyboard_hook_callback, F13 key-down, when: TitleContains (no match) | 2000 | 0.291 | 0.300 | 0.300 | 6.200 |
| R11 | keyboard_hook_callback, key-up of a swallowed F13 | 2000 | 0.593 | 0.600 | 0.600 | 1.400 |
| R12 | keyboard_hook_callback, unbound A down and up | 2000 | 0.140 | 0.100 | 0.200 | 0.300 |
| R12m | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl down | 2000 | 0.705 | 0.600 | 1.200 | 32.600 |
| R12m2 | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl and LShift down | 2000 | 1.006 | 1.000 | 1.100 | 3.700 |
| R13 | SendMessageTimeoutW(WM_NULL) round trip to the loop with the control window | 1000 | 11.671 | 10.700 | 15.900 | 163.400 |
| R14 | keyboard_hook_callback, unbound A down and up every 1 ms, hook watchdog ticking | 2000 | 0.194 | 0.200 | 1.000 | 6.400 |
| R14c | R14 with no watchdog: same pacing, same post to a queue nobody reads | 2000 | 0.198 | 0.100 | 1.100 | 6.700 |
| R15 | post + peek + dispatch of one message whose procedure reads raw input (rejected design) | 2000 | 2.627 | 2.500 | 3.700 | 124.600 |
| R16 | keyboard_hook_callback, A key-down that wakes the idle hook watchdog | 1000 | 1.469 | 1.400 | 3.000 | 5.000 |
| R17t | GetTickCount, per call (mean of 1000 per sample) | 2000 | 0.001 | 0.001 | 0.001 | 0.008 |
| R17a | GetAsyncKeyState(VK_F13), per call (mean of 1000 per sample) | 2000 | 0.419 | 0.405 | 0.860 | 1.264 |
| R18 | the main thread's read of the modifiers between key events (MainState::resync_if_due) | 2000 | 3.727 | 3.400 | 6.900 | 136.800 |
| R19 | keyboard_hook_callback, unbound A down and up, 50 bindings | 2000 | 0.245 | 0.200 | 0.400 | 3.200 |
| R19b | keyboard_hook_callback, F5 key-down whose binding wins, 50 bindings | 2000 | 0.441 | 0.400 | 0.500 | 3.700 |
| R19c | keyboard_hook_callback, F9 key-down of a pending chord, 50 bindings | 2000 | 0.362 | 0.400 | 0.400 | 0.600 |
| R19w | keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions | 2000 | 0.409 | 0.600 | 0.700 | 2.700 |
| R19e | Engine::on_key, typing script, 50 bindings (mean of 1000 events per sample) | 2000 | 0.134 | 0.128 | 0.238 | 0.253 |
| R17c | GetClassWord(GCW_ATOM) of the foreground window, per call (mean of 1000 per sample) | 2000 | 0.008 | 0.008 | 0.010 | 0.020 |
| R17g | focus_window_of(the foreground window): GetWindowThreadProcessId + GetGUIThreadInfo, per call (mean of 1000 per sample) | 2000 | 0.302 | 0.291 | 0.638 | 0.880 |
| R17f | GetForegroundWindow, per call (mean of 1000 per sample) | 2000 | 0.002 | 0.002 | 0.002 | 0.004 |
| R17p | PostMessageW to the bench's own message-only window, drained outside the timing | 2000 | 1.090 | 1.000 | 1.900 | 50.800 |
| R27 | keyboard_hook_callback, F13 key-down bound to Text, queued for a recording executor | 2000 | 3.724 | 3.300 | 9.300 | 86.400 |
| R27l | R27 with Launch(exe: "no-such.exe"), its twin | 2000 | 3.781 | 3.300 | 9.900 | 80.000 |
| R28 | keyboard_hook_callback, F13 key-down bound to Paste, queued for a recording executor that drops it behind a waiting Paste (fake clipboard and desk) | 2000 | 3.019 | 2.100 | 20.800 | 121.400 |

### p3-3.5 probe on HEAD 617a818, run 1

| Row | What | n | mean us | p50 us | p99 us | max us |
|---|---|---|---|---|---|---|
| R1 | Engine::on_key, typing script | 50000 | 0.048 | 0.000 | 0.100 | 14.600 |
| R2 | Engine::on_key, Tap/Hold and Hold presses | 10000 | 0.083 | 0.100 | 0.200 | 3.700 |
| R3 | Engine::on_timer, armed Holds | 10000 | 0.054 | 0.100 | 0.100 | 3.600 |
| R4 | keyboard_hook_callback, F13 DoNothing + A unbound | 10000 | 0.259 | 0.200 | 0.600 | 11.200 |
| R5 | keyboard_hook_callback, F13 Hold(50) key-down | 200 | 0.234 | 0.200 | 1.200 | 3.900 |
| R6/5 | Hold(5) lateness | 10 | 221.890 | 185.300 | 535.000 | 535.000 |
| R6/20 | Hold(20) lateness | 10 | 254.160 | 234.900 | 422.800 | 422.800 |
| R6/50 | Hold(50) lateness | 10 | 277.110 | 254.100 | 458.500 | 458.500 |
| R6/200 | Hold(200) lateness | 10 | 291.660 | 308.400 | 505.900 | 505.900 |
| R7 | SendMessageTimeoutW(WM_NULL) round trip to the loop | 1000 | 9.644 | 8.900 | 25.500 | 143.700 |
| R9 | keyboard_hook_callback, F13 key-down, when: AppEquals (no match) | 2000 | 0.147 | 0.100 | 0.200 | 4.000 |
| R10 | keyboard_hook_callback, F13 key-down, when: TitleContains (no match) | 2000 | 0.289 | 0.300 | 0.300 | 5.300 |
| R11 | keyboard_hook_callback, key-up of a swallowed F13 | 2000 | 0.593 | 0.600 | 0.600 | 1.800 |
| R12 | keyboard_hook_callback, unbound A down and up | 2000 | 0.139 | 0.100 | 0.200 | 1.100 |
| R12m | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl down | 2000 | 0.579 | 0.600 | 0.600 | 2.700 |
| R12m2 | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl and LShift down | 2000 | 1.010 | 1.000 | 1.100 | 5.200 |
| R13 | SendMessageTimeoutW(WM_NULL) round trip to the loop with the control window | 1000 | 10.832 | 9.800 | 23.500 | 253.500 |
| R14 | keyboard_hook_callback, unbound A down and up every 1 ms, hook watchdog ticking | 2000 | 0.239 | 0.200 | 1.500 | 7.200 |
| R14c | R14 with no watchdog: same pacing, same post to a queue nobody reads | 2000 | 0.219 | 0.200 | 1.300 | 6.900 |
| R15 | post + peek + dispatch of one message whose procedure reads raw input (rejected design) | 2000 | 2.463 | 2.500 | 2.500 | 10.600 |
| R16 | keyboard_hook_callback, A key-down that wakes the idle hook watchdog | 1000 | 1.480 | 1.400 | 3.000 | 5.300 |
| R17t | GetTickCount, per call (mean of 1000 per sample) | 2000 | 0.001 | 0.001 | 0.001 | 0.004 |
| R17a | GetAsyncKeyState(VK_F13), per call (mean of 1000 per sample) | 2000 | 0.433 | 0.414 | 0.866 | 1.220 |
| R18 | the main thread's read of the modifiers between key events (MainState::resync_if_due) | 2000 | 4.198 | 4.400 | 5.000 | 12.500 |
| R19 | keyboard_hook_callback, unbound A down and up, 50 bindings | 2000 | 0.277 | 0.300 | 0.700 | 7.000 |
| R19b | keyboard_hook_callback, F5 key-down whose binding wins, 50 bindings | 2000 | 0.484 | 0.400 | 0.800 | 4.600 |
| R19c | keyboard_hook_callback, F9 key-down of a pending chord, 50 bindings | 2000 | 0.409 | 0.400 | 0.600 | 0.900 |
| R19w | keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions | 2000 | 0.430 | 0.200 | 1.200 | 1.900 |
| R19e | Engine::on_key, typing script, 50 bindings (mean of 1000 events per sample) | 2000 | 0.136 | 0.124 | 0.244 | 0.262 |
| R17c | GetClassWord(GCW_ATOM) of the foreground window, per call (mean of 1000 per sample) | 2000 | 0.009 | 0.008 | 0.011 | 0.016 |
| R17g | focus_window_of(the foreground window): GetWindowThreadProcessId + GetGUIThreadInfo, per call (mean of 1000 per sample) | 2000 | 0.307 | 0.293 | 0.643 | 1.103 |
| R17f | GetForegroundWindow, per call (mean of 1000 per sample) | 2000 | 0.002 | 0.002 | 0.002 | 0.005 |
| R17p | PostMessageW to the bench's own message-only window, drained outside the timing | 2000 | 0.978 | 1.000 | 1.000 | 27.800 |
| R27 | keyboard_hook_callback, F13 key-down bound to Text, queued for a recording executor | 2000 | 3.782 | 2.800 | 12.400 | 58.700 |
| R27l | R27 with Launch(exe: "no-such.exe"), its twin | 2000 | 4.615 | 3.500 | 19.200 | 68.500 |
| R28 | keyboard_hook_callback, F13 key-down bound to Paste, queued for a recording executor that drops it behind a waiting Paste (fake clipboard and desk) | 2000 | 2.336 | 2.100 | 4.700 | 52.300 |

### p3-3.5 probe on HEAD 617a818, run 2

| Row | What | n | mean us | p50 us | p99 us | max us |
|---|---|---|---|---|---|---|
| R1 | Engine::on_key, typing script | 50000 | 0.047 | 0.000 | 0.100 | 18.800 |
| R2 | Engine::on_key, Tap/Hold and Hold presses | 10000 | 0.072 | 0.100 | 0.100 | 1.800 |
| R3 | Engine::on_timer, armed Holds | 10000 | 0.054 | 0.100 | 0.100 | 0.400 |
| R4 | keyboard_hook_callback, F13 DoNothing + A unbound | 10000 | 0.258 | 0.200 | 0.600 | 11.100 |
| R5 | keyboard_hook_callback, F13 Hold(50) key-down | 200 | 0.219 | 0.200 | 0.300 | 3.100 |
| R6/5 | Hold(5) lateness | 10 | 199.950 | 136.600 | 505.800 | 505.800 |
| R6/20 | Hold(20) lateness | 10 | 267.700 | 205.900 | 498.500 | 498.500 |
| R6/50 | Hold(50) lateness | 10 | 417.850 | 351.000 | 733.000 | 733.000 |
| R6/200 | Hold(200) lateness | 10 | 309.480 | 266.100 | 525.500 | 525.500 |
| R7 | SendMessageTimeoutW(WM_NULL) round trip to the loop | 1000 | 8.889 | 9.100 | 11.100 | 17.800 |
| R9 | keyboard_hook_callback, F13 key-down, when: AppEquals (no match) | 2000 | 0.147 | 0.100 | 0.200 | 3.800 |
| R10 | keyboard_hook_callback, F13 key-down, when: TitleContains (no match) | 2000 | 0.313 | 0.300 | 0.700 | 5.500 |
| R11 | keyboard_hook_callback, key-up of a swallowed F13 | 2000 | 0.636 | 0.600 | 0.600 | 25.900 |
| R12 | keyboard_hook_callback, unbound A down and up | 2000 | 0.141 | 0.100 | 0.200 | 4.500 |
| R12m | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl down | 2000 | 0.574 | 0.600 | 0.600 | 0.800 |
| R12m2 | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl and LShift down | 2000 | 1.008 | 1.000 | 1.100 | 3.700 |
| R13 | SendMessageTimeoutW(WM_NULL) round trip to the loop with the control window | 1000 | 12.112 | 11.000 | 30.700 | 148.100 |
| R14 | keyboard_hook_callback, unbound A down and up every 1 ms, hook watchdog ticking | 2000 | 0.245 | 0.200 | 1.400 | 5.900 |
| R14c | R14 with no watchdog: same pacing, same post to a queue nobody reads | 2000 | 0.241 | 0.200 | 2.200 | 7.600 |
| R15 | post + peek + dispatch of one message whose procedure reads raw input (rejected design) | 2000 | 2.870 | 2.400 | 4.800 | 158.400 |
| R16 | keyboard_hook_callback, A key-down that wakes the idle hook watchdog | 1000 | 1.453 | 1.400 | 2.800 | 6.700 |
| R17t | GetTickCount, per call (mean of 1000 per sample) | 2000 | 0.001 | 0.001 | 0.001 | 0.038 |
| R17a | GetAsyncKeyState(VK_F13), per call (mean of 1000 per sample) | 2000 | 0.436 | 0.417 | 0.874 | 1.352 |
| R18 | the main thread's read of the modifiers between key events (MainState::resync_if_due) | 2000 | 3.524 | 3.500 | 4.800 | 9.600 |
| R19 | keyboard_hook_callback, unbound A down and up, 50 bindings | 2000 | 0.250 | 0.300 | 0.400 | 4.500 |
| R19b | keyboard_hook_callback, F5 key-down whose binding wins, 50 bindings | 2000 | 0.454 | 0.400 | 0.600 | 4.900 |
| R19c | keyboard_hook_callback, F9 key-down of a pending chord, 50 bindings | 2000 | 0.392 | 0.400 | 0.400 | 5.100 |
| R19w | keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions | 2000 | 0.425 | 0.600 | 0.800 | 5.700 |
| R19e | Engine::on_key, typing script, 50 bindings (mean of 1000 events per sample) | 2000 | 0.130 | 0.125 | 0.233 | 0.397 |
| R17c | GetClassWord(GCW_ATOM) of the foreground window, per call (mean of 1000 per sample) | 2000 | 0.009 | 0.008 | 0.014 | 0.108 |
| R17g | focus_window_of(the foreground window): GetWindowThreadProcessId + GetGUIThreadInfo, per call (mean of 1000 per sample) | 2000 | 0.308 | 0.294 | 0.665 | 0.846 |
| R17f | GetForegroundWindow, per call (mean of 1000 per sample) | 2000 | 0.002 | 0.002 | 0.004 | 0.016 |
| R17p | PostMessageW to the bench's own message-only window, drained outside the timing | 2000 | 0.988 | 1.000 | 1.000 | 6.900 |
| R27 | keyboard_hook_callback, F13 key-down bound to Text, queued for a recording executor | 2000 | 3.617 | 2.900 | 10.500 | 49.300 |
| R27l | R27 with Launch(exe: "no-such.exe"), its twin | 2000 | 3.727 | 3.200 | 10.100 | 122.700 |
| R28 | keyboard_hook_callback, F13 key-down bound to Paste, queued for a recording executor that drops it behind a waiting Paste (fake clipboard and desk) | 2000 | 2.404 | 2.100 | 5.200 | 67.100 |

### p3-3.5 probe on HEAD 617a818, run 3

| Row | What | n | mean us | p50 us | p99 us | max us |
|---|---|---|---|---|---|---|
| R1 | Engine::on_key, typing script | 50000 | 0.050 | 0.000 | 0.100 | 17.400 |
| R2 | Engine::on_key, Tap/Hold and Hold presses | 10000 | 0.082 | 0.100 | 0.200 | 1.500 |
| R3 | Engine::on_timer, armed Holds | 10000 | 0.056 | 0.100 | 0.100 | 2.100 |
| R4 | keyboard_hook_callback, F13 DoNothing + A unbound | 10000 | 0.268 | 0.200 | 0.600 | 12.100 |
| R5 | keyboard_hook_callback, F13 Hold(50) key-down | 200 | 0.223 | 0.200 | 0.300 | 2.700 |
| R6/5 | Hold(5) lateness | 10 | 139.390 | 88.300 | 279.800 | 279.800 |
| R6/20 | Hold(20) lateness | 10 | 276.940 | 181.300 | 504.100 | 504.100 |
| R6/50 | Hold(50) lateness | 10 | 333.620 | 287.100 | 897.000 | 897.000 |
| R6/200 | Hold(200) lateness | 10 | 343.700 | 337.900 | 615.500 | 615.500 |
| R7 | SendMessageTimeoutW(WM_NULL) round trip to the loop | 1000 | 9.308 | 9.100 | 17.200 | 88.400 |
| R9 | keyboard_hook_callback, F13 key-down, when: AppEquals (no match) | 2000 | 0.154 | 0.100 | 0.200 | 14.500 |
| R10 | keyboard_hook_callback, F13 key-down, when: TitleContains (no match) | 2000 | 0.292 | 0.300 | 0.400 | 5.400 |
| R11 | keyboard_hook_callback, key-up of a swallowed F13 | 2000 | 0.601 | 0.600 | 0.700 | 2.900 |
| R12 | keyboard_hook_callback, unbound A down and up | 2000 | 0.140 | 0.100 | 0.200 | 1.300 |
| R12m | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl down | 2000 | 0.585 | 0.600 | 0.600 | 2.500 |
| R12m2 | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl and LShift down | 2000 | 1.028 | 1.000 | 1.100 | 6.100 |
| R13 | SendMessageTimeoutW(WM_NULL) round trip to the loop with the control window | 1000 | 11.613 | 11.100 | 20.800 | 219.400 |
| R14 | keyboard_hook_callback, unbound A down and up every 1 ms, hook watchdog ticking | 2000 | 0.268 | 0.200 | 1.900 | 5.200 |
| R14c | R14 with no watchdog: same pacing, same post to a queue nobody reads | 2000 | 0.261 | 0.200 | 1.400 | 6.100 |
| R15 | post + peek + dispatch of one message whose procedure reads raw input (rejected design) | 2000 | 2.508 | 2.500 | 4.800 | 9.900 |
| R16 | keyboard_hook_callback, A key-down that wakes the idle hook watchdog | 1000 | 1.295 | 1.200 | 4.700 | 6.600 |
| R17t | GetTickCount, per call (mean of 1000 per sample) | 2000 | 0.001 | 0.001 | 0.001 | 0.005 |
| R17a | GetAsyncKeyState(VK_F13), per call (mean of 1000 per sample) | 2000 | 0.468 | 0.419 | 0.956 | 1.971 |
| R18 | the main thread's read of the modifiers between key events (MainState::resync_if_due) | 2000 | 4.236 | 3.500 | 24.600 | 176.400 |
| R19 | keyboard_hook_callback, unbound A down and up, 50 bindings | 2000 | 0.252 | 0.300 | 0.400 | 5.500 |
| R19b | keyboard_hook_callback, F5 key-down whose binding wins, 50 bindings | 2000 | 0.446 | 0.400 | 0.500 | 5.100 |
| R19c | keyboard_hook_callback, F9 key-down of a pending chord, 50 bindings | 2000 | 0.422 | 0.400 | 0.800 | 8.100 |
| R19w | keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions | 2000 | 0.565 | 0.300 | 1.400 | 10.100 |
| R19e | Engine::on_key, typing script, 50 bindings (mean of 1000 events per sample) | 2000 | 0.126 | 0.124 | 0.198 | 0.281 |
| R17c | GetClassWord(GCW_ATOM) of the foreground window, per call (mean of 1000 per sample) | 2000 | 0.009 | 0.008 | 0.013 | 0.171 |
| R17g | focus_window_of(the foreground window): GetWindowThreadProcessId + GetGUIThreadInfo, per call (mean of 1000 per sample) | 2000 | 0.321 | 0.296 | 0.687 | 1.120 |
| R17f | GetForegroundWindow, per call (mean of 1000 per sample) | 2000 | 0.002 | 0.002 | 0.003 | 0.035 |
| R17p | PostMessageW to the bench's own message-only window, drained outside the timing | 2000 | 0.974 | 1.000 | 1.000 | 30.000 |
| R27 | keyboard_hook_callback, F13 key-down bound to Text, queued for a recording executor | 2000 | 3.347 | 3.000 | 10.200 | 103.100 |
| R27l | R27 with Launch(exe: "no-such.exe"), its twin | 2000 | 3.175 | 2.800 | 6.900 | 91.300 |
| R28 | keyboard_hook_callback, F13 key-down bound to Paste, queued for a recording executor that drops it behind a waiting Paste (fake clipboard and desk) | 2000 | 2.330 | 2.100 | 3.500 | 105.900 |
