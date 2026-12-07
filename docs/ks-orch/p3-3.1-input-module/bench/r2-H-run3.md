
### H run 3

| Row | What | n | mean us | p50 us | p99 us | max us |
|---|---|---|---|---|---|---|
| R1 | Engine::on_key, typing script | 50000 | 0.047 | 0.000 | 0.100 | 13.600 |
| R2 | Engine::on_key, Tap/Hold and Hold presses | 10000 | 0.085 | 0.100 | 0.200 | 8.300 |
| R3 | Engine::on_timer, armed Holds | 10000 | 0.061 | 0.100 | 0.100 | 20.900 |
| R4 | keyboard_hook_callback, F13 DoNothing + A unbound | 10000 | 0.265 | 0.200 | 0.600 | 10.700 |
| R5 | keyboard_hook_callback, F13 Hold(50) key-down | 200 | 0.219 | 0.200 | 0.300 | 2.400 |
| R6/5 | Hold(5) lateness | 10 | 194.780 | 129.700 | 525.600 | 525.600 |
| R6/20 | Hold(20) lateness | 10 | 316.590 | 298.100 | 614.100 | 614.100 |
| R6/50 | Hold(50) lateness | 10 | 489.380 | 440.500 | 668.600 | 668.600 |
| R6/200 | Hold(200) lateness | 10 | 561.040 | 536.800 | 1127.600 | 1127.600 |
| R7 | SendMessageTimeoutW(WM_NULL) round trip to the loop | 1000 | 9.273 | 9.000 | 17.700 | 56.300 |
| R9 | keyboard_hook_callback, F13 key-down, when: AppEquals (no match) | 2000 | 0.151 | 0.100 | 0.200 | 5.200 |
| R10 | keyboard_hook_callback, F13 key-down, when: TitleContains (no match) | 2000 | 0.297 | 0.300 | 0.400 | 4.900 |
| R11 | keyboard_hook_callback, key-up of a swallowed F13 | 2000 | 0.607 | 0.600 | 0.700 | 6.100 |
| R12 | keyboard_hook_callback, unbound A down and up | 2000 | 0.141 | 0.100 | 0.200 | 0.400 |
| R12m | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl down | 2000 | 0.576 | 0.600 | 0.600 | 3.700 |
| R12m2 | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl and LShift down | 2000 | 1.129 | 1.000 | 1.100 | 99.100 |
| R13 | SendMessageTimeoutW(WM_NULL) round trip to the loop with the control window | 1000 | 11.233 | 11.100 | 19.500 | 26.800 |
| R14 | keyboard_hook_callback, unbound A down and up every 1 ms, hook watchdog ticking | 2000 | 0.219 | 0.200 | 1.200 | 7.100 |
| R14c | R14 with no watchdog: same pacing, same post to a queue nobody reads | 2000 | 0.262 | 0.200 | 1.500 | 8.400 |
| R15 | post + peek + dispatch of one message whose procedure reads raw input (rejected design) | 2000 | 2.485 | 2.500 | 2.900 | 9.900 |
| R16 | keyboard_hook_callback, A key-down that wakes the idle hook watchdog | 1000 | 3.280 | 2.100 | 10.600 | 14.900 |
| R17t | GetTickCount, per call (mean of 1000 per sample) | 2000 | 0.001 | 0.001 | 0.001 | 0.007 |
| R17a | GetAsyncKeyState(VK_F13), per call (mean of 1000 per sample) | 2000 | 0.530 | 0.566 | 0.869 | 1.287 |
| R18 | the main thread's read of the modifiers between key events (MainState::resync_if_due) | 2000 | 4.299 | 4.500 | 5.200 | 18.300 |
| R19 | keyboard_hook_callback, unbound A down and up, 50 bindings | 2000 | 0.321 | 0.300 | 0.600 | 6.300 |
| R19 (key-down samples) | keyboard_hook_callback, unbound A down and up, 50 bindings | 1000 | 0.487 | 0.500 | 0.600 | 6.300 |
| R19b | keyboard_hook_callback, F5 key-down whose binding wins, 50 bindings | 2000 | 0.606 | 0.700 | 0.800 | 7.500 |
| R19c | keyboard_hook_callback, F9 key-down of a pending chord, 50 bindings | 2000 | 0.599 | 0.600 | 0.700 | 1.100 |
| R19w | keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions | 2000 | 0.362 | 0.200 | 0.600 | 7.700 |
| R19w (key-down samples) | keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions | 1000 | 0.559 | 0.600 | 0.600 | 7.700 |
| R19e | Engine::on_key, typing script, 50 bindings (mean of 1000 events per sample) | 2000 | 0.193 | 0.216 | 0.294 | 6.182 |
| R20 | Engine::on_key, sequence start and completion (mean of 1000 events per sample) | 2000 | 0.072 | 0.070 | 0.122 | 0.428 |
| R17c | GetClassWord(GCW_ATOM) of the foreground window, per call (mean of 1000 per sample) | 2000 | 0.010 | 0.009 | 0.019 | 0.412 |
| R17g | focus_window_of(the foreground window): GetWindowThreadProcessId + GetGUIThreadInfo, per call (mean of 1000 per sample) | 2000 | 0.304 | 0.293 | 0.581 | 1.275 |
| R17f | GetForegroundWindow, per call (mean of 1000 per sample) | 2000 | 0.002 | 0.002 | 0.002 | 0.005 |
| R17p | PostMessageW to the bench's own message-only window, drained outside the timing | 2000 | 1.048 | 1.000 | 1.500 | 41.300 |
| R27 | keyboard_hook_callback, F13 key-down bound to Text, queued for a recording executor | 2000 | 3.166 | 2.800 | 8.700 | 24.100 |
| R27l | R27 with Launch(exe: "no-such.exe"), its twin | 2000 | 3.672 | 2.800 | 14.100 | 342.300 |
| R28 | keyboard_hook_callback, F13 key-down bound to Paste, queued for a recording executor that drops it behind a waiting Paste (fake clipboard and desk) | 2000 | 3.019 | 2.200 | 13.100 | 152.400 |
| R21 | the build of the masked PressKey(VK_LEFT) batch through input::build_records, no SendInput | 2000 | 0.027 | 0.000 | 0.100 | 0.300 |
| R21v | MapVirtualKeyW(VK_LEFT, MAPVK_VK_TO_VSC_EX), per call (mean of 1000 per sample) | 2000 | 0.306 | 0.280 | 0.671 | 3.517 |
| R22 | carry_out of Decision { mask: true, fire: [PressKey(VK_LEFT)] }, drained outside the timing | 2000 | 0.043 | 0.000 | 0.100 | 1.400 |
