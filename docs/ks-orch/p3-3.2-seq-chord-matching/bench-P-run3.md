
### P-run3

| Row | What | n | mean us | p50 us | p99 us | max us |
|---|---|---|---|---|---|---|
| R1 | Engine::on_key, typing script | 50000 | 0.050 | 0.000 | 0.100 | 39.400 |
| R2 | Engine::on_key, Tap/Hold and Hold presses | 10000 | 0.087 | 0.100 | 0.200 | 8.300 |
| R3 | Engine::on_timer, armed Holds | 10000 | 0.066 | 0.100 | 0.100 | 22.600 |
| R4 | keyboard_hook_callback, F13 DoNothing + A unbound | 10000 | 0.286 | 0.200 | 0.700 | 49.600 |
| R5 | keyboard_hook_callback, F13 Hold(50) key-down | 200 | 0.239 | 0.200 | 0.500 | 5.300 |
| R6/5 | Hold(5) lateness | 10 | 234.150 | 158.900 | 506.300 | 506.300 |
| R6/20 | Hold(20) lateness | 10 | 317.360 | 287.900 | 507.500 | 507.500 |
| R6/50 | Hold(50) lateness | 10 | 379.490 | 257.900 | 1095.400 | 1095.400 |
| R6/200 | Hold(200) lateness | 10 | 347.050 | 302.900 | 643.500 | 643.500 |
| R7 | SendMessageTimeoutW(WM_NULL) round trip to the loop | 1000 | 11.017 | 9.000 | 43.900 | 190.900 |
| R9 | keyboard_hook_callback, F13 key-down, when: AppEquals (no match) | 2000 | 0.167 | 0.100 | 0.200 | 33.100 |
| R10 | keyboard_hook_callback, F13 key-down, when: TitleContains (no match) | 2000 | 0.825 | 0.800 | 0.900 | 8.500 |
| R11 | keyboard_hook_callback, key-up of a swallowed F13 | 2000 | 0.582 | 0.600 | 0.600 | 4.100 |
| R12 | keyboard_hook_callback, unbound A down and up | 2000 | 0.139 | 0.100 | 0.200 | 0.300 |
| R12m | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl down | 2000 | 0.620 | 0.600 | 0.600 | 16.900 |
| R12m2 | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl and LShift down | 2000 | 1.171 | 1.000 | 3.500 | 42.000 |
| R13 | SendMessageTimeoutW(WM_NULL) round trip to the loop with the control window | 1000 | 12.100 | 9.900 | 54.600 | 229.500 |
| R14 | keyboard_hook_callback, unbound A down and up every 1 ms, hook watchdog ticking | 2000 | 0.303 | 0.200 | 2.400 | 8.000 |
| R14c | R14 with no watchdog: same pacing, same post to a queue nobody reads | 2000 | 0.326 | 0.200 | 3.900 | 6.600 |
| R15 | post + peek + dispatch of one message whose procedure reads raw input (rejected design) | 2000 | 2.916 | 2.400 | 22.100 | 53.000 |
| R16 | keyboard_hook_callback, A key-down that wakes the idle hook watchdog | 1000 | 1.409 | 1.300 | 4.900 | 6.800 |
| R17t | GetTickCount, per call (mean of 1000 per sample) | 2000 | 0.001 | 0.001 | 0.001 | 0.007 |
| R17a | GetAsyncKeyState(VK_F13), per call (mean of 1000 per sample) | 2000 | 0.441 | 0.409 | 0.996 | 1.404 |
| R18 | the main thread's read of the modifiers between key events (MainState::resync_if_due) | 2000 | 3.907 | 3.400 | 12.400 | 196.500 |
| R19 | keyboard_hook_callback, unbound A down and up, 50 bindings | 2000 | 0.252 | 0.300 | 0.400 | 5.000 |
| R19 (key-down samples) | keyboard_hook_callback, unbound A down and up, 50 bindings | 1000 | 0.358 | 0.400 | 0.500 | 4.500 |
| R19b | keyboard_hook_callback, F5 key-down whose binding wins, 50 bindings | 2000 | 0.458 | 0.500 | 0.500 | 2.900 |
| R19c | keyboard_hook_callback, F9 key-down of a pending chord, 50 bindings | 2000 | 0.370 | 0.400 | 0.400 | 3.700 |
| R19w | keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions | 2000 | 1.344 | 0.300 | 2.700 | 5.500 |
| R19w (key-down samples) | keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions | 1000 | 2.543 | 2.500 | 2.900 | 5.500 |
| R19e | Engine::on_key, typing script, 50 bindings (mean of 1000 events per sample) | 2000 | 0.133 | 0.127 | 0.236 | 0.250 |
| R20 | Engine::on_key, sequence start and completion (mean of 1000 events per sample) | 2000 | 0.073 | 0.072 | 0.117 | 0.128 |
| R17c | GetClassWord(GCW_ATOM) of the foreground window, per call (mean of 1000 per sample) | 2000 | 0.008 | 0.008 | 0.010 | 0.020 |
| R17g | focus_window_of(the foreground window): GetWindowThreadProcessId + GetGUIThreadInfo, per call (mean of 1000 per sample) | 2000 | 0.321 | 0.293 | 0.851 | 1.523 |
| R17f | GetForegroundWindow, per call (mean of 1000 per sample) | 2000 | 0.002 | 0.002 | 0.004 | 0.008 |
| R17p | PostMessageW to the bench's own message-only window, drained outside the timing | 2000 | 1.168 | 1.000 | 8.800 | 38.300 |
| R27 | keyboard_hook_callback, F13 key-down bound to Text, queued for a recording executor | 2000 | 3.268 | 2.700 | 15.900 | 57.100 |
| R27l | R27 with Launch(exe: "no-such.exe"), its twin | 2000 | 3.891 | 2.800 | 20.700 | 168.900 |
| R28 | keyboard_hook_callback, F13 key-down bound to Paste, queued for a recording executor that drops it behind a waiting Paste (fake clipboard and desk) | 2000 | 3.558 | 2.100 | 15.000 | 83.900 |
