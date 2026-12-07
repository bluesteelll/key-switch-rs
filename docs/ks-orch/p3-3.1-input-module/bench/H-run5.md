
### H run 5

| Row | What | n | mean us | p50 us | p99 us | max us |
|---|---|---|---|---|---|---|
| R1 | Engine::on_key, typing script | 50000 | 0.054 | 0.100 | 0.200 | 27.900 |
| R2 | Engine::on_key, Tap/Hold and Hold presses | 10000 | 0.093 | 0.100 | 0.200 | 8.700 |
| R3 | Engine::on_timer, armed Holds | 10000 | 0.066 | 0.100 | 0.100 | 22.900 |
| R4 | keyboard_hook_callback, F13 DoNothing + A unbound | 10000 | 0.281 | 0.200 | 0.700 | 11.100 |
| R5 | keyboard_hook_callback, F13 Hold(50) key-down | 200 | 0.229 | 0.200 | 0.300 | 3.600 |
| R6/5 | Hold(5) lateness | 10 | 304.960 | 220.400 | 536.500 | 536.500 |
| R6/20 | Hold(20) lateness | 10 | 417.470 | 413.000 | 777.300 | 777.300 |
| R6/50 | Hold(50) lateness | 10 | 387.980 | 326.400 | 792.600 | 792.600 |
| R6/200 | Hold(200) lateness | 10 | 348.420 | 265.800 | 569.000 | 569.000 |
| R7 | SendMessageTimeoutW(WM_NULL) round trip to the loop | 1000 | 11.121 | 10.900 | 29.000 | 154.900 |
| R9 | keyboard_hook_callback, F13 key-down, when: AppEquals (no match) | 2000 | 0.157 | 0.200 | 0.200 | 7.100 |
| R10 | keyboard_hook_callback, F13 key-down, when: TitleContains (no match) | 2000 | 0.311 | 0.300 | 0.400 | 6.600 |
| R11 | keyboard_hook_callback, key-up of a swallowed F13 | 2000 | 0.610 | 0.600 | 0.700 | 3.200 |
| R12 | keyboard_hook_callback, unbound A down and up | 2000 | 0.148 | 0.100 | 0.200 | 5.000 |
| R12m | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl down | 2000 | 0.574 | 0.600 | 0.600 | 0.800 |
| R12m2 | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl and LShift down | 2000 | 1.017 | 1.000 | 1.100 | 3.500 |
| R13 | SendMessageTimeoutW(WM_NULL) round trip to the loop with the control window | 1000 | 12.966 | 11.300 | 35.700 | 214.100 |
| R14 | keyboard_hook_callback, unbound A down and up every 1 ms, hook watchdog ticking | 2000 | 0.851 | 0.800 | 3.700 | 8.400 |
| R14c | R14 with no watchdog: same pacing, same post to a queue nobody reads | 2000 | 0.823 | 0.700 | 2.700 | 6.800 |
| R15 | post + peek + dispatch of one message whose procedure reads raw input (rejected design) | 2000 | 3.479 | 3.400 | 6.800 | 112.000 |
| R16 | keyboard_hook_callback, A key-down that wakes the idle hook watchdog | 1000 | 1.599 | 1.500 | 3.200 | 8.000 |
| R17t | GetTickCount, per call (mean of 1000 per sample) | 2000 | 0.001 | 0.001 | 0.001 | 0.008 |
| R17a | GetAsyncKeyState(VK_F13), per call (mean of 1000 per sample) | 2000 | 0.549 | 0.556 | 1.043 | 1.676 |
| R18 | the main thread's read of the modifiers between key events (MainState::resync_if_due) | 2000 | 4.192 | 4.200 | 6.000 | 20.900 |
| R19 | keyboard_hook_callback, unbound A down and up, 50 bindings | 2000 | 0.387 | 0.500 | 0.700 | 12.400 |
| R19 (key-down samples) | keyboard_hook_callback, unbound A down and up, 50 bindings | 1000 | 0.605 | 0.600 | 0.700 | 12.400 |
| R19b | keyboard_hook_callback, F5 key-down whose binding wins, 50 bindings | 2000 | 0.688 | 0.700 | 0.800 | 14.400 |
| R19c | keyboard_hook_callback, F9 key-down of a pending chord, 50 bindings | 2000 | 0.634 | 0.600 | 0.700 | 13.800 |
| R19w | keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions | 2000 | 0.380 | 0.300 | 0.600 | 1.300 |
| R19w (key-down samples) | keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions | 1000 | 0.588 | 0.600 | 0.600 | 1.300 |
| R19e | Engine::on_key, typing script, 50 bindings (mean of 1000 events per sample) | 2000 | 0.150 | 0.121 | 0.243 | 0.299 |
| R20 | Engine::on_key, sequence start and completion (mean of 1000 events per sample) | 2000 | 0.073 | 0.072 | 0.111 | 0.250 |
| R17c | GetClassWord(GCW_ATOM) of the foreground window, per call (mean of 1000 per sample) | 2000 | 0.009 | 0.009 | 0.016 | 0.064 |
| R17g | focus_window_of(the foreground window): GetWindowThreadProcessId + GetGUIThreadInfo, per call (mean of 1000 per sample) | 2000 | 0.323 | 0.304 | 0.709 | 1.064 |
| R17f | GetForegroundWindow, per call (mean of 1000 per sample) | 2000 | 0.002 | 0.002 | 0.002 | 0.008 |
| R17p | PostMessageW to the bench's own message-only window, drained outside the timing | 2000 | 1.098 | 1.000 | 1.100 | 68.200 |
| R27 | keyboard_hook_callback, F13 key-down bound to Text, queued for a recording executor | 2000 | 2.795 | 2.400 | 11.600 | 60.800 |
| R27l | R27 with Launch(exe: "no-such.exe"), its twin | 2000 | 3.258 | 2.600 | 20.800 | 78.400 |
| R28 | keyboard_hook_callback, F13 key-down bound to Paste, queued for a recording executor that drops it behind a waiting Paste (fake clipboard and desk) | 2000 | 3.471 | 2.400 | 25.100 | 251.100 |
| R21 | the build of the masked PressKey(VK_LEFT) batch through input::build_records, no SendInput | 2000 | 0.027 | 0.000 | 0.100 | 0.400 |
| R21v | MapVirtualKeyW(VK_LEFT, MAPVK_VK_TO_VSC_EX), per call (mean of 1000 per sample) | 2000 | 0.345 | 0.290 | 0.982 | 11.516 |
| R22 | carry_out of Decision { mask: true, fire: [PressKey(VK_LEFT)] }, drained outside the timing | 2000 | 0.043 | 0.000 | 0.100 | 1.700 |
