//! The one place that builds a key record and calls `SendInput` (roadmap
//! item 3.1).

#[cfg(test)]
mod tests {
    use crate::scan::{code_lines, production_lines, rust_files};

    /// Roadmap item 3.1: `SendInput(` occurs on one line of `src` outside
    /// the tests modules, `KEYBDINPUT {` only in this module, and the
    /// sentinel only in `constants.rs` and here; `MapVirtualKeyW(` has one
    /// call site and `force_real_send` one definition, both here. The
    /// tokens are assembled, so this file does not match itself.
    #[test]
    fn the_input_module_is_the_only_injection_site() {
        let tokens: [(&str, &[(&str, usize)]); 5] = [
            (concat!("Send", "Input("), &[("src/platform/input.rs", 1)]),
            (concat!("KEYBD", "INPUT {"), &[("src/platform/input.rs", 1)]),
            (
                concat!("injected_", "sentinel()"),
                &[("src/core/constants.rs", 2), ("src/platform/input.rs", 1)],
            ),
            (
                concat!("MapVirtualKey", "W("),
                &[("src/platform/input.rs", 1)],
            ),
            (
                concat!("force_real", "_send"),
                &[("src/platform/input.rs", 1)],
            ),
        ];
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let mut files = Vec::new();
        rust_files(&root.join("src"), &mut files);
        files.sort();
        assert!(files.len() > 40, "the scan found the sources: {files:?}");

        let mut report = String::new();
        for (token, expected) in tokens {
            let mut found: Vec<(String, usize)> = Vec::new();
            for file in &files {
                let relative = file
                    .strip_prefix(root)
                    .expect("a file under the manifest folder")
                    .to_string_lossy()
                    .replace('\\', "/");
                if relative == "src/bench.rs"
                    || relative == "src/scan.rs"
                    || relative.ends_with("/testing.rs")
                {
                    continue;
                }
                let text = std::fs::read_to_string(file).expect("read a source file");
                let code = code_lines(&text);
                let lines: Vec<&str> = code.iter().map(String::as_str).collect();
                let count = production_lines(&lines)
                    .iter()
                    .filter(|line| line.contains(token))
                    .count();
                if count > 0 {
                    found.push((relative, count));
                }
            }
            let expected: Vec<(String, usize)> = expected
                .iter()
                .map(|(file, count)| ((*file).to_owned(), *count))
                .collect();
            if found != expected {
                report += &format!("{token}: found {found:?}, expected {expected:?}\n");
            }
        }
        assert!(report.is_empty(), "{report}");
    }

    /// The import set of the module (cut D1): every `crate::` path in its
    /// production lines is one of the two leaves, the sentinel and the
    /// counters, so that no cycle closes through the engine or `data`.
    #[test]
    fn the_module_imports_only_the_sentinel_and_the_counters() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let text = std::fs::read_to_string(root.join("src/platform/input.rs"))
            .expect("read the input module");
        let code = code_lines(&text);
        let lines: Vec<&str> = code.iter().map(String::as_str).collect();
        let allowed = ["crate::core::constants", "crate::logging::counters"];
        let mut paths = Vec::new();
        for line in production_lines(&lines) {
            let mut rest: &str = line;
            while let Some(at) = rest.find(concat!("crate", "::")) {
                rest = &rest[at + 7..];
                let end = rest
                    .find(|c: char| !(c.is_alphanumeric() || c == '_' || c == ':'))
                    .unwrap_or(rest.len());
                paths.push(format!("crate::{}", &rest[..end]));
            }
        }
        for path in &paths {
            let module = path.trim_end_matches("::");
            assert!(
                allowed
                    .iter()
                    .any(|leaf| { module == *leaf || module.starts_with(&format!("{leaf}::")) }),
                "the input module names {path}"
            );
        }
    }
}
