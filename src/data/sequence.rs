//! Sequence steps: the macro-like body of a `BindAction::Sequence`.
//!
//! A sequence runs on the action executor (`core::executor`, roadmap item
//! 2.1), because a low-level keyboard hook callback must return *fast* —
//! blocking it for any meaningful time would freeze input system-wide. The
//! hook only queues the macro; the executor walks its steps, keeps each
//! `Delay` as a deadline on its own timer, and runs every other step
//! through `run_step`.
//!
//! The target window (`GetForegroundWindow()` at the moment the combo
//! matched) is captured once and reused for every window-related step, so
//! "restore this window … type … minimize this window" operates on the same
//! HWND throughout — not on whatever happened to be focused later.

use std::sync::Arc;

use windows::Win32::{
    Foundation::*,
    UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
};

use crate::core::windows_actions::{MediaKey, launch_process, shell_open};
use crate::data::paste::PasteSpec;
use crate::data::vk_name::vk_name;
use crate::platform::input::{self, ComboSent, Stroke};

#[derive(Debug, Clone)]
pub enum SequenceStep {
    /// Type a Unicode string via `SendInput` with `KEYEVENTF_UNICODE`. This
    /// is layout-independent — characters appear regardless of which IME or
    /// keyboard layout the foreground window is using.
    TypeText(String),

    /// Put the phrase on the clipboard, send the paste keystroke, and put
    /// the clipboard back later, as the `Paste` action does. The action
    /// executor runs it itself, in its paste session, and never hands it to
    /// `run_step`. `Display` and `Debug` show its length and keys only.
    Paste(Arc<PasteSpec>),

    /// Synthesize a single virtual-key press (down then up). No modifiers.
    PressKey(VIRTUAL_KEY),

    /// Synthesize a chord: modifiers down, key down, key up, modifiers up.
    /// The split between modifiers and "the actual key" is automatic — every
    /// known modifier vkey (Shift/Ctrl/Alt/Win, sided variants) is held
    /// during the press, everything else is the chord's payload key(s).
    PressCombo(Vec<VIRTUAL_KEY>),

    /// Wait `ms` milliseconds before the next step. The action executor
    /// keeps it as a deadline on its own timer, so other actions and macros
    /// go on meanwhile, and `swch off`, a reload or exit cut it short.
    Delay(u64),

    /// Minimise, maximise or restore the captured target window with
    /// `ShowWindowAsync`, or close it with a posted `WM_CLOSE`. Neither
    /// waits for the window: it changes when its own thread handles the
    /// request, so a step that depends on the change needs a `Delay`
    /// before it.
    Window(WindowOp),

    /// Spawn a process. Same as the top-level `Launch` action.
    Launch { exe: String, args: Vec<String> },

    /// Hand a URL / mailto: / file path to the OS default handler. Same as
    /// the top-level `OpenUrl` action.
    OpenUrl(String),

    /// Synthesize a media / volume key. Same as the top-level `Media` action.
    Media(MediaKey),
}

#[derive(Debug, Clone, Copy)]
pub enum WindowOp {
    Minimize,
    Maximize,
    Restore,
    Close,
}

impl std::fmt::Display for SequenceStep {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SequenceStep::TypeText(s) => {
                // Truncate long text in the startup banner so the line stays readable.
                const MAX: usize = 32;
                if s.chars().count() > MAX {
                    let head: String = s.chars().take(MAX).collect();
                    write!(f, "text {:?}…", head)
                } else {
                    write!(f, "text {:?}", s)
                }
            }
            SequenceStep::Paste(spec) => write!(f, "{spec}"),
            SequenceStep::PressKey(vk) => write!(f, "key {}", vk_name(*vk)),
            SequenceStep::PressCombo(keys) => {
                let names: Vec<String> = keys.iter().map(|k| vk_name(*k)).collect();
                write!(f, "combo {}", names.join("+"))
            }
            SequenceStep::Delay(ms) => write!(f, "delay {}ms", ms),
            SequenceStep::Window(op) => write!(f, "window {:?}", op),
            SequenceStep::Launch { exe, args } => {
                if args.is_empty() {
                    write!(f, "launch {}", exe)
                } else {
                    write!(f, "launch {} {}", exe, args.join(" "))
                }
            }
            SequenceStep::OpenUrl(url) => write!(f, "open {}", url),
            SequenceStep::Media(key) => write!(f, "media {:?}", key),
        }
    }
}

