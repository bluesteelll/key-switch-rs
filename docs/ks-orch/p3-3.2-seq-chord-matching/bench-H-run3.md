
### H-run3

| Row | What | n | mean us | p50 us | p99 us | max us |
|---|---|---|---|---|---|---|
| R1 | Engine::on_key, typing script | 50000 | 0.047 | 0.000 | 0.100 | 16.500 |
| R2 | Engine::on_key, Tap/Hold and Hold presses | 10000 | 0.123 | 0.100 | 0.300 | 8.800 |
| R3 | Engine::on_timer, armed Holds | 10000 | 0.064 | 0.100 | 0.100 | 21.400 |
| R4 | keyboard_hook_callback, F13 DoNothing + A unbound | 10000 | 0.264 | 0.200 | 0.600 | 7.700 |
| R5 | keyboard_hook_callback, F13 Hold(50) key-down | 200 | 0.226 | 0.200 | 0.300 | 4.800 |
| R6/5 | Hold(5) lateness | 10 | 269.340 | 188.100 | 527.700 | 527.700 |
| R6/20 | Hold(20) lateness | 10 | 331.570 | 365.400 | 517.400 | 517.400 |
| R6/50 | Hold(50) lateness | 10 | 289.570 | 292.100 | 526.900 | 526.900 |
| R6/200 | Hold(200) lateness | 10 | 343.330 | 321.700 | 576.800 | 576.800 |
| R7 | SendMessageTimeoutW(WM_NULL) round trip to the loop | 1000 | 11.668 | 8.900 | 51.100 | 281.100 |
| R9 | keyboard_hook_callback, F13 key-down, when: AppEquals (no match) | 2000 | 0.150 | 0.100 | 0.200 | 5.400 |
| R10 | keyboard_hook_callback, F13 key-down, when: TitleContains (no match) | 2000 | 0.892 | 0.900 | 1.000 | 10.700 |
| R11 | keyboard_hook_callback, key-up of a swallowed F13 | 2000 | 0.693 | 0.600 | 1.200 | 21.600 |
| R12 | keyboard_hook_callback, unbound A down and up | 2000 | 0.142 | 0.100 | 0.200 | 0.400 |
| R12m | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl down | 2000 | 0.574 | 0.600 | 0.600 | 5.100 |
| R12m2 | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl and LShift down | 2000 | 1.002 | 1.000 | 1.100 | 3.500 |
| R13 | SendMessageTimeoutW(WM_NULL) round trip to the loop with the control window | 1000 | 10.723 | 9.800 | 28.400 | 37.200 |
| R14 | keyboard_hook_callback, unbound A down and up every 1 ms, hook watchdog ticking | 2000 | 0.331 | 0.200 | 3.800 | 7.300 |
| R14c | R14 with no watchdog: same pacing, same post to a queue nobody reads | 2000 | 0.339 | 0.200 | 2.900 | 7.100 |
| R15 | post + peek + dispatch of one message whose procedure reads raw input (rejected design) | 2000 | 3.054 | 2.400 | 17.000 | 185.300 |
| R16 | keyboard_hook_callback, A key-down that wakes the idle hook watchdog | 1000 | 1.496 | 1.400 | 5.100 | 6.900 |
| R17t | GetTickCount, per call (mean of 1000 per sample) | 2000 | 0.001 | 0.001 | 0.002 | 0.023 |
| R17a | GetAsyncKeyState(VK_F13), per call (mean of 1000 per sample) | 2000 | 0.443 | 0.410 | 0.979 | 1.654 |
| R18 | the main thread's read of the modifiers between key events (MainState::resync_if_due) | 2000 | 3.867 | 3.400 | 12.300 | 213.200 |
| R19 | keyboard_hook_callback, unbound A down and up, 50 bindings | 2000 | 0.243 | 0.300 | 0.500 | 3.300 |
| R19 (key-down samples) | keyboard_hook_callback, unbound A down and up, 50 bindings | 1000 | 0.341 | 0.300 | 0.600 | 3.000 |
| R19b | keyboard_hook_callback, F5 key-down whose binding wins, 50 bindings | 2000 | 0.442 | 0.400 | 0.700 | 3.600 |
| R19c | keyboard_hook_callback, F9 key-down of a pending chord, 50 bindings | 2000 | 0.348 | 0.300 | 0.400 | 5.700 |
| R19w | keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions | 2000 | 0.231 | 0.300 | 0.400 | 0.600 |
| R19w (key-down samples) | keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions | 1000 | 0.318 | 0.300 | 0.400 | 0.600 |
| R19e | Engine::on_key, typing script, 50 bindings (mean of 1000 events per sample) | 2000 | 0.122 | 0.119 | 0.216 | 0.237 |
| R20 | Engine::on_key, sequence start and completion (mean of 1000 events per sample) | 2000 | 0.072 | 0.069 | 0.128 | 0.139 |
| R17c | GetClassWord(GCW_ATOM) of the foreground window, per call (mean of 1000 per sample) | 2000 | 0.008 | 0.008 | 0.011 | 0.030 |
| R17g | focus_window_of(the foreground window): GetWindowThreadProcessId + GetGUIThreadInfo, per call (mean of 1000 per sample) | 2000 | 0.316 | 0.292 | 0.831 | 1.631 |
| R17f | GetForegroundWindow, per call (mean of 1000 per sample) | 2000 | 0.002 | 0.002 | 0.003 | 0.023 |
| R17p | PostMessageW to the bench's own message-only window, drained outside the timing | 2000 | 1.266 | 1.000 | 7.900 | 116.600 |
| R27 | keyboard_hook_callback, F13 key-down bound to Text, queued for a recording executor | 2000 | 3.498 | 2.700 | 19.600 | 72.500 |
| R27l | R27 with Launch(exe: "no-such.exe"), its twin | 2000 | 6.395 | 2.800 | 41.500 | 159.900 |
| R28 | keyboard_hook_callback, F13 key-down bound to Paste, queued for a recording executor that drops it behind a waiting Paste (fake clipboard and desk) | 2000 | 3.042 | 2.100 | 17.800 | 129.200 |
