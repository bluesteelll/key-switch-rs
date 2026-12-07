
### H-run1

| Row | What | n | mean us | p50 us | p99 us | max us |
|---|---|---|---|---|---|---|
| R1 | Engine::on_key, typing script | 50000 | 0.048 | 0.000 | 0.100 | 41.800 |
| R2 | Engine::on_key, Tap/Hold and Hold presses | 10000 | 0.090 | 0.100 | 0.200 | 8.700 |
| R3 | Engine::on_timer, armed Holds | 10000 | 0.062 | 0.100 | 0.100 | 19.700 |
| R4 | keyboard_hook_callback, F13 DoNothing + A unbound | 10000 | 0.272 | 0.200 | 0.600 | 14.700 |
| R5 | keyboard_hook_callback, F13 Hold(50) key-down | 200 | 0.240 | 0.200 | 0.300 | 7.100 |
| R6/5 | Hold(5) lateness | 10 | 277.820 | 223.200 | 522.000 | 522.000 |
| R6/20 | Hold(20) lateness | 10 | 368.200 | 301.700 | 798.000 | 798.000 |
| R6/50 | Hold(50) lateness | 10 | 289.710 | 317.600 | 512.300 | 512.300 |
| R6/200 | Hold(200) lateness | 10 | 399.960 | 464.600 | 574.400 | 574.400 |
| R7 | SendMessageTimeoutW(WM_NULL) round trip to the loop | 1000 | 11.085 | 8.000 | 49.600 | 217.400 |
| R9 | keyboard_hook_callback, F13 key-down, when: AppEquals (no match) | 2000 | 0.149 | 0.100 | 0.200 | 4.300 |
| R10 | keyboard_hook_callback, F13 key-down, when: TitleContains (no match) | 2000 | 0.857 | 0.900 | 0.900 | 9.100 |
| R11 | keyboard_hook_callback, key-up of a swallowed F13 | 2000 | 0.592 | 0.600 | 0.600 | 2.900 |
| R12 | keyboard_hook_callback, unbound A down and up | 2000 | 0.143 | 0.100 | 0.200 | 0.300 |
| R12m | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl down | 2000 | 0.582 | 0.600 | 0.600 | 8.300 |
| R12m2 | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl and LShift down | 2000 | 1.013 | 1.000 | 1.100 | 8.500 |
| R13 | SendMessageTimeoutW(WM_NULL) round trip to the loop with the control window | 1000 | 11.025 | 9.400 | 32.700 | 127.800 |
| R14 | keyboard_hook_callback, unbound A down and up every 1 ms, hook watchdog ticking | 2000 | 0.364 | 0.200 | 4.100 | 12.100 |
| R14c | R14 with no watchdog: same pacing, same post to a queue nobody reads | 2000 | 0.365 | 0.200 | 4.300 | 7.100 |
| R15 | post + peek + dispatch of one message whose procedure reads raw input (rejected design) | 2000 | 3.607 | 2.500 | 29.900 | 144.100 |
| R16 | keyboard_hook_callback, A key-down that wakes the idle hook watchdog | 1000 | 1.603 | 1.500 | 5.600 | 9.900 |
| R17t | GetTickCount, per call (mean of 1000 per sample) | 2000 | 0.001 | 0.001 | 0.001 | 0.005 |
| R17a | GetAsyncKeyState(VK_F13), per call (mean of 1000 per sample) | 2000 | 0.443 | 0.406 | 1.011 | 1.335 |
| R18 | the main thread's read of the modifiers between key events (MainState::resync_if_due) | 2000 | 3.600 | 3.400 | 5.400 | 51.400 |
| R19 | keyboard_hook_callback, unbound A down and up, 50 bindings | 2000 | 0.234 | 0.300 | 0.400 | 3.300 |
| R19 (key-down samples) | keyboard_hook_callback, unbound A down and up, 50 bindings | 1000 | 0.328 | 0.300 | 0.400 | 3.300 |
| R19b | keyboard_hook_callback, F5 key-down whose binding wins, 50 bindings | 2000 | 0.432 | 0.400 | 0.500 | 10.200 |
| R19c | keyboard_hook_callback, F9 key-down of a pending chord, 50 bindings | 2000 | 0.398 | 0.300 | 0.800 | 2.500 |
| R19w | keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions | 2000 | 0.220 | 0.200 | 0.400 | 1.100 |
| R19w (key-down samples) | keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions | 1000 | 0.308 | 0.300 | 0.400 | 1.100 |
| R19e | Engine::on_key, typing script, 50 bindings (mean of 1000 events per sample) | 2000 | 0.121 | 0.118 | 0.215 | 0.262 |
| R20 | Engine::on_key, sequence start and completion (mean of 1000 events per sample) | 2000 | 0.073 | 0.069 | 0.131 | 0.165 |
| R17c | GetClassWord(GCW_ATOM) of the foreground window, per call (mean of 1000 per sample) | 2000 | 0.008 | 0.008 | 0.010 | 0.014 |
| R17g | focus_window_of(the foreground window): GetWindowThreadProcessId + GetGUIThreadInfo, per call (mean of 1000 per sample) | 2000 | 0.315 | 0.292 | 0.759 | 1.159 |
| R17f | GetForegroundWindow, per call (mean of 1000 per sample) | 2000 | 0.002 | 0.002 | 0.004 | 0.010 |
| R17p | PostMessageW to the bench's own message-only window, drained outside the timing | 2000 | 0.982 | 1.000 | 1.100 | 16.800 |
| R27 | keyboard_hook_callback, F13 key-down bound to Text, queued for a recording executor | 2000 | 3.718 | 2.900 | 18.500 | 127.700 |
| R27l | R27 with Launch(exe: "no-such.exe"), its twin | 2000 | 3.969 | 2.800 | 23.100 | 119.200 |
| R28 | keyboard_hook_callback, F13 key-down bound to Paste, queued for a recording executor that drops it behind a waiting Paste (fake clipboard and desk) | 2000 | 2.615 | 2.100 | 12.400 | 63.400 |