/// Runs one step against `target`, on the calling thread.
pub(crate) fn run_step(step: &SequenceStep, target: HWND) {
    match step {
        SequenceStep::TypeText(s) => type_text(s),
        // The executor runs a Paste step itself, in its paste session
        // (`runs::Run::advance`), and never hands one here.
        SequenceStep::Paste(_) => {}
        SequenceStep::PressKey(vk) => press_key(*vk),
        SequenceStep::PressCombo(keys) => {
            press_combo(keys);
        }
        // The executor keeps a Delay itself and never hands one here.
        SequenceStep::Delay(_) => {}
        SequenceStep::Window(op) => apply_window_op(*op, target),
        SequenceStep::Launch { exe, args } => launch_process(exe, args),
        SequenceStep::OpenUrl(url) => shell_open(url),
        SequenceStep::Media(key) => press_key(key.as_vk()),
    }
}

/// Emits `s` as one batch: one Enter press for `\r\n`, `\n` and `\r`, one
/// Tab press for `\t`, and every other UTF-16 code unit as a Unicode
/// key-down/key-up pair. Surrogate pairs (anything outside the BMP — most
/// emoji, less common CJK) are sent as two separate code units; Windows
/// recombines them into a single character when delivering to the target
/// application.
///
/// The one builder of both the macro step `Text` and the `Text` action
/// (`Win32Runner::action`): the whole text goes out in one `SendInput`, so
/// no other input lands inside it.
pub(crate) fn type_text(s: &str) {
    let strokes = input::text_strokes(s);
    if strokes.is_empty() {
        return;
    }

    let sent = input::send_strokes(&strokes);
    send_or_warn("type_text", sent, strokes.len());
}

/// The key-down and key-up of `vk`, in one `SendInput`: the macro steps
/// `Key` and `Media`.
fn press_key(vk: VIRTUAL_KEY) {
    let strokes = [Stroke::key_down(vk), Stroke::key_up(vk)];
    let sent = input::send_strokes(&strokes);
    send_or_warn("press_key", sent, strokes.len());
}

/// Press a chord: modifiers go down first, payload key(s) tap, modifiers
/// release last (reverse order). This matches the standard "hold Shift,
/// press A, release Shift" sequence Windows expects from human input.
///
/// The macro step `Combo` and the `Paste` keystroke (`executor::paste`)
/// send it, in one `SendInput`, each event with the sentinel.
pub(crate) fn press_combo(keys: &[VIRTUAL_KEY]) -> ComboSent {
    if keys.is_empty() {
        return ComboSent { sent: 0, of: 0 };
    }

    let strokes = input::combo_events(keys);
    let sent = input::send_strokes(&strokes);
    send_or_warn("press_combo", sent, strokes.len());
    ComboSent {
        sent,
        of: u32::try_from(strokes.len()).unwrap_or(u32::MAX),
    }
}

/// Sends the key-ups `input::unreleased_keys` names, in one `SendInput`,
/// each with the sentinel, and returns how many went out.
// Its only caller, the daemon's desk (`executor::paste`), is compiled out
// under test.
#[cfg_attr(test, allow(dead_code))]
pub(crate) fn release_unreleased(keys: &[VIRTUAL_KEY], sent: u32) -> u32 {
    let strokes: Vec<Stroke> = input::unreleased_keys(keys, sent)
        .into_iter()
        .map(Stroke::key_up)
        .collect();
    if strokes.is_empty() {
        return 0;
    }
    input::send_strokes(&strokes)
}

/// Warns once when a send on the action executor inserted fewer records
/// than it was given. No key is named: the log never records which keys
/// were sent.
pub(crate) fn send_or_warn(label: &str, sent: u32, of: usize) {
    if usize::try_from(sent) != Ok(of) {
        log::warn!("{label}: SendInput sent {sent} of {of} inputs");
    }
}

