
### P run 1

| Row | What | n | mean us | p50 us | p99 us | max us |
|---|---|---|---|---|---|---|
| R1 | Engine::on_key, typing script | 50000 | 0.049 | 0.000 | 0.100 | 26.000 |
| R2 | Engine::on_key, Tap/Hold and Hold presses | 10000 | 0.091 | 0.100 | 0.200 | 8.800 |
| R3 | Engine::on_timer, armed Holds | 10000 | 0.063 | 0.100 | 0.100 | 19.000 |
| R4 | keyboard_hook_callback, F13 DoNothing + A unbound | 10000 | 0.318 | 0.200 | 0.800 | 28.000 |
| R5 | keyboard_hook_callback, F13 Hold(50) key-down | 200 | 0.257 | 0.200 | 0.300 | 7.500 |
| R6/5 | Hold(5) lateness | 10 | 454.850 | 445.500 | 936.400 | 936.400 |
| R6/20 | Hold(20) lateness | 10 | 434.650 | 425.400 | 620.300 | 620.300 |
| R6/50 | Hold(50) lateness | 10 | 350.830 | 310.300 | 546.200 | 546.200 |
| R6/200 | Hold(200) lateness | 10 | 346.850 | 245.400 | 756.200 | 756.200 |
| R7 | SendMessageTimeoutW(WM_NULL) round trip to the loop | 1000 | 12.130 | 9.400 | 60.800 | 357.500 |
| R9 | keyboard_hook_callback, F13 key-down, when: AppEquals (no match) | 2000 | 0.151 | 0.100 | 0.200 | 4.200 |
| R10 | keyboard_hook_callback, F13 key-down, when: TitleContains (no match) | 2000 | 0.305 | 0.300 | 0.400 | 6.200 |
| R11 | keyboard_hook_callback, key-up of a swallowed F13 | 2000 | 0.623 | 0.600 | 0.700 | 24.100 |
| R12 | keyboard_hook_callback, unbound A down and up | 2000 | 0.143 | 0.100 | 0.200 | 0.400 |
| R12m | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl down | 2000 | 0.575 | 0.600 | 0.600 | 5.400 |
| R12m2 | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl and LShift down | 2000 | 0.992 | 1.000 | 1.000 | 3.800 |
| R13 | SendMessageTimeoutW(WM_NULL) round trip to the loop with the control window | 1000 | 10.412 | 10.200 | 26.300 | 127.200 |
| R14 | keyboard_hook_callback, unbound A down and up every 1 ms, hook watchdog ticking | 2000 | 0.251 | 0.200 | 1.700 | 6.300 |
| R14c | R14 with no watchdog: same pacing, same post to a queue nobody reads | 2000 | 0.245 | 0.200 | 1.800 | 5.800 |
| R15 | post + peek + dispatch of one message whose procedure reads raw input (rejected design) | 2000 | 2.537 | 2.400 | 3.000 | 63.800 |
| R16 | keyboard_hook_callback, A key-down that wakes the idle hook watchdog | 1000 | 2.588 | 2.400 | 5.400 | 8.500 |
| R17t | GetTickCount, per call (mean of 1000 per sample) | 2000 | 0.001 | 0.001 | 0.001 | 0.006 |
| R17a | GetAsyncKeyState(VK_F13), per call (mean of 1000 per sample) | 2000 | 0.540 | 0.427 | 1.459 | 2.787 |
| R18 | the main thread's read of the modifiers between key events (MainState::resync_if_due) | 2000 | 3.806 | 3.400 | 8.100 | 161.800 |
| R19 | keyboard_hook_callback, unbound A down and up, 50 bindings | 2000 | 0.239 | 0.300 | 0.400 | 5.400 |
| R19 (key-down samples) | keyboard_hook_callback, unbound A down and up, 50 bindings | 1000 | 0.333 | 0.300 | 0.400 | 5.400 |
| R19b | keyboard_hook_callback, F5 key-down whose binding wins, 50 bindings | 2000 | 0.434 | 0.400 | 0.700 | 6.400 |
| R19c | keyboard_hook_callback, F9 key-down of a pending chord, 50 bindings | 2000 | 0.351 | 0.300 | 0.400 | 6.700 |
| R19w | keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions | 2000 | 0.234 | 0.200 | 0.400 | 1.100 |
| R19w (key-down samples) | keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions | 1000 | 0.329 | 0.300 | 0.400 | 1.100 |
| R19e | Engine::on_key, typing script, 50 bindings (mean of 1000 events per sample) | 2000 | 0.117 | 0.116 | 0.127 | 0.222 |
| R20 | Engine::on_key, sequence start and completion (mean of 1000 events per sample) | 2000 | 0.068 | 0.068 | 0.102 | 0.143 |
| R17c | GetClassWord(GCW_ATOM) of the foreground window, per call (mean of 1000 per sample) | 2000 | 0.009 | 0.009 | 0.009 | 0.012 |
| R17g | focus_window_of(the foreground window): GetWindowThreadProcessId + GetGUIThreadInfo, per call (mean of 1000 per sample) | 2000 | 0.306 | 0.285 | 0.649 | 0.962 |
| R17f | GetForegroundWindow, per call (mean of 1000 per sample) | 2000 | 0.002 | 0.002 | 0.003 | 0.004 |
| R17p | PostMessageW to the bench's own message-only window, drained outside the timing | 2000 | 1.040 | 1.000 | 1.900 | 28.600 |
| R27 | keyboard_hook_callback, F13 key-down bound to Text, queued for a recording executor | 2000 | 3.073 | 2.100 | 19.100 | 54.000 |
| R27l | R27 with Launch(exe: "no-such.exe"), its twin | 2000 | 3.076 | 2.400 | 15.800 | 135.600 |
| R28 | keyboard_hook_callback, F13 key-down bound to Paste, queued for a recording executor that drops it behind a waiting Paste (fake clipboard and desk) | 2000 | 2.736 | 2.300 | 18.700 | 50.800 |
| R21v | MapVirtualKeyW(VK_LEFT, MAPVK_VK_TO_VSC_EX), per call (mean of 1000 per sample) | 2000 | 0.286 | 0.269 | 0.644 | 0.929 |
| R22 | carry_out of Decision { mask: true, fire: [PressKey(VK_LEFT)] }, drained outside the timing | 2000 | 0.053 | 0.100 | 0.100 | 2.100 |
