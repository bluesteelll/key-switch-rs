
### P-run6

| Row | What | n | mean us | p50 us | p99 us | max us |
|---|---|---|---|---|---|---|
| R1 | Engine::on_key, typing script | 50000 | 0.048 | 0.000 | 0.100 | 18.100 |
| R2 | Engine::on_key, Tap/Hold and Hold presses | 10000 | 0.082 | 0.100 | 0.200 | 8.000 |
| R3 | Engine::on_timer, armed Holds | 10000 | 0.065 | 0.100 | 0.100 | 20.300 |
| R4 | keyboard_hook_callback, F13 DoNothing + A unbound | 10000 | 0.300 | 0.200 | 0.600 | 48.300 |
| R5 | keyboard_hook_callback, F13 Hold(50) key-down | 200 | 0.238 | 0.200 | 0.300 | 6.200 |
| R6/5 | Hold(5) lateness | 10 | 210.340 | 160.600 | 451.300 | 451.300 |
| R6/20 | Hold(20) lateness | 10 | 394.790 | 339.700 | 854.200 | 854.200 |
| R6/50 | Hold(50) lateness | 10 | 331.260 | 286.200 | 539.500 | 539.500 |
| R6/200 | Hold(200) lateness | 10 | 285.450 | 196.900 | 484.400 | 484.400 |
| R7 | SendMessageTimeoutW(WM_NULL) round trip to the loop | 1000 | 10.738 | 9.700 | 32.600 | 148.000 |
| R9 | keyboard_hook_callback, F13 key-down, when: AppEquals (no match) | 2000 | 0.150 | 0.100 | 0.200 | 6.000 |
| R10 | keyboard_hook_callback, F13 key-down, when: TitleContains (no match) | 2000 | 0.931 | 0.900 | 1.000 | 8.900 |
| R11 | keyboard_hook_callback, key-up of a swallowed F13 | 2000 | 0.589 | 0.600 | 0.600 | 3.300 |
| R12 | keyboard_hook_callback, unbound A down and up | 2000 | 0.141 | 0.100 | 0.200 | 0.400 |
| R12m | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl down | 2000 | 0.590 | 0.600 | 0.600 | 18.600 |
| R12m2 | keyboard_hook_callback, unbound A key-down, the daemon's injected LCtrl and LShift down | 2000 | 1.402 | 1.000 | 15.600 | 86.800 |
| R13 | SendMessageTimeoutW(WM_NULL) round trip to the loop with the control window | 1000 | 12.875 | 11.200 | 70.200 | 182.400 |
| R14 | keyboard_hook_callback, unbound A down and up every 1 ms, hook watchdog ticking | 2000 | 0.323 | 0.200 | 3.300 | 10.700 |
| R14c | R14 with no watchdog: same pacing, same post to a queue nobody reads | 2000 | 0.376 | 0.200 | 3.300 | 15.200 |
| R15 | post + peek + dispatch of one message whose procedure reads raw input (rejected design) | 2000 | 5.450 | 2.400 | 72.500 | 230.400 |
| R16 | keyboard_hook_callback, A key-down that wakes the idle hook watchdog | 1000 | 1.437 | 1.300 | 5.100 | 7.900 |
| R17t | GetTickCount, per call (mean of 1000 per sample) | 2000 | 0.001 | 0.001 | 0.001 | 0.005 |
| R17a | GetAsyncKeyState(VK_F13), per call (mean of 1000 per sample) | 2000 | 0.453 | 0.420 | 0.991 | 1.654 |
| R18 | the main thread's read of the modifiers between key events (MainState::resync_if_due) | 2000 | 3.822 | 3.400 | 6.600 | 199.700 |
| R19 | keyboard_hook_callback, unbound A down and up, 50 bindings | 2000 | 0.255 | 0.300 | 0.600 | 5.100 |
| R19 (key-down samples) | keyboard_hook_callback, unbound A down and up, 50 bindings | 1000 | 0.366 | 0.300 | 0.800 | 5.100 |
| R19b | keyboard_hook_callback, F5 key-down whose binding wins, 50 bindings | 2000 | 0.463 | 0.400 | 0.900 | 10.300 |
| R19c | keyboard_hook_callback, F9 key-down of a pending chord, 50 bindings | 2000 | 0.396 | 0.400 | 0.700 | 1.300 |
| R19w | keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions | 2000 | 1.315 | 0.300 | 3.200 | 6.500 |
| R19w (key-down samples) | keyboard_hook_callback, unbound A down and up, 50 bindings and four title conditions | 1000 | 2.486 | 2.400 | 4.600 | 6.500 |
| R19e | Engine::on_key, typing script, 50 bindings (mean of 1000 events per sample) | 2000 | 0.141 | 0.129 | 0.245 | 0.279 |
| R20 | Engine::on_key, sequence start and completion (mean of 1000 events per sample) | 2000 | 0.077 | 0.073 | 0.130 | 0.184 |
| R17c | GetClassWord(GCW_ATOM) of the foreground window, per call (mean of 1000 per sample) | 2000 | 0.009 | 0.009 | 0.011 | 0.024 |
| R17g | focus_window_of(the foreground window): GetWindowThreadProcessId + GetGUIThreadInfo, per call (mean of 1000 per sample) | 2000 | 0.335 | 0.307 | 0.847 | 1.554 |
| R17f | GetForegroundWindow, per call (mean of 1000 per sample) | 2000 | 0.002 | 0.002 | 0.004 | 0.039 |
| R17p | PostMessageW to the bench's own message-only window, drained outside the timing | 2000 | 1.227 | 1.000 | 2.500 | 56.100 |
| R27 | keyboard_hook_callback, F13 key-down bound to Text, queued for a recording executor | 2000 | 4.120 | 3.200 | 19.400 | 136.500 |
| R27l | R27 with Launch(exe: "no-such.exe"), its twin | 2000 | 3.576 | 3.000 | 18.300 | 126.200 |
| R28 | keyboard_hook_callback, F13 key-down bound to Paste, queued for a recording executor that drops it behind a waiting Paste (fake clipboard and desk) | 2000 | 3.056 | 2.300 | 18.400 | 103.400 |
