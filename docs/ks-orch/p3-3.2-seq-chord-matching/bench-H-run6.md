
### H-run6

| Row | What | n | mean us | p50 us | p99 us | max us |
|---|---|---|---|---|---|---|
| R1 | Engine::on_key, typing script | 50000 | 0.047 | 0.000 | 0.100 | 16.700 |
| R2 | Engine::on_key, Tap/Hold and Hold presses | 10000 | 0.089 | 0.100 | 0.200 | 8.600 |
| R3 | Engine::on_timer, armed Holds | 10000 | 0.062 | 0.100 | 0.100 | 20.700 |
| R4 | keyboard_hook_callback, F13 DoNothing + A unbound | 10000 | 0.263 | 0.200 | 0.600 | 7.700 |
| R5 | keyboard_hook_callback, F13 Hold(50) key-down | 200 | 0.231 | 0.200 | 0.300 | 4.900 |
| R6/5 | Hold(5) lateness | 10 | 227.250 | 115.600 | 602.300 | 602.300 |
| R6/20 | Hold(20) lateness | 10 | 280.640 | 143.300 | 927.200 | 927.200 |
| R6/50 | Hold(50) lateness | 10 | 326.160 | 326.600 | 466.800 | 466.800 |
| R6/200 | Hold(200) lateness | 10 | 311.870 | 298.700 | 589.000 | 589.000 |
| R7 | SendMessageTimeoutW(WM_NULL) round trip to the loop | 1000 | 16.273 | 10.100 | 101.700 | 221.500 |
| R9 | keyboard_hook_callback, F13 key-down, when: AppEquals (no match) | 2000 | 0.151 | 0.100 | 0.200 | 5.800 |
| R10 | keyboard_hook_callback, F13 key-down, when: TitleContains (no match) | 2000 | 0.853 | 0.800 | 0.900 | 11.200 |
| R11 | keyboard_hook_callback, key-up of a swallowed F13 | 2000 | 0.594 | 0.600 | 0.600 | 3.100 |
| R12 | keyboard_hook_callback, unbound A down and up | 2000 | 0.143 | 0.100 | 0.200 | 0.300 |
| R12m | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl down | 2000 | 0.572 | 0.600 | 0.600 | 0.800 |
| R12m2 | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl and LShift down | 2000 | 1.018 | 1.000 | 1.100 | 14.700 |
| R13 | SendMessageTimeoutW(WM_NULL) round trip to the loop with the control window | 1000 | 10.976 | 9.600 | 49.600 | 152.800 |
| R14 | keyboard_hook_callback, unbound A down and up every 1 ms, hook watchdog ticking | 2000 | 0.360 | 0.200 | 4.200 | 7.800 |
| R14c | R14 with no watchdog: same pacing, same post to a queue nobody reads | 2000 | 0.367 | 0.200 | 4.400 | 11.600 |
| R15 | post + peek + dispatch of one message whose procedure reads raw input (rejected design) | 2000 | 2.749 | 2.400 | 3.500 | 169.800 |
| R16 | keyboard_hook_callback, A key-down that wakes the idle hook watchdog | 1000 | 1.729 | 1.500 | 5.500 | 7.600 |
| R17t | GetTickCount, per call (mean of 1000 per sample) | 2000 | 0.001 | 0.001 | 0.001 | 0.003 |
| R17a | GetAsyncKeyState(VK_F13), per call (mean of 1000 per sample) | 2000 | 0.450 | 0.419 | 0.999 | 1.376 |
| R18 | the main thread's read of the modifiers between key events (MainState::resync_if_due) | 2000 | 3.698 | 3.400 | 5.700 | 78.100 |
| R19 | keyboard_hook_callback, unbound A down and up, 50 bindings | 2000 | 0.302 | 0.300 | 0.700 | 5.200 |
| R19 (key-down samples) | keyboard_hook_callback, unbound A down and up, 50 bindings | 1000 | 0.452 | 0.500 | 0.700 | 5.200 |
| R19b | keyboard_hook_callback, F5 key-down whose binding wins, 50 bindings | 2000 | 0.422 | 0.400 | 0.700 | 3.200 |
| R19c | keyboard_hook_callback, F9 key-down of a pending chord, 50 bindings | 2000 | 0.341 | 0.300 | 0.400 | 1.000 |
| R19w | keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions | 2000 | 0.234 | 0.300 | 0.500 | 0.800 |
| R19w (key-down samples) | keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions | 1000 | 0.323 | 0.300 | 0.700 | 0.800 |
| R19e | Engine::on_key, typing script, 50 bindings (mean of 1000 events per sample) | 2000 | 0.125 | 0.119 | 0.220 | 0.265 |
| R20 | Engine::on_key, sequence start and completion (mean of 1000 events per sample) | 2000 | 0.077 | 0.073 | 0.132 | 0.205 |
| R17c | GetClassWord(GCW_ATOM) of the foreground window, per call (mean of 1000 per sample) | 2000 | 0.008 | 0.008 | 0.011 | 0.023 |
| R17g | focus_window_of(the foreground window): GetWindowThreadProcessId + GetGUIThreadInfo, per call (mean of 1000 per sample) | 2000 | 0.325 | 0.304 | 0.733 | 1.269 |
| R17f | GetForegroundWindow, per call (mean of 1000 per sample) | 2000 | 0.002 | 0.002 | 0.002 | 0.036 |
| R17p | PostMessageW to the bench's own message-only window, drained outside the timing | 2000 | 1.000 | 1.000 | 1.200 | 12.100 |
| R27 | keyboard_hook_callback, F13 key-down bound to Text, queued for a recording executor | 2000 | 4.095 | 3.200 | 17.600 | 132.800 |
| R27l | R27 with Launch(exe: "no-such.exe"), its twin | 2000 | 3.855 | 3.200 | 18.700 | 128.600 |
| R28 | keyboard_hook_callback, F13 key-down bound to Paste, queued for a recording executor that drops it behind a waiting Paste (fake clipboard and desk) | 2000 | 2.889 | 2.100 | 18.500 | 100.300 |
