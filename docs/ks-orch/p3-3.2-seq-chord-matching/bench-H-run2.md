
### H-run2

| Row | What | n | mean us | p50 us | p99 us | max us |
|---|---|---|---|---|---|---|
| R1 | Engine::on_key, typing script | 50000 | 0.047 | 0.000 | 0.100 | 16.900 |
| R2 | Engine::on_key, Tap/Hold and Hold presses | 10000 | 0.081 | 0.100 | 0.200 | 9.100 |
| R3 | Engine::on_timer, armed Holds | 10000 | 0.061 | 0.100 | 0.100 | 20.900 |
| R4 | keyboard_hook_callback, F13 DoNothing + A unbound | 10000 | 0.269 | 0.200 | 0.600 | 14.400 |
| R5 | keyboard_hook_callback, F13 Hold(50) key-down | 200 | 0.358 | 0.300 | 0.400 | 7.500 |
| R6/5 | Hold(5) lateness | 10 | 290.780 | 267.700 | 518.200 | 518.200 |
| R6/20 | Hold(20) lateness | 10 | 345.250 | 307.000 | 553.200 | 553.200 |
| R6/50 | Hold(50) lateness | 10 | 276.050 | 208.700 | 535.300 | 535.300 |
| R6/200 | Hold(200) lateness | 10 | 374.490 | 403.100 | 553.500 | 553.500 |
| R7 | SendMessageTimeoutW(WM_NULL) round trip to the loop | 1000 | 10.885 | 9.600 | 38.000 | 172.900 |
| R9 | keyboard_hook_callback, F13 key-down, when: AppEquals (no match) | 2000 | 0.150 | 0.100 | 0.200 | 5.000 |
| R10 | keyboard_hook_callback, F13 key-down, when: TitleContains (no match) | 2000 | 0.949 | 0.900 | 1.000 | 10.800 |
| R11 | keyboard_hook_callback, key-up of a swallowed F13 | 2000 | 0.592 | 0.600 | 0.600 | 2.000 |
| R12 | keyboard_hook_callback, unbound A down and up | 2000 | 0.142 | 0.100 | 0.200 | 0.300 |
| R12m | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl down | 2000 | 0.703 | 0.600 | 1.200 | 24.400 |
| R12m2 | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl and LShift down | 2000 | 1.242 | 1.000 | 2.000 | 66.500 |
| R13 | SendMessageTimeoutW(WM_NULL) round trip to the loop with the control window | 1000 | 13.632 | 11.100 | 60.500 | 155.400 |
| R14 | keyboard_hook_callback, unbound A down and up every 1 ms, hook watchdog ticking | 2000 | 0.419 | 0.200 | 4.100 | 7.600 |
| R14c | R14 with no watchdog: same pacing, same post to a queue nobody reads | 2000 | 0.400 | 0.200 | 4.500 | 11.500 |
| R15 | post + peek + dispatch of one message whose procedure reads raw input (rejected design) | 2000 | 2.524 | 2.500 | 2.900 | 34.400 |
| R16 | keyboard_hook_callback, A key-down that wakes the idle hook watchdog | 1000 | 1.699 | 1.500 | 5.200 | 6.800 |
| R17t | GetTickCount, per call (mean of 1000 per sample) | 2000 | 0.001 | 0.001 | 0.001 | 0.009 |
| R17a | GetAsyncKeyState(VK_F13), per call (mean of 1000 per sample) | 2000 | 0.451 | 0.411 | 1.028 | 1.673 |
| R18 | the main thread's read of the modifiers between key events (MainState::resync_if_due) | 2000 | 3.933 | 3.400 | 9.000 | 172.100 |
| R19 | keyboard_hook_callback, unbound A down and up, 50 bindings | 2000 | 0.236 | 0.300 | 0.400 | 5.600 |
| R19 (key-down samples) | keyboard_hook_callback, unbound A down and up, 50 bindings | 1000 | 0.331 | 0.300 | 0.400 | 5.600 |
| R19b | keyboard_hook_callback, F5 key-down whose binding wins, 50 bindings | 2000 | 0.426 | 0.400 | 0.700 | 3.400 |
| R19c | keyboard_hook_callback, F9 key-down of a pending chord, 50 bindings | 2000 | 0.349 | 0.300 | 0.400 | 0.600 |
| R19w | keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions | 2000 | 0.231 | 0.200 | 0.400 | 0.500 |
| R19w (key-down samples) | keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions | 1000 | 0.321 | 0.300 | 0.400 | 0.500 |
| R19e | Engine::on_key, typing script, 50 bindings (mean of 1000 events per sample) | 2000 | 0.120 | 0.117 | 0.199 | 0.232 |
| R20 | Engine::on_key, sequence start and completion (mean of 1000 events per sample) | 2000 | 0.074 | 0.070 | 0.124 | 0.168 |
| R17c | GetClassWord(GCW_ATOM) of the foreground window, per call (mean of 1000 per sample) | 2000 | 0.009 | 0.008 | 0.013 | 0.033 |
| R17g | focus_window_of(the foreground window): GetWindowThreadProcessId + GetGUIThreadInfo, per call (mean of 1000 per sample) | 2000 | 0.317 | 0.293 | 0.747 | 1.108 |
| R17f | GetForegroundWindow, per call (mean of 1000 per sample) | 2000 | 0.002 | 0.002 | 0.002 | 0.005 |
| R17p | PostMessageW to the bench's own message-only window, drained outside the timing | 2000 | 1.376 | 1.000 | 12.100 | 119.600 |
| R27 | keyboard_hook_callback, F13 key-down bound to Text, queued for a recording executor | 2000 | 3.518 | 2.700 | 19.700 | 74.800 |
| R27l | R27 with Launch(exe: "no-such.exe"), its twin | 2000 | 3.320 | 2.700 | 17.400 | 102.400 |
| R28 | keyboard_hook_callback, F13 key-down bound to Paste, queued for a recording executor that drops it behind a waiting Paste (fake clipboard and desk) | 2000 | 2.868 | 2.100 | 18.400 | 60.000 |
