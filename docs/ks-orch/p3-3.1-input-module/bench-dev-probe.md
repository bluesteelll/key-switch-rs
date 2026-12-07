
### C1 (P = master + C1), developer probe

| Row | What | n | mean us | p50 us | p99 us | max us |
|---|---|---|---|---|---|---|
| R1 | Engine::on_key, typing script | 50000 | 0.050 | 0.000 | 0.100 | 14.300 |
| R2 | Engine::on_key, Tap/Hold and Hold presses | 10000 | 0.093 | 0.100 | 0.200 | 25.400 |
| R3 | Engine::on_timer, armed Holds | 10000 | 0.064 | 0.100 | 0.100 | 20.800 |
| R4 | keyboard_hook_callback, F13 DoNothing + A unbound | 10000 | 0.319 | 0.200 | 0.600 | 80.600 |
| R5 | keyboard_hook_callback, F13 Hold(50) key-down | 200 | 0.244 | 0.200 | 0.300 | 5.000 |
| R6/5 | Hold(5) lateness | 10 | 408.770 | 373.900 | 865.700 | 865.700 |
| R6/20 | Hold(20) lateness | 10 | 471.350 | 458.900 | 942.500 | 942.500 |
| R6/50 | Hold(50) lateness | 10 | 403.880 | 434.300 | 565.400 | 565.400 |
| R6/200 | Hold(200) lateness | 10 | 273.280 | 202.600 | 540.800 | 540.800 |
| R7 | SendMessageTimeoutW(WM_NULL) round trip to the loop | 1000 | 9.326 | 8.900 | 15.700 | 25.400 |
| R9 | keyboard_hook_callback, F13 key-down, when: AppEquals (no match) | 2000 | 0.158 | 0.200 | 0.200 | 3.800 |
| R10 | keyboard_hook_callback, F13 key-down, when: TitleContains (no match) | 2000 | 1.191 | 1.200 | 1.900 | 9.700 |
| R11 | keyboard_hook_callback, key-up of a swallowed F13 | 2000 | 0.605 | 0.600 | 0.700 | 3.700 |
| R12 | keyboard_hook_callback, unbound A down and up | 2000 | 0.148 | 0.100 | 0.200 | 0.400 |
| R12m | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl down | 2000 | 0.588 | 0.600 | 0.600 | 3.100 |
| R12m2 | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl and LShift down | 2000 | 1.031 | 1.000 | 1.100 | 3.400 |
| R13 | SendMessageTimeoutW(WM_NULL) round trip to the loop with the control window | 1000 | 11.217 | 11.300 | 24.500 | 84.300 |
| R14 | keyboard_hook_callback, unbound A down and up every 1 ms, hook watchdog ticking | 2000 | 0.404 | 0.300 | 1.500 | 5.400 |
| R14c | R14 with no watchdog: same pacing, same post to a queue nobody reads | 2000 | 0.422 | 0.300 | 1.300 | 182.000 |
| R15 | post + peek + dispatch of one message whose procedure reads raw input (rejected design) | 2000 | 3.427 | 3.400 | 4.000 | 14.600 |
| R16 | keyboard_hook_callback, A key-down that wakes the idle hook watchdog | 1000 | 1.494 | 1.500 | 4.400 | 6.700 |
| R17t | GetTickCount, per call (mean of 1000 per sample) | 2000 | 0.001 | 0.001 | 0.001 | 0.006 |
| R17a | GetAsyncKeyState(VK_F13), per call (mean of 1000 per sample) | 2000 | 0.499 | 0.458 | 0.801 | 1.127 |
| R18 | the main thread's read of the modifiers between key events (MainState::resync_if_due) | 2000 | 3.469 | 3.500 | 3.800 | 9.400 |
| R19 | keyboard_hook_callback, unbound A down and up, 50 bindings | 2000 | 0.244 | 0.300 | 0.400 | 5.100 |
| R19 (key-down samples) | keyboard_hook_callback, unbound A down and up, 50 bindings | 1000 | 0.341 | 0.300 | 0.500 | 5.100 |
| R19b | keyboard_hook_callback, F5 key-down whose binding wins, 50 bindings | 2000 | 0.445 | 0.400 | 0.700 | 20.800 |
| R19c | keyboard_hook_callback, F9 key-down of a pending chord, 50 bindings | 2000 | 0.422 | 0.400 | 1.400 | 10.400 |
| R19w | keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions | 2000 | 0.241 | 0.200 | 0.400 | 6.000 |
| R19w (key-down samples) | keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions | 1000 | 0.337 | 0.300 | 0.400 | 6.000 |
| R19e | Engine::on_key, typing script, 50 bindings (mean of 1000 events per sample) | 2000 | 0.182 | 0.231 | 0.248 | 0.485 |
| R20 | Engine::on_key, sequence start and completion (mean of 1000 events per sample) | 2000 | 0.135 | 0.135 | 0.153 | 0.217 |
| R17c | GetClassWord(GCW_ATOM) of the foreground window, per call (mean of 1000 per sample) | 2000 | 0.011 | 0.011 | 0.015 | 0.022 |
| R17g | focus_window_of(the foreground window): GetWindowThreadProcessId + GetGUIThreadInfo, per call (mean of 1000 per sample) | 2000 | 0.359 | 0.384 | 0.595 | 1.552 |
| R17f | GetForegroundWindow, per call (mean of 1000 per sample) | 2000 | 0.003 | 0.003 | 0.004 | 0.014 |
| R17p | PostMessageW to the bench's own message-only window, drained outside the timing | 2000 | 1.422 | 1.400 | 1.500 | 50.400 |
| R27 | keyboard_hook_callback, F13 key-down bound to Text, queued for a recording executor | 2000 | 3.143 | 2.700 | 8.600 | 79.700 |
| R27l | R27 with Launch(exe: "no-such.exe"), its twin | 2000 | 3.270 | 2.700 | 11.200 | 61.400 |
| R28 | keyboard_hook_callback, F13 key-down bound to Paste, queued for a recording executor that drops it behind a waiting Paste (fake clipboard and desk) | 2000 | 2.805 | 2.800 | 5.900 | 32.600 |
| R21v | MapVirtualKeyW(VK_LEFT, MAPVK_VK_TO_VSC_EX), per call (mean of 1000 per sample) | 2000 | 0.340 | 0.344 | 0.632 | 1.035 |
| R22 | carry_out of Decision { mask: true, fire: [PressKey(VK_LEFT)] }, drained outside the timing | 2000 | 0.080 | 0.100 | 0.200 | 1.900 |

