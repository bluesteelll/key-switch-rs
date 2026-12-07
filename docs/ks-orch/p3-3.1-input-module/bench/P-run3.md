
### P run 3

| Row | What | n | mean us | p50 us | p99 us | max us |
|---|---|---|---|---|---|---|
| R1 | Engine::on_key, typing script | 50000 | 0.052 | 0.100 | 0.200 | 23.800 |
| R2 | Engine::on_key, Tap/Hold and Hold presses | 10000 | 0.087 | 0.100 | 0.200 | 10.900 |
| R3 | Engine::on_timer, armed Holds | 10000 | 0.061 | 0.100 | 0.100 | 20.000 |
| R4 | keyboard_hook_callback, F13 DoNothing + A unbound | 10000 | 0.336 | 0.200 | 0.800 | 66.300 |
| R5 | keyboard_hook_callback, F13 Hold(50) key-down | 200 | 0.253 | 0.200 | 0.400 | 5.800 |
| R6/5 | Hold(5) lateness | 10 | 186.730 | 102.200 | 476.300 | 476.300 |
| R6/20 | Hold(20) lateness | 10 | 251.940 | 163.100 | 507.800 | 507.800 |
| R6/50 | Hold(50) lateness | 10 | 403.040 | 349.900 | 707.100 | 707.100 |
| R6/200 | Hold(200) lateness | 10 | 448.520 | 397.000 | 605.500 | 605.500 |
| R7 | SendMessageTimeoutW(WM_NULL) round trip to the loop | 1000 | 11.371 | 8.900 | 79.100 | 189.000 |
| R9 | keyboard_hook_callback, F13 key-down, when: AppEquals (no match) | 2000 | 0.155 | 0.100 | 0.200 | 6.500 |
| R10 | keyboard_hook_callback, F13 key-down, when: TitleContains (no match) | 2000 | 0.298 | 0.300 | 0.400 | 6.800 |
| R11 | keyboard_hook_callback, key-up of a swallowed F13 | 2000 | 0.586 | 0.600 | 0.600 | 3.000 |
| R12 | keyboard_hook_callback, unbound A down and up | 2000 | 0.145 | 0.100 | 0.200 | 1.400 |
| R12m | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl down | 2000 | 0.627 | 0.600 | 0.600 | 104.500 |
| R12m2 | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl and LShift down | 2000 | 1.071 | 1.000 | 1.100 | 62.900 |
| R13 | SendMessageTimeoutW(WM_NULL) round trip to the loop with the control window | 1000 | 11.252 | 9.900 | 43.100 | 145.500 |
| R14 | keyboard_hook_callback, unbound A down and up every 1 ms, hook watchdog ticking | 2000 | 0.257 | 0.200 | 2.400 | 5.400 |
| R14c | R14 with no watchdog: same pacing, same post to a queue nobody reads | 2000 | 0.257 | 0.200 | 2.400 | 3.900 |
| R15 | post + peek + dispatch of one message whose procedure reads raw input (rejected design) | 2000 | 2.941 | 2.400 | 6.500 | 90.600 |
| R16 | keyboard_hook_callback, A key-down that wakes the idle hook watchdog | 1000 | 1.767 | 1.600 | 4.700 | 8.700 |
| R17t | GetTickCount, per call (mean of 1000 per sample) | 2000 | 0.001 | 0.001 | 0.001 | 0.006 |
| R17a | GetAsyncKeyState(VK_F13), per call (mean of 1000 per sample) | 2000 | 0.486 | 0.395 | 1.227 | 1.968 |
| R18 | the main thread's read of the modifiers between key events (MainState::resync_if_due) | 2000 | 3.328 | 3.300 | 3.300 | 93.100 |
| R19 | keyboard_hook_callback, unbound A down and up, 50 bindings | 2000 | 0.230 | 0.300 | 0.400 | 5.200 |
| R19 (key-down samples) | keyboard_hook_callback, unbound A down and up, 50 bindings | 1000 | 0.321 | 0.300 | 0.400 | 5.200 |
| R19b | keyboard_hook_callback, F5 key-down whose binding wins, 50 bindings | 2000 | 0.420 | 0.400 | 0.500 | 6.200 |
| R19c | keyboard_hook_callback, F9 key-down of a pending chord, 50 bindings | 2000 | 0.351 | 0.400 | 0.400 | 0.700 |
| R19w | keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions | 2000 | 0.227 | 0.200 | 0.400 | 0.600 |
| R19w (key-down samples) | keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions | 1000 | 0.318 | 0.300 | 0.400 | 0.600 |
| R19e | Engine::on_key, typing script, 50 bindings (mean of 1000 events per sample) | 2000 | 0.114 | 0.113 | 0.130 | 0.220 |
| R20 | Engine::on_key, sequence start and completion (mean of 1000 events per sample) | 2000 | 0.070 | 0.070 | 0.081 | 0.131 |
| R17c | GetClassWord(GCW_ATOM) of the foreground window, per call (mean of 1000 per sample) | 2000 | 0.008 | 0.008 | 0.008 | 0.040 |
| R17g | focus_window_of(the foreground window): GetWindowThreadProcessId + GetGUIThreadInfo, per call (mean of 1000 per sample) | 2000 | 0.379 | 0.282 | 1.072 | 1.817 |
| R17f | GetForegroundWindow, per call (mean of 1000 per sample) | 2000 | 0.002 | 0.002 | 0.002 | 0.006 |
| R17p | PostMessageW to the bench's own message-only window, drained outside the timing | 2000 | 1.197 | 0.900 | 9.400 | 76.700 |
| R27 | keyboard_hook_callback, F13 key-down bound to Text, queued for a recording executor | 2000 | 3.802 | 2.300 | 35.000 | 166.400 |
| R27l | R27 with Launch(exe: "no-such.exe"), its twin | 2000 | 3.304 | 2.400 | 24.000 | 111.600 |
| R28 | keyboard_hook_callback, F13 key-down bound to Paste, queued for a recording executor that drops it behind a waiting Paste (fake clipboard and desk) | 2000 | 3.166 | 2.200 | 34.300 | 95.900 |
| R21v | MapVirtualKeyW(VK_LEFT, MAPVK_VK_TO_VSC_EX), per call (mean of 1000 per sample) | 2000 | 0.320 | 0.268 | 0.909 | 1.845 |
| R22 | carry_out of Decision { mask: true, fire: [PressKey(VK_LEFT)] }, drained outside the timing | 2000 | 0.052 | 0.000 | 0.100 | 3.400 |
