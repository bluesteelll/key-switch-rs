
### P run 2

| Row | What | n | mean us | p50 us | p99 us | max us |
|---|---|---|---|---|---|---|
| R1 | Engine::on_key, typing script | 50000 | 0.048 | 0.000 | 0.100 | 26.900 |
| R2 | Engine::on_key, Tap/Hold and Hold presses | 10000 | 0.100 | 0.100 | 0.200 | 9.100 |
| R3 | Engine::on_timer, armed Holds | 10000 | 0.084 | 0.100 | 0.200 | 52.000 |
| R4 | keyboard_hook_callback, F13 DoNothing + A unbound | 10000 | 0.263 | 0.200 | 0.600 | 11.000 |
| R5 | keyboard_hook_callback, F13 Hold(50) key-down | 200 | 0.228 | 0.200 | 0.300 | 3.500 |
| R6/5 | Hold(5) lateness | 10 | 137.480 | 57.500 | 496.700 | 496.700 |
| R6/20 | Hold(20) lateness | 10 | 284.870 | 189.800 | 530.300 | 530.300 |
| R6/50 | Hold(50) lateness | 10 | 386.490 | 367.000 | 662.000 | 662.000 |
| R6/200 | Hold(200) lateness | 10 | 381.730 | 398.700 | 533.000 | 533.000 |
| R7 | SendMessageTimeoutW(WM_NULL) round trip to the loop | 1000 | 10.085 | 9.400 | 23.800 | 63.800 |
| R9 | keyboard_hook_callback, F13 key-down, when: AppEquals (no match) | 2000 | 0.151 | 0.100 | 0.200 | 7.000 |
| R10 | keyboard_hook_callback, F13 key-down, when: TitleContains (no match) | 2000 | 0.311 | 0.300 | 0.400 | 7.300 |
| R11 | keyboard_hook_callback, key-up of a swallowed F13 | 2000 | 0.810 | 0.600 | 1.200 | 100.500 |
| R12 | keyboard_hook_callback, unbound A down and up | 2000 | 0.139 | 0.100 | 0.200 | 4.400 |
| R12m | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl down | 2000 | 0.616 | 0.600 | 1.100 | 14.000 |
| R12m2 | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl and LShift down | 2000 | 0.985 | 1.000 | 1.000 | 7.800 |
| R13 | SendMessageTimeoutW(WM_NULL) round trip to the loop with the control window | 1000 | 10.364 | 9.700 | 24.700 | 63.700 |
| R14 | keyboard_hook_callback, unbound A down and up every 1 ms, hook watchdog ticking | 2000 | 0.344 | 0.200 | 3.200 | 6.400 |
| R14c | R14 with no watchdog: same pacing, same post to a queue nobody reads | 2000 | 0.263 | 0.200 | 2.400 | 7.300 |
| R15 | post + peek + dispatch of one message whose procedure reads raw input (rejected design) | 2000 | 2.576 | 2.400 | 3.800 | 32.600 |
| R16 | keyboard_hook_callback, A key-down that wakes the idle hook watchdog | 1000 | 1.794 | 1.500 | 5.300 | 7.200 |
| R17t | GetTickCount, per call (mean of 1000 per sample) | 2000 | 0.001 | 0.001 | 0.001 | 0.003 |
| R17a | GetAsyncKeyState(VK_F13), per call (mean of 1000 per sample) | 2000 | 0.425 | 0.412 | 0.708 | 1.478 |
| R18 | the main thread's read of the modifiers between key events (MainState::resync_if_due) | 2000 | 3.557 | 3.400 | 6.500 | 28.600 |
| R19 | keyboard_hook_callback, unbound A down and up, 50 bindings | 2000 | 0.238 | 0.300 | 0.400 | 2.800 |
| R19 (key-down samples) | keyboard_hook_callback, unbound A down and up, 50 bindings | 1000 | 0.335 | 0.300 | 0.500 | 2.800 |
| R19b | keyboard_hook_callback, F5 key-down whose binding wins, 50 bindings | 2000 | 0.447 | 0.400 | 0.600 | 3.200 |
| R19c | keyboard_hook_callback, F9 key-down of a pending chord, 50 bindings | 2000 | 0.369 | 0.400 | 0.500 | 2.400 |
| R19w | keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions | 2000 | 0.236 | 0.200 | 0.400 | 0.500 |
| R19w (key-down samples) | keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions | 1000 | 0.333 | 0.300 | 0.400 | 0.500 |
| R19e | Engine::on_key, typing script, 50 bindings (mean of 1000 events per sample) | 2000 | 0.122 | 0.119 | 0.217 | 0.230 |
| R20 | Engine::on_key, sequence start and completion (mean of 1000 events per sample) | 2000 | 0.077 | 0.074 | 0.137 | 0.147 |
| R17c | GetClassWord(GCW_ATOM) of the foreground window, per call (mean of 1000 per sample) | 2000 | 0.008 | 0.008 | 0.012 | 0.024 |
| R17g | focus_window_of(the foreground window): GetWindowThreadProcessId + GetGUIThreadInfo, per call (mean of 1000 per sample) | 2000 | 0.309 | 0.296 | 0.568 | 1.131 |
| R17f | GetForegroundWindow, per call (mean of 1000 per sample) | 2000 | 0.002 | 0.002 | 0.004 | 0.006 |
| R17p | PostMessageW to the bench's own message-only window, drained outside the timing | 2000 | 1.160 | 1.000 | 1.700 | 56.300 |
| R27 | keyboard_hook_callback, F13 key-down bound to Text, queued for a recording executor | 2000 | 3.615 | 3.200 | 13.400 | 41.100 |
| R27l | R27 with Launch(exe: "no-such.exe"), its twin | 2000 | 3.612 | 3.100 | 10.900 | 67.600 |
| R28 | keyboard_hook_callback, F13 key-down bound to Paste, queued for a recording executor that drops it behind a waiting Paste (fake clipboard and desk) | 2000 | 2.429 | 2.200 | 5.700 | 47.700 |
| R21v | MapVirtualKeyW(VK_LEFT, MAPVK_VK_TO_VSC_EX), per call (mean of 1000 per sample) | 2000 | 0.294 | 0.278 | 0.539 | 0.860 |
| R22 | carry_out of Decision { mask: true, fire: [PressKey(VK_LEFT)] }, drained outside the timing | 2000 | 0.054 | 0.100 | 0.100 | 1.300 |
