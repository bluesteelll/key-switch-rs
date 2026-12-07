
### H1

| Row | What | n | mean us | p50 us | p99 us | max us |
|---|---|---|---|---|---|---|
| R1 | Engine::on_key, typing script | 50000 | 0.053 | 0.100 | 0.200 | 21.900 |
| R2 | Engine::on_key, Tap/Hold and Hold presses | 10000 | 0.087 | 0.100 | 0.200 | 11.400 |
| R3 | Engine::on_timer, armed Holds | 10000 | 0.067 | 0.100 | 0.100 | 22.500 |
| R4 | keyboard_hook_callback, F13 DoNothing + A unbound | 10000 | 0.269 | 0.200 | 0.700 | 11.500 |
| R5 | keyboard_hook_callback, F13 Hold(50) key-down | 200 | 0.337 | 0.200 | 2.600 | 9.200 |
| R6/5 | Hold(5) lateness | 10 | 323.610 | 225.100 | 606.100 | 606.100 |
| R6/20 | Hold(20) lateness | 10 | 333.080 | 274.800 | 579.500 | 579.500 |
| R6/50 | Hold(50) lateness | 10 | 385.260 | 336.200 | 561.600 | 561.600 |
| R6/200 | Hold(200) lateness | 10 | 266.090 | 202.500 | 439.800 | 439.800 |
| R7 | SendMessageTimeoutW(WM_NULL) round trip to the loop | 1000 | 18.321 | 12.900 | 133.200 | 238.800 |
| R9 | keyboard_hook_callback, F13 key-down, when: AppEquals (no match) | 2000 | 0.151 | 0.100 | 0.200 | 4.100 |
| R10 | keyboard_hook_callback, F13 key-down, when: TitleContains (no match) | 2000 | 0.251 | 0.200 | 0.300 | 7.300 |
| R11 | keyboard_hook_callback, key-up of a swallowed F13 | 2000 | 0.899 | 0.600 | 1.300 | 139.000 |
| R12 | keyboard_hook_callback, unbound A down and up | 2000 | 0.140 | 0.100 | 0.200 | 0.700 |
| R12m | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl down | 2000 | 0.878 | 0.600 | 13.900 | 58.200 |
| R12m2 | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl and LShift down | 2000 | 1.101 | 1.000 | 1.700 | 49.800 |
| R13 | SendMessageTimeoutW(WM_NULL) round trip to the loop with the control window | 1000 | 14.264 | 11.500 | 60.600 | 160.600 |
| R14 | keyboard_hook_callback, unbound A down and up every 1 ms, hook watchdog ticking | 2000 | 0.850 | 0.700 | 3.100 | 6.200 |
| R14c | R14 with no watchdog: same pacing, same post to a queue nobody reads | 2000 | 0.803 | 0.700 | 2.700 | 5.300 |
| R15 | post + peek + dispatch of one message whose procedure reads raw input (rejected design) | 2000 | 3.238 | 2.400 | 19.500 | 135.700 |
| R16 | keyboard_hook_callback, A key-down that wakes the idle hook watchdog | 1000 | 3.959 | 3.800 | 5.800 | 45.100 |
| R17t | GetTickCount, per call (mean of 1000 per sample) | 2000 | 0.001 | 0.001 | 0.001 | 0.019 |
| R17a | GetAsyncKeyState(VK_F13), per call (mean of 1000 per sample) | 2000 | 0.518 | 0.467 | 1.105 | 3.252 |
| R18 | the main thread's read of the modifiers between key events (MainState::resync_if_due) | 2000 | 3.884 | 3.300 | 5.000 | 89.600 |
| R19 | keyboard_hook_callback, unbound A down and up, 50 bindings | 2000 | 0.317 | 0.300 | 0.700 | 6.400 |
| R19b | keyboard_hook_callback, F5 key-down whose binding wins, 50 bindings | 2000 | 0.462 | 0.400 | 0.800 | 5.900 |
| R19c | keyboard_hook_callback, F9 key-down of a pending chord, 50 bindings | 2000 | 0.392 | 0.400 | 0.700 | 6.800 |
| R19w | keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions | 2000 | 0.402 | 0.500 | 1.000 | 16.200 |
| R19e | Engine::on_key, typing script, 50 bindings (mean of 1000 events per sample) | 2000 | 0.157 | 0.139 | 0.237 | 0.246 |
| R17c | GetClassWord(GCW_ATOM) of the foreground window, per call (mean of 1000 per sample) | 2000 | 0.009 | 0.009 | 0.012 | 0.047 |
| R17g | focus_window_of(the foreground window): GetWindowThreadProcessId + GetGUIThreadInfo, per call (mean of 1000 per sample) | 2000 | 0.335 | 0.308 | 0.697 | 1.571 |
| R17f | GetForegroundWindow, per call (mean of 1000 per sample) | 2000 | 0.002 | 0.002 | 0.004 | 0.013 |
| R17p | PostMessageW to the bench's own message-only window, drained outside the timing | 2000 | 1.258 | 1.000 | 3.700 | 110.100 |
| R27 | keyboard_hook_callback, F13 key-down bound to Text, queued for a recording executor | 2000 | 5.085 | 3.500 | 22.900 | 164.600 |
| R27l | R27 with Launch(exe: "no-such.exe"), its twin | 2000 | 5.168 | 3.500 | 28.200 | 117.500 |
| R28 | keyboard_hook_callback, F13 key-down bound to Paste, queued for a recording executor that drops it behind a waiting Paste (fake clipboard and desk) | 2000 | 3.779 | 2.700 | 26.600 | 118.600 |

