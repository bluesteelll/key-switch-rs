
### H-run5

| Row | What | n | mean us | p50 us | p99 us | max us |
|---|---|---|---|---|---|---|
| R1 | Engine::on_key, typing script | 50000 | 0.048 | 0.000 | 0.100 | 16.600 |
| R2 | Engine::on_key, Tap/Hold and Hold presses | 10000 | 0.082 | 0.100 | 0.200 | 8.500 |
| R3 | Engine::on_timer, armed Holds | 10000 | 0.062 | 0.100 | 0.100 | 21.000 |
| R4 | keyboard_hook_callback, F13 DoNothing + A unbound | 10000 | 0.268 | 0.200 | 0.600 | 11.700 |
| R5 | keyboard_hook_callback, F13 Hold(50) key-down | 200 | 0.230 | 0.200 | 0.300 | 5.200 |
| R6/5 | Hold(5) lateness | 10 | 317.160 | 165.400 | 660.500 | 660.500 |
| R6/20 | Hold(20) lateness | 10 | 278.150 | 236.400 | 602.200 | 602.200 |
| R6/50 | Hold(50) lateness | 10 | 398.870 | 415.800 | 664.200 | 664.200 |
| R6/200 | Hold(200) lateness | 10 | 282.690 | 215.500 | 518.300 | 518.300 |
| R7 | SendMessageTimeoutW(WM_NULL) round trip to the loop | 1000 | 10.107 | 9.000 | 31.600 | 124.100 |
| R9 | keyboard_hook_callback, F13 key-down, when: AppEquals (no match) | 2000 | 0.150 | 0.100 | 0.200 | 5.200 |
| R10 | keyboard_hook_callback, F13 key-down, when: TitleContains (no match) | 2000 | 0.855 | 0.800 | 0.900 | 11.300 |
| R11 | keyboard_hook_callback, key-up of a swallowed F13 | 2000 | 0.592 | 0.600 | 0.600 | 3.100 |
| R12 | keyboard_hook_callback, unbound A down and up | 2000 | 0.147 | 0.100 | 0.200 | 0.400 |
| R12m | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl down | 2000 | 0.573 | 0.600 | 0.600 | 3.300 |
| R12m2 | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl and LShift down | 2000 | 1.004 | 1.000 | 1.100 | 3.600 |
| R13 | SendMessageTimeoutW(WM_NULL) round trip to the loop with the control window | 1000 | 11.011 | 10.600 | 28.800 | 52.800 |
| R14 | keyboard_hook_callback, unbound A down and up every 1 ms, hook watchdog ticking | 2000 | 0.348 | 0.200 | 3.800 | 34.000 |
| R14c | R14 with no watchdog: same pacing, same post to a queue nobody reads | 2000 | 0.446 | 0.200 | 4.300 | 9.400 |
| R15 | post + peek + dispatch of one message whose procedure reads raw input (rejected design) | 2000 | 2.523 | 2.500 | 2.900 | 30.000 |
| R16 | keyboard_hook_callback, A key-down that wakes the idle hook watchdog | 1000 | 1.610 | 1.500 | 5.300 | 6.400 |
| R17t | GetTickCount, per call (mean of 1000 per sample) | 2000 | 0.001 | 0.001 | 0.001 | 0.004 |
| R17a | GetAsyncKeyState(VK_F13), per call (mean of 1000 per sample) | 2000 | 0.447 | 0.413 | 0.977 | 1.503 |
| R18 | the main thread's read of the modifiers between key events (MainState::resync_if_due) | 2000 | 3.895 | 3.400 | 5.100 | 240.100 |
| R19 | keyboard_hook_callback, unbound A down and up, 50 bindings | 2000 | 0.234 | 0.300 | 0.400 | 3.800 |
| R19 (key-down samples) | keyboard_hook_callback, unbound A down and up, 50 bindings | 1000 | 0.327 | 0.300 | 0.400 | 3.800 |
| R19b | keyboard_hook_callback, F5 key-down whose binding wins, 50 bindings | 2000 | 0.422 | 0.400 | 0.600 | 3.100 |
| R19c | keyboard_hook_callback, F9 key-down of a pending chord, 50 bindings | 2000 | 0.345 | 0.300 | 0.400 | 0.600 |
| R19w | keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions | 2000 | 0.231 | 0.300 | 0.400 | 0.400 |
| R19w (key-down samples) | keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions | 1000 | 0.318 | 0.300 | 0.400 | 0.400 |
| R19e | Engine::on_key, typing script, 50 bindings (mean of 1000 events per sample) | 2000 | 0.121 | 0.118 | 0.212 | 0.279 |
| R20 | Engine::on_key, sequence start and completion (mean of 1000 events per sample) | 2000 | 0.075 | 0.069 | 0.130 | 0.166 |
| R17c | GetClassWord(GCW_ATOM) of the foreground window, per call (mean of 1000 per sample) | 2000 | 0.009 | 0.008 | 0.011 | 0.022 |
| R17g | focus_window_of(the foreground window): GetWindowThreadProcessId + GetGUIThreadInfo, per call (mean of 1000 per sample) | 2000 | 0.331 | 0.294 | 0.752 | 1.200 |
| R17f | GetForegroundWindow, per call (mean of 1000 per sample) | 2000 | 0.002 | 0.002 | 0.004 | 0.034 |
| R17p | PostMessageW to the bench's own message-only window, drained outside the timing | 2000 | 1.173 | 1.000 | 8.000 | 31.000 |
| R27 | keyboard_hook_callback, F13 key-down bound to Text, queued for a recording executor | 2000 | 4.158 | 2.800 | 21.700 | 166.600 |
| R27l | R27 with Launch(exe: "no-such.exe"), its twin | 2000 | 3.714 | 2.800 | 22.100 | 75.700 |
| R28 | keyboard_hook_callback, F13 key-down bound to Paste, queued for a recording executor that drops it behind a waiting Paste (fake clipboard and desk) | 2000 | 2.729 | 2.100 | 10.000 | 163.700 |