### C5 (HEAD = C5), developer probe

| Row | What | n | mean us | p50 us | p99 us | max us |
|---|---|---|---|---|---|---|
| R1 | Engine::on_key, typing script | 50000 | 0.045 | 0.000 | 0.100 | 13.900 |
| R2 | Engine::on_key, Tap/Hold and Hold presses | 10000 | 0.079 | 0.100 | 0.100 | 8.300 |
| R3 | Engine::on_timer, armed Holds | 10000 | 0.061 | 0.100 | 0.100 | 20.100 |
| R4 | keyboard_hook_callback, F13 DoNothing + A unbound | 10000 | 0.267 | 0.200 | 0.600 | 13.600 |
| R5 | keyboard_hook_callback, F13 Hold(50) key-down | 200 | 0.221 | 0.200 | 0.300 | 3.500 |
| R6/5 | Hold(5) lateness | 10 | 373.640 | 388.700 | 843.100 | 843.100 |
| R6/20 | Hold(20) lateness | 10 | 191.180 | 109.100 | 437.800 | 437.800 |
| R6/50 | Hold(50) lateness | 10 | 261.970 | 217.500 | 575.300 | 575.300 |
| R6/200 | Hold(200) lateness | 10 | 300.310 | 366.600 | 552.400 | 552.400 |
| R7 | SendMessageTimeoutW(WM_NULL) round trip to the loop | 1000 | 9.972 | 7.900 | 49.700 | 224.300 |
| R9 | keyboard_hook_callback, F13 key-down, when: AppEquals (no match) | 2000 | 0.148 | 0.100 | 0.200 | 4.200 |
| R10 | keyboard_hook_callback, F13 key-down, when: TitleContains (no match) | 2000 | 1.079 | 1.000 | 1.300 | 169.200 |
| R11 | keyboard_hook_callback, key-up of a swallowed F13 | 2000 | 0.600 | 0.600 | 0.700 | 5.900 |
| R12 | keyboard_hook_callback, unbound A down and up | 2000 | 0.149 | 0.100 | 0.200 | 7.000 |
| R12m | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl down | 2000 | 0.584 | 0.600 | 0.600 | 8.200 |
| R12m2 | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl and LShift down | 2000 | 1.020 | 1.000 | 1.100 | 37.200 |
| R13 | SendMessageTimeoutW(WM_NULL) round trip to the loop with the control window | 1000 | 11.364 | 9.800 | 46.200 | 230.200 |
| R14 | keyboard_hook_callback, unbound A down and up every 1 ms, hook watchdog ticking | 2000 | 0.314 | 0.200 | 2.300 | 7.900 |
| R14c | R14 with no watchdog: same pacing, same post to a queue nobody reads | 2000 | 0.354 | 0.200 | 3.200 | 8.800 |
| R15 | post + peek + dispatch of one message whose procedure reads raw input (rejected design) | 2000 | 2.920 | 2.500 | 22.400 | 203.200 |
| R16 | keyboard_hook_callback, A key-down that wakes the idle hook watchdog | 1000 | 1.666 | 1.700 | 5.200 | 6.700 |
| R17t | GetTickCount, per call (mean of 1000 per sample) | 2000 | 0.001 | 0.001 | 0.001 | 0.004 |
| R17a | GetAsyncKeyState(VK_F13), per call (mean of 1000 per sample) | 2000 | 0.438 | 0.409 | 0.993 | 1.367 |
| R18 | the main thread's read of the modifiers between key events (MainState::resync_if_due) | 2000 | 3.815 | 3.400 | 8.400 | 126.700 |
| R19 | keyboard_hook_callback, unbound A down and up, 50 bindings | 2000 | 0.241 | 0.300 | 0.400 | 4.100 |
| R19 (key-down samples) | keyboard_hook_callback, unbound A down and up, 50 bindings | 1000 | 0.340 | 0.300 | 0.400 | 4.100 |
| R19b | keyboard_hook_callback, F5 key-down whose binding wins, 50 bindings | 2000 | 0.412 | 0.400 | 0.500 | 4.200 |
| R19c | keyboard_hook_callback, F9 key-down of a pending chord, 50 bindings | 2000 | 0.349 | 0.300 | 0.400 | 0.600 |
| R19w | keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions | 2000 | 0.238 | 0.200 | 0.400 | 0.600 |
| R19w (key-down samples) | keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions | 1000 | 0.338 | 0.300 | 0.400 | 0.600 |
| R19e | Engine::on_key, typing script, 50 bindings (mean of 1000 events per sample) | 2000 | 0.120 | 0.115 | 0.210 | 0.225 |
| R20 | Engine::on_key, sequence start and completion (mean of 1000 events per sample) | 2000 | 0.071 | 0.070 | 0.110 | 0.141 |
| R17c | GetClassWord(GCW_ATOM) of the foreground window, per call (mean of 1000 per sample) | 2000 | 0.009 | 0.009 | 0.011 | 0.016 |
| R17g | focus_window_of(the foreground window): GetWindowThreadProcessId + GetGUIThreadInfo, per call (mean of 1000 per sample) | 2000 | 0.311 | 0.292 | 0.730 | 0.973 |
| R17f | GetForegroundWindow, per call (mean of 1000 per sample) | 2000 | 0.002 | 0.002 | 0.002 | 0.005 |
| R17p | PostMessageW to the bench's own message-only window, drained outside the timing | 2000 | 0.969 | 1.000 | 1.000 | 3.800 |
| R27 | keyboard_hook_callback, F13 key-down bound to Text, queued for a recording executor | 2000 | 3.803 | 2.700 | 26.500 | 112.700 |
| R27l | R27 with Launch(exe: "no-such.exe"), its twin | 2000 | 3.255 | 2.800 | 19.600 | 92.900 |
| R28 | keyboard_hook_callback, F13 key-down bound to Paste, queued for a recording executor that drops it behind a waiting Paste (fake clipboard and desk) | 2000 | 4.637 | 2.300 | 35.100 | 109.700 |
| R21v | MapVirtualKeyW(VK_LEFT, MAPVK_VK_TO_VSC_EX), per call (mean of 1000 per sample) | 2000 | 0.300 | 0.280 | 0.753 | 1.072 |
| R22 | carry_out of Decision { mask: true, fire: [PressKey(VK_LEFT)] }, drained outside the timing | 2000 | 0.041 | 0.000 | 0.100 | 1.500 |