### H2

| Row | What | n | mean us | p50 us | p99 us | max us |
|---|---|---|---|---|---|---|
| R1 | Engine::on_key, typing script | 50000 | 0.053 | 0.100 | 0.200 | 17.700 |
| R2 | Engine::on_key, Tap/Hold and Hold presses | 10000 | 0.101 | 0.100 | 0.200 | 11.700 |
| R3 | Engine::on_timer, armed Holds | 10000 | 0.071 | 0.100 | 0.100 | 25.500 |
| R4 | keyboard_hook_callback, F13 DoNothing + A unbound | 10000 | 0.273 | 0.200 | 0.700 | 15.200 |
| R5 | keyboard_hook_callback, F13 Hold(50) key-down | 200 | 0.299 | 0.200 | 0.400 | 9.600 |
| R6/5 | Hold(5) lateness | 10 | 230.170 | 164.100 | 511.900 | 511.900 |
| R6/20 | Hold(20) lateness | 10 | 348.370 | 403.800 | 497.500 | 497.500 |
| R6/50 | Hold(50) lateness | 10 | 291.030 | 287.800 | 630.700 | 630.700 |
| R6/200 | Hold(200) lateness | 10 | 373.620 | 378.000 | 531.400 | 531.400 |
| R7 | SendMessageTimeoutW(WM_NULL) round trip to the loop | 1000 | 13.291 | 11.300 | 40.400 | 230.800 |
| R9 | keyboard_hook_callback, F13 key-down, when: AppEquals (no match) | 2000 | 0.148 | 0.100 | 0.200 | 4.500 |
| R10 | keyboard_hook_callback, F13 key-down, when: TitleContains (no match) | 2000 | 0.270 | 0.300 | 0.500 | 6.800 |
| R11 | keyboard_hook_callback, key-up of a swallowed F13 | 2000 | 0.584 | 0.600 | 0.900 | 7.200 |
| R12 | keyboard_hook_callback, unbound A down and up | 2000 | 0.151 | 0.100 | 0.300 | 0.400 |
| R12m | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl down | 2000 | 0.752 | 0.600 | 1.100 | 68.600 |
| R12m2 | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl and LShift down | 2000 | 1.003 | 1.000 | 1.200 | 21.600 |
| R13 | SendMessageTimeoutW(WM_NULL) round trip to the loop with the control window | 1000 | 14.246 | 11.700 | 40.000 | 226.800 |
| R14 | keyboard_hook_callback, unbound A down and up every 1 ms, hook watchdog ticking | 2000 | 0.418 | 0.200 | 4.400 | 9.900 |
| R14c | R14 with no watchdog: same pacing, same post to a queue nobody reads | 2000 | 0.355 | 0.200 | 3.000 | 12.700 |
| R15 | post + peek + dispatch of one message whose procedure reads raw input (rejected design) | 2000 | 2.685 | 2.500 | 4.500 | 45.900 |
| R16 | keyboard_hook_callback, A key-down that wakes the idle hook watchdog | 1000 | 1.958 | 1.600 | 6.400 | 9.800 |
| R17t | GetTickCount, per call (mean of 1000 per sample) | 2000 | 0.001 | 0.001 | 0.001 | 0.013 |
| R17a | GetAsyncKeyState(VK_F13), per call (mean of 1000 per sample) | 2000 | 0.522 | 0.450 | 1.334 | 2.633 |
| R18 | the main thread's read of the modifiers between key events (MainState::resync_if_due) | 2000 | 4.223 | 3.400 | 14.700 | 180.900 |
| R19 | keyboard_hook_callback, unbound A down and up, 50 bindings | 2000 | 0.250 | 0.300 | 0.600 | 5.400 |
| R19b | keyboard_hook_callback, F5 key-down whose binding wins, 50 bindings | 2000 | 0.420 | 0.400 | 0.600 | 11.200 |
| R19c | keyboard_hook_callback, F9 key-down of a pending chord, 50 bindings | 2000 | 0.371 | 0.400 | 0.500 | 3.400 |
| R19w | keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions | 2000 | 0.378 | 0.300 | 0.800 | 2.700 |
| R19e | Engine::on_key, typing script, 50 bindings (mean of 1000 events per sample) | 2000 | 0.130 | 0.124 | 0.237 | 0.255 |
| R17c | GetClassWord(GCW_ATOM) of the foreground window, per call (mean of 1000 per sample) | 2000 | 0.009 | 0.009 | 0.011 | 0.017 |
| R17g | focus_window_of(the foreground window): GetWindowThreadProcessId + GetGUIThreadInfo, per call (mean of 1000 per sample) | 2000 | 0.348 | 0.303 | 0.835 | 1.816 |
| R17f | GetForegroundWindow, per call (mean of 1000 per sample) | 2000 | 0.002 | 0.002 | 0.004 | 0.007 |
| R17p | PostMessageW to the bench's own message-only window, drained outside the timing | 2000 | 1.078 | 1.000 | 1.400 | 48.700 |
| R27 | keyboard_hook_callback, F13 key-down bound to Text, queued for a recording executor | 2000 | 4.787 | 3.300 | 35.800 | 84.000 |
| R27l | R27 with Launch(exe: "no-such.exe"), its twin | 2000 | 4.397 | 3.000 | 39.800 | 134.400 |
| R28 | keyboard_hook_callback, F13 key-down bound to Paste, queued for a recording executor that drops it behind a waiting Paste (fake clipboard and desk) | 2000 | 4.718 | 2.600 | 41.700 | 309.100 |

