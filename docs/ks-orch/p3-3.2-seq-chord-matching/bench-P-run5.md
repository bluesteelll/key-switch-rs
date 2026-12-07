
### P-run5

| Row | What | n | mean us | p50 us | p99 us | max us |
|---|---|---|---|---|---|---|
| R1 | Engine::on_key, typing script | 50000 | 0.049 | 0.000 | 0.100 | 18.100 |
| R2 | Engine::on_key, Tap/Hold and Hold presses | 10000 | 0.087 | 0.100 | 0.200 | 8.300 |
| R3 | Engine::on_timer, armed Holds | 10000 | 0.066 | 0.100 | 0.100 | 25.400 |
| R4 | keyboard_hook_callback, F13 DoNothing + A unbound | 10000 | 0.272 | 0.200 | 0.600 | 16.900 |
| R5 | keyboard_hook_callback, F13 Hold(50) key-down | 200 | 0.228 | 0.200 | 0.300 | 5.600 |
| R6/5 | Hold(5) lateness | 10 | 291.420 | 221.800 | 528.300 | 528.300 |
| R6/20 | Hold(20) lateness | 10 | 348.300 | 243.200 | 513.000 | 513.000 |
| R6/50 | Hold(50) lateness | 10 | 311.580 | 330.200 | 534.200 | 534.200 |
| R6/200 | Hold(200) lateness | 10 | 298.950 | 234.900 | 519.900 | 519.900 |
| R7 | SendMessageTimeoutW(WM_NULL) round trip to the loop | 1000 | 10.541 | 9.500 | 31.700 | 62.900 |
| R9 | keyboard_hook_callback, F13 key-down, when: AppEquals (no match) | 2000 | 0.150 | 0.100 | 0.200 | 6.700 |
| R10 | keyboard_hook_callback, F13 key-down, when: TitleContains (no match) | 2000 | 0.882 | 0.800 | 1.700 | 10.300 |
| R11 | keyboard_hook_callback, key-up of a swallowed F13 | 2000 | 0.605 | 0.600 | 0.900 | 12.900 |
| R12 | keyboard_hook_callback, unbound A down and up | 2000 | 0.142 | 0.100 | 0.200 | 7.300 |
| R12m | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl down | 2000 | 0.568 | 0.600 | 0.600 | 6.900 |
| R12m2 | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl and LShift down | 2000 | 1.081 | 1.000 | 2.000 | 41.400 |
| R13 | SendMessageTimeoutW(WM_NULL) round trip to the loop with the control window | 1000 | 12.707 | 9.800 | 62.000 | 292.700 |
| R14 | keyboard_hook_callback, unbound A down and up every 1 ms, hook watchdog ticking | 2000 | 0.328 | 0.200 | 3.900 | 7.400 |
| R14c | R14 with no watchdog: same pacing, same post to a queue nobody reads | 2000 | 0.363 | 0.200 | 4.000 | 10.500 |
| R15 | post + peek + dispatch of one message whose procedure reads raw input (rejected design) | 2000 | 2.522 | 2.400 | 3.200 | 45.200 |
| R16 | keyboard_hook_callback, A key-down that wakes the idle hook watchdog | 1000 | 1.593 | 1.500 | 5.200 | 7.100 |
| R17t | GetTickCount, per call (mean of 1000 per sample) | 2000 | 0.001 | 0.001 | 0.001 | 0.011 |
| R17a | GetAsyncKeyState(VK_F13), per call (mean of 1000 per sample) | 2000 | 0.459 | 0.414 | 1.172 | 2.691 |
| R18 | the main thread's read of the modifiers between key events (MainState::resync_if_due) | 2000 | 3.841 | 3.400 | 8.500 | 180.900 |
| R19 | keyboard_hook_callback, unbound A down and up, 50 bindings | 2000 | 0.249 | 0.300 | 0.400 | 4.400 |
| R19 (key-down samples) | keyboard_hook_callback, unbound A down and up, 50 bindings | 1000 | 0.350 | 0.300 | 0.400 | 4.400 |
| R19b | keyboard_hook_callback, F5 key-down whose binding wins, 50 bindings | 2000 | 0.454 | 0.500 | 0.600 | 3.300 |
| R19c | keyboard_hook_callback, F9 key-down of a pending chord, 50 bindings | 2000 | 0.377 | 0.400 | 0.600 | 7.700 |
| R19w | keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions | 2000 | 1.297 | 0.200 | 2.500 | 6.900 |
| R19w (key-down samples) | keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions | 1000 | 2.449 | 2.400 | 2.600 | 6.900 |
| R19e | Engine::on_key, typing script, 50 bindings (mean of 1000 events per sample) | 2000 | 0.132 | 0.128 | 0.238 | 0.284 |
| R20 | Engine::on_key, sequence start and completion (mean of 1000 events per sample) | 2000 | 0.074 | 0.072 | 0.124 | 0.197 |
| R17c | GetClassWord(GCW_ATOM) of the foreground window, per call (mean of 1000 per sample) | 2000 | 0.008 | 0.008 | 0.011 | 0.027 |
| R17g | focus_window_of(the foreground window): GetWindowThreadProcessId + GetGUIThreadInfo, per call (mean of 1000 per sample) | 2000 | 0.318 | 0.293 | 0.833 | 1.300 |
| R17f | GetForegroundWindow, per call (mean of 1000 per sample) | 2000 | 0.002 | 0.002 | 0.002 | 0.005 |
| R17p | PostMessageW to the bench's own message-only window, drained outside the timing | 2000 | 1.125 | 1.000 | 2.500 | 100.800 |
| R27 | keyboard_hook_callback, F13 key-down bound to Text, queued for a recording executor | 2000 | 4.083 | 3.100 | 22.500 | 116.700 |
| R27l | R27 with Launch(exe: "no-such.exe"), its twin | 2000 | 3.333 | 2.700 | 19.200 | 94.700 |
| R28 | keyboard_hook_callback, F13 key-down bound to Paste, queued for a recording executor that drops it behind a waiting Paste (fake clipboard and desk) | 2000 | 2.891 | 2.100 | 13.600 | 108.200 |
