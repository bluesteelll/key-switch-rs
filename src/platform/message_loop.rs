//! The one wait and the one pump that the main loop (`hook::main_thread`)
//! and the action executor (`core::executor`) share.
//!
//! Both loops wait for their timer and for a message of their own queue at
//! once, and then take the messages of the thread until the queue is empty
//! or their own wake message comes. The watchdog keeps its own wait and its
//! ranged pump (`hook::watchdog`), so this module holds the only
//! `MsgWaitForMultipleObjectsEx` of the package outside it.

use windows::Win32::{
    Foundation::{HANDLE, WAIT_EVENT},
    UI::WindowsAndMessaging::{
        DispatchMessageW, MSG, MSG_WAIT_FOR_MULTIPLE_OBJECTS_EX_FLAGS, MsgWaitForMultipleObjectsEx,
        PM_REMOVE, PeekMessageW, QUEUE_STATUS_FLAGS, TranslateMessage, WM_QUIT,
    },
};

/// What `pump` stopped at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Pumped {
    /// The queue is empty.
    Empty,
    /// A thread message with this loop's wake id came. `pump` removed it
    /// from the queue; only the messages queued behind it are still there,
    /// and the caller goes back to its drain.
    Wake,
    /// `WM_QUIT`; the caller decides what that means.
    Quit,
}

/// Waits for `handle`, for a message of this thread's queue, or for
/// `timeout` ms. `timeout` is `INFINITE` for the two loops of today.
#[inline]
pub(crate) fn wait(
    handle: HANDLE,
    timeout: u32,
    mask: QUEUE_STATUS_FLAGS,
    flags: MSG_WAIT_FOR_MULTIPLE_OBJECTS_EX_FLAGS,
) -> WAIT_EVENT {
    // SAFETY: the slice is a local of this call and holds the one handle
    // the caller keeps open until the call returns, which only reads it.
    unsafe { MsgWaitForMultipleObjectsEx(Some(&[handle]), timeout, mask, flags) }
}

/// Takes this thread's messages until the queue is empty, a thread message
/// with the id `wake` comes, or `WM_QUIT` does. Every other message is
/// translated and dispatched, window messages included.
#[inline]
pub(crate) fn pump(msg: &mut MSG, wake: u32) -> Pumped {
    // SAFETY: `msg` is the caller's local and outlives every call, which
    // only writes it and removes the message from this thread's own queue.
    // The hook callbacks run inside this call.
    while unsafe { PeekMessageW(msg, None, 0, 0, PM_REMOVE) }.as_bool() {
        if msg.message == WM_QUIT {
            return Pumped::Quit;
        }
        if msg.hwnd.is_invalid() && msg.message == wake {
            return Pumped::Wake;
        }
        // SAFETY: `msg` was filled by PeekMessageW above and outlives both
        // calls, which only read it.
        unsafe {
            let _ = TranslateMessage(msg);
            DispatchMessageW(msg);
        }
    }
    Pumped::Empty
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use crate::scan::{code_lines, production_lines, scanned_sources};
    /// The one wait of the package outside the watchdog's own. Assembled,
    /// so that this file does not match itself.
    const THE_WAIT: &str = concat!("MsgWaitFor", "MultipleObjectsEx(");

    /// The two files whose production lines may name it.
    const ALLOWED: [&str; 2] = ["src/platform/message_loop.rs", "src/hook/watchdog/mod.rs"];

    #[test]
    fn only_the_message_loop_and_the_watchdog_wait() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let files = scanned_sources(root);
        assert!(files.len() > 40, "the scan found the sources: {files:?}");
        let mut counts = [0_usize; 2];
        let mut stray = Vec::new();
        for file in &files {
            let text = std::fs::read_to_string(file).expect("read a source file");
            let relative = file
                .strip_prefix(root)
                .expect("a file under the manifest folder")
                .to_string_lossy()
                .replace('\\', "/");
            let code = code_lines(&text);
            let lines: Vec<&str> = code.iter().map(String::as_str).collect();
            for (index, line) in production_lines(&lines).iter().enumerate() {
                if !line.contains(THE_WAIT) {
                    continue;
                }
                match ALLOWED.iter().position(|allowed| *allowed == relative) {
                    Some(at) => counts[at] += 1,
                    None => stray.push(format!("{relative}:{}: {}", index + 1, line.trim())),
                }
            }
        }
        let mut report = String::new();
        if !stray.is_empty() {
            report += &format!(
                "{} waits outside the message loop and the watchdog:\n  {}\n",
                stray.len(),
                stray.join("\n  ")
            );
        }
        for (file, count) in ALLOWED.iter().zip(counts) {
            if count != 1 {
                report += &format!("{file} names the wait {count} times, not once\n");
            }
        }
        assert!(report.is_empty(), "{report}");
    }

    #[test]
    fn both_loops_wait_for_all_input_including_queued_input() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        for (file, wake) in [
            ("src/hook/main_thread.rs", "MAIN_WAKE"),
            ("src/core/executor/mod.rs", "WAKE"),
        ] {
            let text = std::fs::read_to_string(root.join(file)).expect("read a source file");
            let code = code_lines(&text);
            let lines: Vec<&str> = code.iter().map(String::as_str).collect();
            let production = production_lines(&lines);
            let waits: Vec<&str> = production
                .iter()
                .copied()
                .filter(|line| line.contains("message_loop::wait("))
                .collect();
            assert_eq!(
                waits.len(),
                1,
                "{file} waits once through the helper: {waits:?}"
            );
            assert!(
                waits[0].contains("QS_ALLINPUT") && waits[0].contains("MWMO_INPUTAVAILABLE"),
                "{file} waits for all input, queued input included: {}",
                waits[0].trim()
            );
            let pumps: Vec<&str> = production
                .iter()
                .copied()
                .filter(|line| line.contains("message_loop::pump("))
                .collect();
            assert_eq!(
                pumps.len(),
                1,
                "{file} pumps once through the helper: {pumps:?}"
            );
            assert!(
                pumps[0].contains(wake),
                "{file} pumps for its own wake id {wake}: {}",
                pumps[0].trim()
            );
        }
    }
}