### H3

| Row | What | n | mean us | p50 us | p99 us | max us |
|---|---|---|---|---|---|---|
| R1 | Engine::on_key, typing script | 50000 | 0.054 | 0.100 | 0.200 | 20.100 |
| R2 | Engine::on_key, Tap/Hold and Hold presses | 10000 | 0.091 | 0.100 | 0.200 | 13.000 |
| R3 | Engine::on_timer, armed Holds | 10000 | 0.070 | 0.100 | 0.100 | 22.300 |
| R4 | keyboard_hook_callback, F13 DoNothing + A unbound | 10000 | 0.420 | 0.200 | 1.200 | 63.300 |
| R5 | keyboard_hook_callback, F13 Hold(50) key-down | 200 | 0.293 | 0.200 | 1.900 | 11.100 |
| R6/5 | Hold(5) lateness | 10 | 385.120 | 288.100 | 711.700 | 711.700 |
| R6/20 | Hold(20) lateness | 10 | 414.810 | 447.900 | 700.000 | 700.000 |
| R6/50 | Hold(50) lateness | 10 | 411.780 | 412.400 | 735.800 | 735.800 |
| R6/200 | Hold(200) lateness | 10 | 234.700 | 175.800 | 551.300 | 551.300 |
| R7 | SendMessageTimeoutW(WM_NULL) round trip to the loop | 1000 | 14.186 | 11.100 | 71.800 | 156.600 |
| R9 | keyboard_hook_callback, F13 key-down, when: AppEquals (no match) | 2000 | 0.155 | 0.200 | 0.300 | 4.600 |
| R10 | keyboard_hook_callback, F13 key-down, when: TitleContains (no match) | 2000 | 0.264 | 0.300 | 0.400 | 8.400 |
| R11 | keyboard_hook_callback, key-up of a swallowed F13 | 2000 | 0.637 | 0.600 | 0.900 | 19.400 |
| R12 | keyboard_hook_callback, unbound A down and up | 2000 | 0.150 | 0.100 | 0.200 | 0.600 |
| R12m | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl down | 2000 | 0.706 | 0.600 | 0.900 | 36.300 |
| R12m2 | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl and LShift down | 2000 | 1.413 | 1.000 | 13.900 | 107.800 |
| R13 | SendMessageTimeoutW(WM_NULL) round trip to the loop with the control window | 1000 | 14.652 | 11.900 | 68.100 | 192.700 |
| R14 | keyboard_hook_callback, unbound A down and up every 1 ms, hook watchdog ticking | 2000 | 0.644 | 0.400 | 5.500 | 10.300 |
| R14c | R14 with no watchdog: same pacing, same post to a queue nobody reads | 2000 | 0.464 | 0.300 | 3.900 | 10.500 |
| R15 | post + peek + dispatch of one message whose procedure reads raw input (rejected design) | 2000 | 3.843 | 3.200 | 31.400 | 170.300 |
| R16 | keyboard_hook_callback, A key-down that wakes the idle hook watchdog | 1000 | 2.345 | 1.600 | 7.500 | 9.900 |
| R17t | GetTickCount, per call (mean of 1000 per sample) | 2000 | 0.001 | 0.001 | 0.001 | 0.012 |
| R17a | GetAsyncKeyState(VK_F13), per call (mean of 1000 per sample) | 2000 | 0.600 | 0.593 | 1.203 | 2.201 |
| R18 | the main thread's read of the modifiers between key events (MainState::resync_if_due) | 2000 | 5.170 | 4.800 | 10.700 | 219.300 |
| R19 | keyboard_hook_callback, unbound A down and up, 50 bindings | 2000 | 0.345 | 0.300 | 0.700 | 5.900 |
| R19b | keyboard_hook_callback, F5 key-down whose binding wins, 50 bindings | 2000 | 0.706 | 0.700 | 1.000 | 10.300 |
| R19c | keyboard_hook_callback, F9 key-down of a pending chord, 50 bindings | 2000 | 0.527 | 0.500 | 0.800 | 13.200 |
| R19w | keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions | 2000 | 0.600 | 0.600 | 1.500 | 3.000 |
| R19e | Engine::on_key, typing script, 50 bindings (mean of 1000 events per sample) | 2000 | 0.197 | 0.209 | 0.273 | 0.388 |
| R17c | GetClassWord(GCW_ATOM) of the foreground window, per call (mean of 1000 per sample) | 2000 | 0.012 | 0.012 | 0.015 | 0.020 |
| R17g | focus_window_of(the foreground window): GetWindowThreadProcessId + GetGUIThreadInfo, per call (mean of 1000 per sample) | 2000 | 0.394 | 0.373 | 0.890 | 1.817 |
| R17f | GetForegroundWindow, per call (mean of 1000 per sample) | 2000 | 0.003 | 0.003 | 0.004 | 0.027 |
| R17p | PostMessageW to the bench's own message-only window, drained outside the timing | 2000 | 1.447 | 1.300 | 1.900 | 50.900 |
| R27 | keyboard_hook_callback, F13 key-down bound to Text, queued for a recording executor | 2000 | 5.501 | 3.400 | 42.800 | 145.600 |
| R27l | R27 with Launch(exe: "no-such.exe"), its twin | 2000 | 4.312 | 2.800 | 41.600 | 153.400 |
| R28 | keyboard_hook_callback, F13 key-down bound to Paste, queued for a recording executor that drops it behind a waiting Paste (fake clipboard and desk) | 2000 | 4.049 | 2.600 | 40.800 | 188.900 |

