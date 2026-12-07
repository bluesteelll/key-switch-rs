
### H run 1

| Row | What | n | mean us | p50 us | p99 us | max us |
|---|---|---|---|---|---|---|
| R1 | Engine::on_key, typing script | 50000 | 0.047 | 0.000 | 0.100 | 14.600 |
| R2 | Engine::on_key, Tap/Hold and Hold presses | 10000 | 0.084 | 0.100 | 0.200 | 8.200 |
| R3 | Engine::on_timer, armed Holds | 10000 | 0.060 | 0.100 | 0.100 | 19.900 |
| R4 | keyboard_hook_callback, F13 DoNothing + A unbound | 10000 | 0.266 | 0.200 | 0.600 | 10.500 |
| R5 | keyboard_hook_callback, F13 Hold(50) key-down | 200 | 0.214 | 0.200 | 0.300 | 2.200 |
| R6/5 | Hold(5) lateness | 10 | 198.860 | 104.900 | 466.500 | 466.500 |
| R6/20 | Hold(20) lateness | 10 | 358.620 | 357.300 | 567.600 | 567.600 |
| R6/50 | Hold(50) lateness | 10 | 415.260 | 394.500 | 859.900 | 859.900 |
| R6/200 | Hold(200) lateness | 10 | 331.160 | 339.100 | 559.600 | 559.600 |
| R7 | SendMessageTimeoutW(WM_NULL) round trip to the loop | 1000 | 9.879 | 9.400 | 22.700 | 148.800 |
| R9 | keyboard_hook_callback, F13 key-down, when: AppEquals (no match) | 2000 | 0.156 | 0.200 | 0.200 | 5.200 |
| R10 | keyboard_hook_callback, F13 key-down, when: TitleContains (no match) | 2000 | 0.307 | 0.300 | 0.400 | 5.200 |
| R11 | keyboard_hook_callback, key-up of a swallowed F13 | 2000 | 0.596 | 0.600 | 0.600 | 5.800 |
| R12 | keyboard_hook_callback, unbound A down and up | 2000 | 0.142 | 0.100 | 0.200 | 0.300 |
| R12m | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl down | 2000 | 0.577 | 0.600 | 0.600 | 3.500 |
| R12m2 | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl and LShift down | 2000 | 1.005 | 1.000 | 1.100 | 2.500 |
| R13 | SendMessageTimeoutW(WM_NULL) round trip to the loop with the control window | 1000 | 9.260 | 9.500 | 11.600 | 27.500 |
| R14 | keyboard_hook_callback, unbound A down and up every 1 ms, hook watchdog ticking | 2000 | 0.214 | 0.200 | 1.200 | 7.400 |
| R14c | R14 with no watchdog: same pacing, same post to a queue nobody reads | 2000 | 0.227 | 0.200 | 1.400 | 7.500 |
| R15 | post + peek + dispatch of one message whose procedure reads raw input (rejected design) | 2000 | 2.454 | 2.400 | 2.500 | 9.800 |
| R16 | keyboard_hook_callback, A key-down that wakes the idle hook watchdog | 1000 | 1.542 | 1.400 | 5.600 | 7.700 |
| R17t | GetTickCount, per call (mean of 1000 per sample) | 2000 | 0.001 | 0.001 | 0.001 | 0.004 |
| R17a | GetAsyncKeyState(VK_F13), per call (mean of 1000 per sample) | 2000 | 0.423 | 0.410 | 0.755 | 1.050 |
| R18 | the main thread's read of the modifiers between key events (MainState::resync_if_due) | 2000 | 3.448 | 3.400 | 3.600 | 6.200 |
| R19 | keyboard_hook_callback, unbound A down and up, 50 bindings | 2000 | 0.233 | 0.300 | 0.400 | 3.400 |
| R19 (key-down samples) | keyboard_hook_callback, unbound A down and up, 50 bindings | 1000 | 0.326 | 0.300 | 0.400 | 3.400 |
| R19b | keyboard_hook_callback, F5 key-down whose binding wins, 50 bindings | 2000 | 0.440 | 0.400 | 0.500 | 3.100 |
| R19c | keyboard_hook_callback, F9 key-down of a pending chord, 50 bindings | 2000 | 0.388 | 0.400 | 0.600 | 0.900 |
| R19w | keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions | 2000 | 0.231 | 0.300 | 0.400 | 1.000 |
| R19w (key-down samples) | keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions | 1000 | 0.323 | 0.300 | 0.500 | 1.000 |
| R19e | Engine::on_key, typing script, 50 bindings (mean of 1000 events per sample) | 2000 | 0.115 | 0.112 | 0.206 | 0.230 |
| R20 | Engine::on_key, sequence start and completion (mean of 1000 events per sample) | 2000 | 0.069 | 0.068 | 0.105 | 0.138 |
| R17c | GetClassWord(GCW_ATOM) of the foreground window, per call (mean of 1000 per sample) | 2000 | 0.009 | 0.009 | 0.011 | 0.016 |
| R17g | focus_window_of(the foreground window): GetWindowThreadProcessId + GetGUIThreadInfo, per call (mean of 1000 per sample) | 2000 | 0.302 | 0.291 | 0.583 | 1.234 |
| R17f | GetForegroundWindow, per call (mean of 1000 per sample) | 2000 | 0.002 | 0.002 | 0.003 | 0.005 |
| R17p | PostMessageW to the bench's own message-only window, drained outside the timing | 2000 | 0.964 | 1.000 | 1.000 | 4.900 |
| R27 | keyboard_hook_callback, F13 key-down bound to Text, queued for a recording executor | 2000 | 3.251 | 2.800 | 7.500 | 45.700 |
| R27l | R27 with Launch(exe: "no-such.exe"), its twin | 2000 | 3.067 | 2.800 | 11.100 | 117.200 |
| R28 | keyboard_hook_callback, F13 key-down bound to Paste, queued for a recording executor that drops it behind a waiting Paste (fake clipboard and desk) | 2000 | 2.430 | 2.100 | 6.600 | 59.300 |
| R21 | the build of the masked PressKey(VK_LEFT) batch through input::build_records, no SendInput | 2000 | 0.025 | 0.000 | 0.100 | 0.400 |
| R21v | MapVirtualKeyW(VK_LEFT, MAPVK_VK_TO_VSC_EX), per call (mean of 1000 per sample) | 2000 | 0.286 | 0.277 | 0.532 | 0.913 |
| R22 | carry_out of Decision { mask: true, fire: [PressKey(VK_LEFT)] }, drained outside the timing | 2000 | 0.042 | 0.000 | 0.100 | 0.700 |
