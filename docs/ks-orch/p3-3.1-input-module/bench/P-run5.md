
### P run 5

| Row | What | n | mean us | p50 us | p99 us | max us |
|---|---|---|---|---|---|---|
| R1 | Engine::on_key, typing script | 50000 | 0.047 | 0.000 | 0.100 | 14.700 |
| R2 | Engine::on_key, Tap/Hold and Hold presses | 10000 | 0.087 | 0.100 | 0.200 | 10.100 |
| R3 | Engine::on_timer, armed Holds | 10000 | 0.062 | 0.100 | 0.100 | 19.400 |
| R4 | keyboard_hook_callback, F13 DoNothing + A unbound | 10000 | 0.276 | 0.200 | 0.700 | 9.900 |
| R5 | keyboard_hook_callback, F13 Hold(50) key-down | 200 | 0.225 | 0.200 | 0.300 | 2.900 |
| R6/5 | Hold(5) lateness | 10 | 341.740 | 348.500 | 540.100 | 540.100 |
| R6/20 | Hold(20) lateness | 10 | 368.570 | 382.100 | 607.400 | 607.400 |
| R6/50 | Hold(50) lateness | 10 | 272.180 | 216.000 | 633.500 | 633.500 |
| R6/200 | Hold(200) lateness | 10 | 325.840 | 256.900 | 735.900 | 735.900 |
| R7 | SendMessageTimeoutW(WM_NULL) round trip to the loop | 1000 | 38.942 | 11.300 | 271.600 | 369.200 |
| R9 | keyboard_hook_callback, F13 key-down, when: AppEquals (no match) | 2000 | 0.150 | 0.100 | 0.200 | 6.800 |
| R10 | keyboard_hook_callback, F13 key-down, when: TitleContains (no match) | 2000 | 0.304 | 0.300 | 0.400 | 7.000 |
| R11 | keyboard_hook_callback, key-up of a swallowed F13 | 2000 | 1.343 | 0.600 | 17.900 | 36.700 |
| R12 | keyboard_hook_callback, unbound A down and up | 2000 | 0.143 | 0.100 | 0.200 | 4.200 |
| R12m | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl down | 2000 | 1.525 | 0.600 | 17.200 | 38.100 |
| R12m2 | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl and LShift down | 2000 | 2.252 | 1.100 | 29.300 | 94.700 |
| R13 | SendMessageTimeoutW(WM_NULL) round trip to the loop with the control window | 1000 | 20.882 | 10.900 | 179.700 | 360.800 |
| R14 | keyboard_hook_callback, unbound A down and up every 1 ms, hook watchdog ticking | 2000 | 0.723 | 0.700 | 2.300 | 6.000 |
| R14c | R14 with no watchdog: same pacing, same post to a queue nobody reads | 2000 | 0.769 | 0.700 | 2.400 | 4.400 |
| R15 | post + peek + dispatch of one message whose procedure reads raw input (rejected design) | 2000 | 6.026 | 2.400 | 57.000 | 213.300 |
| R16 | keyboard_hook_callback, A key-down that wakes the idle hook watchdog | 1000 | 1.863 | 1.700 | 4.700 | 7.400 |
| R17t | GetTickCount, per call (mean of 1000 per sample) | 2000 | 0.001 | 0.001 | 0.001 | 0.014 |
| R17a | GetAsyncKeyState(VK_F13), per call (mean of 1000 per sample) | 2000 | 0.463 | 0.412 | 0.997 | 1.494 |
| R18 | the main thread's read of the modifiers between key events (MainState::resync_if_due) | 2000 | 3.805 | 3.300 | 8.200 | 37.600 |
| R19 | keyboard_hook_callback, unbound A down and up, 50 bindings | 2000 | 0.255 | 0.300 | 0.600 | 7.500 |
| R19 (key-down samples) | keyboard_hook_callback, unbound A down and up, 50 bindings | 1000 | 0.370 | 0.300 | 0.700 | 7.500 |
| R19b | keyboard_hook_callback, F5 key-down whose binding wins, 50 bindings | 2000 | 0.432 | 0.400 | 0.700 | 4.000 |
| R19c | keyboard_hook_callback, F9 key-down of a pending chord, 50 bindings | 2000 | 0.353 | 0.400 | 0.500 | 0.800 |
| R19w | keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions | 2000 | 0.323 | 0.300 | 0.700 | 2.300 |
| R19w (key-down samples) | keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions | 1000 | 0.496 | 0.500 | 0.800 | 2.300 |
| R19e | Engine::on_key, typing script, 50 bindings (mean of 1000 events per sample) | 2000 | 0.140 | 0.116 | 0.233 | 0.343 |
| R20 | Engine::on_key, sequence start and completion (mean of 1000 events per sample) | 2000 | 0.082 | 0.067 | 0.142 | 0.301 |
| R17c | GetClassWord(GCW_ATOM) of the foreground window, per call (mean of 1000 per sample) | 2000 | 0.009 | 0.008 | 0.014 | 0.087 |
| R17g | focus_window_of(the foreground window): GetWindowThreadProcessId + GetGUIThreadInfo, per call (mean of 1000 per sample) | 2000 | 0.326 | 0.296 | 0.716 | 0.972 |
| R17f | GetForegroundWindow, per call (mean of 1000 per sample) | 2000 | 0.002 | 0.002 | 0.003 | 0.017 |
| R17p | PostMessageW to the bench's own message-only window, drained outside the timing | 2000 | 1.663 | 1.300 | 3.100 | 346.100 |
| R27 | keyboard_hook_callback, F13 key-down bound to Text, queued for a recording executor | 2000 | 3.643 | 2.800 | 17.100 | 66.400 |
| R27l | R27 with Launch(exe: "no-such.exe"), its twin | 2000 | 3.616 | 2.700 | 16.600 | 97.700 |
| R28 | keyboard_hook_callback, F13 key-down bound to Paste, queued for a recording executor that drops it behind a waiting Paste (fake clipboard and desk) | 2000 | 3.273 | 2.400 | 15.900 | 138.000 |
| R21v | MapVirtualKeyW(VK_LEFT, MAPVK_VK_TO_VSC_EX), per call (mean of 1000 per sample) | 2000 | 0.308 | 0.277 | 0.768 | 1.119 |
| R22 | carry_out of Decision { mask: true, fire: [PressKey(VK_LEFT)] }, drained outside the timing | 2000 | 0.053 | 0.100 | 0.100 | 2.100 |