### HL

| Row | What | n | mean us | p50 us | p99 us | max us |
|---|---|---|---|---|---|---|
| R1 | Engine::on_key, typing script | 50000 | 0.060 | 0.100 | 0.200 | 18.500 |
| R2 | Engine::on_key, Tap/Hold and Hold presses | 10000 | 0.128 | 0.100 | 0.300 | 15.700 |
| R3 | Engine::on_timer, armed Holds | 10000 | 0.075 | 0.100 | 0.100 | 26.000 |
| R4 | keyboard_hook_callback, F13 DoNothing + A unbound | 10000 | 0.300 | 0.200 | 0.800 | 17.300 |
| R5 | keyboard_hook_callback, F13 Hold(50) key-down | 200 | 0.291 | 0.200 | 0.500 | 11.100 |
| R6/5 | Hold(5) lateness | 10 | 410.320 | 456.700 | 703.500 | 703.500 |
| R6/20 | Hold(20) lateness | 10 | 329.260 | 300.000 | 555.400 | 555.400 |
| R6/50 | Hold(50) lateness | 10 | 241.840 | 190.600 | 410.200 | 410.200 |
| R6/200 | Hold(200) lateness | 10 | 367.230 | 437.900 | 560.300 | 560.300 |
| R7 | SendMessageTimeoutW(WM_NULL) round trip to the loop | 1000 | 15.102 | 11.600 | 96.000 | 154.000 |
| R8/normal | one-way delivery under load, loop at NORMAL | 300 | 25.200 | 14.200 | 259.300 | 363.800 |
| R8/highest | one-way delivery under load, loop at HIGHEST | 300 | 23.805 | 14.100 | 190.300 | 293.900 |
| R8/normal-rt | round trip under load, loop at NORMAL | 300 | 37.281 | 23.100 | 296.900 | 463.600 |
| R8/highest-rt | round trip under load, loop at HIGHEST | 300 | 36.264 | 23.600 | 244.600 | 343.600 |
| R9 | keyboard_hook_callback, F13 key-down, when: AppEquals (no match) | 2000 | 0.182 | 0.200 | 0.300 | 8.900 |
| R10 | keyboard_hook_callback, F13 key-down, when: TitleContains (no match) | 2000 | 0.273 | 0.300 | 0.400 | 10.900 |
| R11 | keyboard_hook_callback, key-up of a swallowed F13 | 2000 | 1.171 | 0.700 | 19.900 | 66.100 |
| R12 | keyboard_hook_callback, unbound A down and up | 2000 | 0.151 | 0.200 | 0.200 | 0.900 |
| R12m | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl down | 2000 | 0.807 | 0.700 | 1.100 | 27.200 |
| R12m2 | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl and LShift down | 2000 | 1.392 | 1.300 | 1.900 | 60.100 |
| R13 | SendMessageTimeoutW(WM_NULL) round trip to the loop with the control window | 1000 | 19.573 | 14.600 | 122.000 | 320.900 |
| R14 | keyboard_hook_callback, unbound A down and up every 1 ms, hook watchdog ticking | 2000 | 2.167 | 0.400 | 5.800 | 2702.700 |
| R14c | R14 with no watchdog: same pacing, same post to a queue nobody reads | 2000 | 0.581 | 0.300 | 5.300 | 7.100 |
| R15 | post + peek + dispatch of one message whose procedure reads raw input (rejected design) | 2000 | 4.138 | 3.600 | 15.800 | 162.800 |
| R16 | keyboard_hook_callback, A key-down that wakes the idle hook watchdog | 1000 | 3.033 | 2.000 | 6.900 | 14.800 |
| R17t | GetTickCount, per call (mean of 1000 per sample) | 2000 | 0.001 | 0.001 | 0.001 | 0.118 |
| R17a | GetAsyncKeyState(VK_F13), per call (mean of 1000 per sample) | 2000 | 0.609 | 0.593 | 1.338 | 3.115 |
| R18 | the main thread's read of the modifiers between key events (MainState::resync_if_due) | 2000 | 4.789 | 4.100 | 18.100 | 158.100 |
| R19 | keyboard_hook_callback, unbound A down and up, 50 bindings | 2000 | 0.398 | 0.500 | 0.800 | 5.900 |
| R19b | keyboard_hook_callback, F5 key-down whose binding wins, 50 bindings | 2000 | 0.735 | 0.700 | 0.900 | 10.100 |
| R19c | keyboard_hook_callback, F9 key-down of a pending chord, 50 bindings | 2000 | 0.672 | 0.700 | 0.800 | 5.600 |
| R19w | keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions | 2000 | 0.669 | 0.300 | 1.300 | 6.500 |
| R19e | Engine::on_key, typing script, 50 bindings (mean of 1000 events per sample) | 2000 | 0.201 | 0.217 | 0.274 | 0.324 |
| R17c | GetClassWord(GCW_ATOM) of the foreground window, per call (mean of 1000 per sample) | 2000 | 0.010 | 0.010 | 0.013 | 0.020 |
| R17g | focus_window_of(the foreground window): GetWindowThreadProcessId + GetGUIThreadInfo, per call (mean of 1000 per sample) | 2000 | 0.402 | 0.372 | 0.972 | 1.541 |
| R17f | GetForegroundWindow, per call (mean of 1000 per sample) | 2000 | 0.002 | 0.002 | 0.004 | 0.008 |
| R17p | PostMessageW to the bench's own message-only window, drained outside the timing | 2000 | 1.315 | 1.000 | 7.200 | 64.900 |
| R27 | keyboard_hook_callback, F13 key-down bound to Text, queued for a recording executor | 2000 | 8.082 | 3.600 | 38.900 | 2411.700 |
| R27l | R27 with Launch(exe: "no-such.exe"), its twin | 2000 | 4.904 | 3.100 | 42.800 | 147.300 |
| R28 | keyboard_hook_callback, F13 key-down bound to Paste, queued for a recording executor that drops it behind a waiting Paste (fake clipboard and desk) | 2000 | 4.162 | 2.600 | 41.800 | 219.600 |