fn apply_window_op(op: WindowOp, target: HWND) {
    if target.is_invalid() {
        log::warn!("window step skipped: no foreground HWND captured");
        return;
    }

    // Nothing here waits for the target window, which may be Not
    // Responding: ShowWindowAsync "posts a show-window event to
    // the message queue of the given window", and WM_CLOSE is posted.
    let show = match op {
        WindowOp::Minimize => SW_MINIMIZE,
        WindowOp::Maximize => SW_MAXIMIZE,
        WindowOp::Restore => SW_RESTORE,
        WindowOp::Close => {
            // SAFETY: target is a non-invalid HWND obtained from
            // GetForegroundWindow when the macro fired; PostMessageW takes
            // it and the message by value, reads no memory of ours, and
            // fails without UB on a stale HWND.
            let posted = unsafe { PostMessageW(Some(target), WM_CLOSE, WPARAM(0), LPARAM(0)) };
            if let Err(e) = posted {
                log::warn!("window close PostMessage failed: {e:?}");
            }
            return;
        }
    };
    // SAFETY: target is a non-invalid HWND obtained from GetForegroundWindow
    // when the macro fired; ShowWindowAsync takes it by value, reads no
    // memory of ours, only posts to the window's thread and returns FALSE
    // without UB on a stale HWND.
    let started = unsafe { ShowWindowAsync(target, show) };
    if !started.as_bool() {
        log::warn!("window step failed: ShowWindowAsync did not start {op:?}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_truncates_long_text() {
        let long: String = "a".repeat(200);
        let s = SequenceStep::TypeText(long);
        let rendered = format!("{}", s);
        // Format: `text "aaa...aaa"…` — quote first, ellipsis after.
        assert!(
            rendered.ends_with("\"…"),
            "expected ellipsis after quote, got {}",
            rendered
        );
        assert!(
            rendered.len() < 100,
            "rendered should be truncated, got {} bytes",
            rendered.len()
        );
    }

    #[test]
    fn display_short_text_unchanged() {
        let s = SequenceStep::TypeText("hi".into());
        assert_eq!(format!("{}", s), "text \"hi\"");
    }

    #[test]
    fn display_combo_uses_plus() {
        let s = SequenceStep::PressCombo(vec![VK_CONTROL, VK_S]);
        assert_eq!(format!("{}", s), "combo Ctrl+S");
    }

    #[test]
    fn display_delay_includes_ms() {
        let s = SequenceStep::Delay(250);
        assert_eq!(format!("{}", s), "delay 250ms");
    }

    #[test]
    fn a_paste_step_shows_its_length_and_keys_only() {
        let secret = "P4ssw0rd-QZX";
        let spec = PasteSpec::new(secret, vec![VK_SHIFT, VK_INSERT], 800).expect("a valid spec");
        let step = SequenceStep::Paste(Arc::new(spec));

        assert_eq!(step.to_string(), "paste (12 chars, Shift+Insert)");
        assert_eq!(
            format!("{step:?}"),
            "Paste(PasteSpec { chars: 12, keys: Shift+Insert, restore_delay: 800ms })"
        );
        let chars: Vec<char> = secret.chars().collect();
        for rendered in [step.to_string(), format!("{step:?}"), format!("{step:#?}")] {
            for window in chars.windows(3) {
                let part: String = window.iter().collect();
                assert!(!rendered.contains(&part), "{part:?} shows in {rendered}");
            }
        }
    }

    /// Roadmap item 2.1: `ShowWindow` waits until the target window's thread has
    /// handled the change, so on a window that is Not Responding it would
    /// hold up the one executor thread. The name is assembled, so the scan
    /// does not match itself.
    #[test]
    fn a_window_step_never_waits_for_its_window() {
        let blocking = concat!("ShowWindow", "(");
        let file = "src/data/sequence.rs";
        let text =
            std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(file))
                .expect("read the sequence module");
        let lines: Vec<&str> = text.lines().collect();
        let tests_at = lines
            .windows(2)
            .position(|pair| pair[0].trim() == "#[cfg(test)]" && pair[1].trim() == "mod tests {")
            .expect("the sequence module has a tests module");
        let sites: Vec<String> = lines[..tests_at]
            .iter()
            .enumerate()
            .filter(|(_, line)| line.contains(blocking))
            .map(|(index, line)| format!("{file}:{}: {}", index + 1, line.trim()))
            .collect();
        assert!(
            sites.is_empty(),
            "synchronous ShowWindow calls:\n{}",
            sites.join("\n")
        );
    }

    /// The three warning texts of the executor path (cut D14): a short
    /// count names the wrapper and the counts, and never a key.
    #[test]
    fn a_short_send_on_the_executor_path_warns_what_it_always_did() {
        use crate::logging::testing::capture;

        input::force_sent(Some(1));
        let ((), lines) = capture(|| {
            type_text("ab");
            press_key(VK_A);
            press_combo(&[VK_CONTROL, VK_V]);
        });
        input::force_sent(None);
        let _ = input::recorded();

        assert_eq!(lines.len(), 3, "{lines:?}");
        for expected in [
            "type_text: SendInput sent 1 of 4 inputs",
            "press_key: SendInput sent 1 of 2 inputs",
            "press_combo: SendInput sent 1 of 4 inputs",
        ] {
            assert!(
                lines.iter().any(|line| line.trim_end().ends_with(expected)),
                "no line ends with {expected:?}: {lines:?}"
            );
        }
    }

    /// `Text` presses Enter for `\n` (cut D8, known issue 34): `type_text`
    /// records one batch of six strokes, in the order of the text.
    #[test]
    fn type_text_presses_enter_for_a_newline() {
        let _ = input::recorded();
        type_text("a\nb");
        let (entries, dropped) = input::recorded();
        assert_eq!(dropped, 0);
        assert_eq!(entries.len(), 1, "one batch: {entries:?}");
        match entries[0] {
            input::Recorded::Batch {
                strokes,
                len,
                truncated,
                sent,
            } => {
                assert_eq!(len, 6);
                assert!(!truncated);
                assert_eq!(sent, 6);
                let expected = [
                    Stroke::Unicode {
                        unit: 0x61,
                        up: false,
                    },
                    Stroke::Unicode {
                        unit: 0x61,
                        up: true,
                    },
                    Stroke::key_down(VK_RETURN),
                    Stroke::key_up(VK_RETURN),
                    Stroke::Unicode {
                        unit: 0x62,
                        up: false,
                    },
                    Stroke::Unicode {
                        unit: 0x62,
                        up: true,
                    },
                ];
                for (index, (got, want)) in strokes[..6].iter().zip(&expected).enumerate() {
                    assert_eq!(got, want, "stroke {index} is {got:?}, expected {want:?}");
                }
            }
            other => panic!("a batch was expected, not {other:?}"),
        }
    }

    /// An empty text records nothing (cut D8): no batch, no dropped entry.
    #[test]
    fn an_empty_text_records_nothing() {
        let _ = input::recorded();
        type_text("");
        let (entries, dropped) = input::recorded();
        assert_eq!(dropped, 0);
        assert!(entries.is_empty(), "{entries:?}");
    }

    /// The long-text acceptance (cut D8, K1-I3): 2,000 `a` characters go
    /// out in one call, through the macro step and through the `Text`
    /// action.
    #[test]
    fn a_long_text_is_one_call_of_four_thousand_records() {
        use crate::core::executor::{Runner, Win32Runner};
        use crate::core::windows_actions::BindAction;

        let long = "a".repeat(2_000);
        let check = |label: &str| {
            let (entries, dropped) = input::recorded();
            assert_eq!(dropped, 0, "{label}: no dropped entry");
            assert_eq!(entries.len(), 1, "{label}: one batch: {entries:?}");
            match entries[0] {
                input::Recorded::Batch {
                    strokes,
                    len,
                    truncated,
                    sent,
                } => {
                    assert_eq!(len, 4_000, "{label}");
                    assert!(truncated, "{label}: the record holds a prefix");
                    assert_eq!(sent, 4_000, "{label}");
                    for (index, stroke) in strokes.iter().enumerate() {
                        assert_eq!(
                            *stroke,
                            Stroke::Unicode {
                                unit: 0x61,
                                up: index % 2 == 1,
                            },
                            "{label}: stroke {index}"
                        );
                    }
                }
                other => panic!("{label}: a batch was expected, not {other:?}"),
            }
        };

        let _ = input::recorded();
        type_text(&long);
        check("the macro step");

        let _ = input::recorded();
        Win32Runner.action(&BindAction::Text(Arc::from(long.as_str())));
        check("the Text action");
    }
}
