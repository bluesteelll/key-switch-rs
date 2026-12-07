
### P-run2

| Row | What | n | mean us | p50 us | p99 us | max us |
|---|---|---|---|---|---|---|
| R1 | Engine::on_key, typing script | 50000 | 0.048 | 0.000 | 0.100 | 18.400 |
| R2 | Engine::on_key, Tap/Hold and Hold presses | 10000 | 0.079 | 0.100 | 0.200 | 8.000 |
| R3 | Engine::on_timer, armed Holds | 10000 | 0.064 | 0.100 | 0.100 | 22.700 |
| R4 | keyboard_hook_callback, F13 DoNothing + A unbound | 10000 | 0.260 | 0.200 | 0.600 | 6.700 |
| R5 | keyboard_hook_callback, F13 Hold(50) key-down | 200 | 0.220 | 0.200 | 0.300 | 3.400 |
| R6/5 | Hold(5) lateness | 10 | 309.660 | 276.800 | 497.800 | 497.800 |
| R6/20 | Hold(20) lateness | 10 | 273.090 | 289.700 | 539.000 | 539.000 |
| R6/50 | Hold(50) lateness | 10 | 362.480 | 349.200 | 493.000 | 493.000 |
| R6/200 | Hold(200) lateness | 10 | 381.430 | 263.900 | 969.600 | 969.600 |
| R7 | SendMessageTimeoutW(WM_NULL) round trip to the loop | 1000 | 11.244 | 9.600 | 48.500 | 155.000 |
| R9 | keyboard_hook_callback, F13 key-down, when: AppEquals (no match) | 2000 | 0.162 | 0.200 | 0.300 | 6.200 |
| R10 | keyboard_hook_callback, F13 key-down, when: TitleContains (no match) | 2000 | 0.945 | 0.900 | 1.000 | 17.200 |
| R11 | keyboard_hook_callback, key-up of a swallowed F13 | 2000 | 0.819 | 0.600 | 1.300 | 112.300 |
| R12 | keyboard_hook_callback, unbound A down and up | 2000 | 0.143 | 0.100 | 0.200 | 0.400 |
| R12m | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl down | 2000 | 0.608 | 0.600 | 0.600 | 16.500 |
| R12m2 | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl and LShift down | 2000 | 1.183 | 1.000 | 1.600 | 72.900 |
| R13 | SendMessageTimeoutW(WM_NULL) round trip to the loop with the control window | 1000 | 12.413 | 11.100 | 36.100 | 167.500 |
| R14 | keyboard_hook_callback, unbound A down and up every 1 ms, hook watchdog ticking | 2000 | 0.319 | 0.200 | 3.300 | 7.000 |
| R14c | R14 with no watchdog: same pacing, same post to a queue nobody reads | 2000 | 0.350 | 0.200 | 4.200 | 9.100 |
| R15 | post + peek + dispatch of one message whose procedure reads raw input (rejected design) | 2000 | 2.892 | 2.400 | 4.900 | 45.900 |
| R16 | keyboard_hook_callback, A key-down that wakes the idle hook watchdog | 1000 | 1.618 | 1.500 | 5.100 | 6.600 |
| R17t | GetTickCount, per call (mean of 1000 per sample) | 2000 | 0.001 | 0.001 | 0.001 | 0.016 |
| R17a | GetAsyncKeyState(VK_F13), per call (mean of 1000 per sample) | 2000 | 0.456 | 0.413 | 0.965 | 2.626 |
| R18 | the main thread's read of the modifiers between key events (MainState::resync_if_due) | 2000 | 3.613 | 3.400 | 6.700 | 48.000 |
| R19 | keyboard_hook_callback, unbound A down and up, 50 bindings | 2000 | 0.242 | 0.300 | 0.400 | 5.400 |
| R19 (key-down samples) | keyboard_hook_callback, unbound A down and up, 50 bindings | 1000 | 0.341 | 0.300 | 0.400 | 5.400 |
| R19b | keyboard_hook_callback, F5 key-down whose binding wins, 50 bindings | 2000 | 0.506 | 0.500 | 0.900 | 8.600 |
| R19c | keyboard_hook_callback, F9 key-down of a pending chord, 50 bindings | 2000 | 0.368 | 0.400 | 0.400 | 0.700 |
| R19w | keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions | 2000 | 1.330 | 0.300 | 4.100 | 6.400 |
| R19w (key-down samples) | keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions | 1000 | 2.518 | 2.500 | 4.200 | 6.400 |
| R19e | Engine::on_key, typing script, 50 bindings (mean of 1000 events per sample) | 2000 | 0.133 | 0.127 | 0.238 | 0.251 |
| R20 | Engine::on_key, sequence start and completion (mean of 1000 events per sample) | 2000 | 0.080 | 0.073 | 0.135 | 0.169 |
| R17c | GetClassWord(GCW_ATOM) of the foreground window, per call (mean of 1000 per sample) | 2000 | 0.010 | 0.010 | 0.011 | 0.021 |
| R17g | focus_window_of(the foreground window): GetWindowThreadProcessId + GetGUIThreadInfo, per call (mean of 1000 per sample) | 2000 | 0.325 | 0.294 | 0.769 | 1.312 |
| R17f | GetForegroundWindow, per call (mean of 1000 per sample) | 2000 | 0.002 | 0.002 | 0.003 | 0.007 |
| R17p | PostMessageW to the bench's own message-only window, drained outside the timing | 2000 | 1.152 | 1.000 | 2.800 | 61.800 |
| R27 | keyboard_hook_callback, F13 key-down bound to Text, queued for a recording executor | 2000 | 3.509 | 2.700 | 19.100 | 52.500 |
| R27l | R27 with Launch(exe: "no-such.exe"), its twin | 2000 | 3.540 | 2.800 | 18.500 | 75.300 |
| R28 | keyboard_hook_callback, F13 key-down bound to Paste, queued for a recording executor that drops it behind a waiting Paste (fake clipboard and desk) | 2000 | 3.574 | 2.500 | 15.900 | 154.500 |