### C8 (HEAD = C8), developer probe

| Row | What | n | mean us | p50 us | p99 us | max us |
|---|---|---|---|---|---|---|
| R1 | Engine::on_key, typing script | 50000 | 0.046 | 0.000 | 0.100 | 14.900 |
| R2 | Engine::on_key, Tap/Hold and Hold presses | 10000 | 0.082 | 0.100 | 0.100 | 8.400 |
| R3 | Engine::on_timer, armed Holds | 10000 | 0.061 | 0.100 | 0.100 | 17.600 |
| R4 | keyboard_hook_callback, F13 DoNothing + A unbound | 10000 | 0.268 | 0.200 | 0.600 | 25.400 |
| R5 | keyboard_hook_callback, F13 Hold(50) key-down | 200 | 0.216 | 0.200 | 0.300 | 3.800 |
| R6/5 | Hold(5) lateness | 10 | 276.650 | 205.600 | 512.600 | 512.600 |
| R6/20 | Hold(20) lateness | 10 | 280.510 | 265.000 | 482.500 | 482.500 |
| R6/50 | Hold(50) lateness | 10 | 364.990 | 356.700 | 498.300 | 498.300 |
| R6/200 | Hold(200) lateness | 10 | 336.840 | 266.700 | 524.600 | 524.600 |
| R7 | SendMessageTimeoutW(WM_NULL) round trip to the loop | 1000 | 11.400 | 9.600 | 53.200 | 228.800 |
| R9 | keyboard_hook_callback, F13 key-down, when: AppEquals (no match) | 2000 | 0.150 | 0.100 | 0.200 | 6.600 |
| R10 | keyboard_hook_callback, F13 key-down, when: TitleContains (no match) | 2000 | 0.988 | 1.000 | 1.100 | 10.700 |
| R11 | keyboard_hook_callback, key-up of a swallowed F13 | 2000 | 0.603 | 0.600 | 0.600 | 9.200 |
| R12 | keyboard_hook_callback, unbound A down and up | 2000 | 0.147 | 0.100 | 0.200 | 7.000 |
| R12m | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl down | 2000 | 0.574 | 0.600 | 0.600 | 6.200 |
| R12m2 | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl and LShift down | 2000 | 1.035 | 1.000 | 1.000 | 22.800 |
| R13 | SendMessageTimeoutW(WM_NULL) round trip to the loop with the control window | 1000 | 12.010 | 11.300 | 31.000 | 107.700 |
| R14 | keyboard_hook_callback, unbound A down and up every 1 ms, hook watchdog ticking | 2000 | 0.368 | 0.200 | 1.900 | 6.500 |
| R14c | R14 with no watchdog: same pacing, same post to a queue nobody reads | 2000 | 0.337 | 0.200 | 1.800 | 10.000 |
| R15 | post + peek + dispatch of one message whose procedure reads raw input (rejected design) | 2000 | 2.564 | 2.400 | 7.600 | 37.200 |
| R16 | keyboard_hook_callback, A key-down that wakes the idle hook watchdog | 1000 | 1.620 | 1.500 | 4.800 | 7.500 |
| R17t | GetTickCount, per call (mean of 1000 per sample) | 2000 | 0.001 | 0.001 | 0.002 | 0.006 |
| R17a | GetAsyncKeyState(VK_F13), per call (mean of 1000 per sample) | 2000 | 0.425 | 0.398 | 0.789 | 1.148 |
| R18 | the main thread's read of the modifiers between key events (MainState::resync_if_due) | 2000 | 3.460 | 3.300 | 6.800 | 51.100 |
| R19 | keyboard_hook_callback, unbound A down and up, 50 bindings | 2000 | 0.232 | 0.300 | 0.400 | 13.200 |
| R19 (key-down samples) | keyboard_hook_callback, unbound A down and up, 50 bindings | 1000 | 0.329 | 0.300 | 0.400 | 13.200 |
| R19b | keyboard_hook_callback, F5 key-down whose binding wins, 50 bindings | 2000 | 0.380 | 0.400 | 0.400 | 3.200 |
| R19c | keyboard_hook_callback, F9 key-down of a pending chord, 50 bindings | 2000 | 0.333 | 0.300 | 0.400 | 0.600 |
| R19w | keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions | 2000 | 0.226 | 0.200 | 0.400 | 0.600 |
| R19w (key-down samples) | keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions | 1000 | 0.317 | 0.300 | 0.400 | 0.600 |
| R19e | Engine::on_key, typing script, 50 bindings (mean of 1000 events per sample) | 2000 | 0.113 | 0.111 | 0.147 | 0.404 |
| R20 | Engine::on_key, sequence start and completion (mean of 1000 events per sample) | 2000 | 0.074 | 0.071 | 0.140 | 0.447 |
| R17c | GetClassWord(GCW_ATOM) of the foreground window, per call (mean of 1000 per sample) | 2000 | 0.008 | 0.008 | 0.010 | 0.026 |
| R17g | focus_window_of(the foreground window): GetWindowThreadProcessId + GetGUIThreadInfo, per call (mean of 1000 per sample) | 2000 | 0.302 | 0.290 | 0.578 | 0.812 |
| R17f | GetForegroundWindow, per call (mean of 1000 per sample) | 2000 | 0.002 | 0.002 | 0.002 | 0.006 |
| R17p | PostMessageW to the bench's own message-only window, drained outside the timing | 2000 | 1.136 | 1.000 | 7.500 | 55.000 |
| R27 | keyboard_hook_callback, F13 key-down bound to Text, queued for a recording executor | 2000 | 3.436 | 3.100 | 13.100 | 82.900 |
| R27l | R27 with Launch(exe: "no-such.exe"), its twin | 2000 | 5.643 | 2.800 | 30.500 | 110.500 |
| R28 | keyboard_hook_callback, F13 key-down bound to Paste, queued for a recording executor that drops it behind a waiting Paste (fake clipboard and desk) | 2000 | 2.710 | 2.200 | 7.200 | 132.700 |
| R21 | the build of the masked PressKey(VK_LEFT) batch through input::build_records, no SendInput | 2000 | 0.022 | 0.000 | 0.100 | 0.200 |
| R21v | MapVirtualKeyW(VK_LEFT, MAPVK_VK_TO_VSC_EX), per call (mean of 1000 per sample) | 2000 | 0.296 | 0.274 | 0.626 | 2.719 |
| R22 | carry_out of Decision { mask: true, fire: [PressKey(VK_LEFT)] }, drained outside the timing | 2000 | 0.042 | 0.000 | 0.100 | 1.500 |
