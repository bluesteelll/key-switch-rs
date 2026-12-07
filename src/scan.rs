//! Test-only: the lexical helpers of the source scans, which read the
//! package's own files and pin where a call may appear: the hook installers
//! (`hook::installer`), the clipboard calls (`platform::clipboard`) and the
//! purity of the decision core (`engine`).
//!
//! They read code, not lines: `code_lines` is a small lexer that leaves out
//! the comments and the text of the string and character literals of a
//! source, so that a message or a doc that names a call is not taken for
//! the call. It yields one entry per source line, so a number computed on
//! the code is a line number of the file.

use std::ops::RangeInclusive;
use std::path::{Path, PathBuf};

/// Every `.rs` file under `dir`, recursively.
pub(crate) fn rust_files(dir: &Path, files: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).expect("list a source folder") {
        let path = entry.expect("a folder entry").path();
        if path.is_dir() {
            rust_files(&path, files);
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            files.push(path);
        }
    }
}

/// The sources of the package under `root` that the scans read, sorted:
/// every `.rs` file under `src` and the build script, which Cargo runs at
/// every build and `lib.rs` compiles into the test harness.
pub(crate) fn scanned_sources(root: &Path) -> Vec<PathBuf> {
    let mut files = vec![root.join("build.rs")];
    rust_files(&root.join("src"), &mut files);
    files.sort();
    files
}

/// Every `.rs` file under `root/tests`, recursively, sorted; empty when
/// there is no `tests` folder. An integration test links the library as the
/// daemon does, so a scan that read only the top of the folder would miss
/// the calls of a test in a folder of its own.
pub(crate) fn integration_sources(root: &Path) -> Vec<PathBuf> {
    let dir = root.join("tests");
    let mut files = Vec::new();
    if dir.is_dir() {
        rust_files(&dir, &mut files);
    }
    files.sort();
    files
}

/// What the lexer of [`code_lines`] is in the middle of.
#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    /// Code, and the space between two items.
    Code,
    /// A `//` comment, which ends at the end of its line.
    LineComment,
    /// A `/* */` comment, which nests; how deep.
    BlockComment(usize),
    /// A `"..."` literal, which may span lines.
    String,
    /// A raw literal; how many `#` close it.
    Raw(usize),
    /// A character literal.
    Char,
}

fn is_ident_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// The literal that opens at `at`, if one does: the state that reads it and
/// the index just past its opening. `last_code` is the character the code
/// ends with before `at`, which tells the `r`, `b` and `c` of a literal's
/// prefix from the end of an identifier.
fn literal_at(chars: &[char], at: usize, last_code: Option<char>) -> Option<(State, usize)> {
    let prefixed = !last_code.is_some_and(is_ident_char);
    let mut offset = 0;
    if prefixed && matches!(chars.get(at), Some('b' | 'c')) {
        offset = 1;
    }
    if prefixed && chars.get(at + offset) == Some(&'r') {
        let mut hashes = 0;
        while chars.get(at + offset + 1 + hashes) == Some(&'#') {
            hashes += 1;
        }
        if chars.get(at + offset + 1 + hashes) == Some(&'"') {
            return Some((State::Raw(hashes), at + offset + 2 + hashes));
        }
        // `r` is code here, and so is what follows it.
        return None;
    }
    match chars.get(at + offset) {
        Some('"') => Some((State::String, at + offset + 1)),
        Some('\'') if offset == 1 => Some((State::Char, at + offset + 1)),
        Some('\'') => char_literal_at(chars, at),
        _ => None,
    }
}

/// The character literal that opens at the `'` at `at`, if it is one: a
/// lifetime (`'a`, `'_`, `'static`) is code.
fn char_literal_at(chars: &[char], at: usize) -> Option<(State, usize)> {
    match chars.get(at + 1) {
        Some('\\') => Some((State::Char, at + 1)),
        Some(&next) if is_ident_char(next) => {
            // `'a'` is a character, `'a` a lifetime.
            (chars.get(at + 2) == Some(&'\'')).then_some((State::Char, at + 1))
        }
        Some(_) => Some((State::Char, at + 1)),
        None => None,
    }
}

/// The code of every line of `text`: without its comments and without the
/// text of its string and character literals. Exactly one entry per source
/// line, in order; an entry is empty when the line holds no code.
pub(crate) fn code_lines(text: &str) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    let mut lines = Vec::new();
    let mut code = String::new();
    let mut last_code: Option<char> = None;
    let mut state = State::Code;
    let mut at = 0;
    while at < chars.len() {
        let c = chars[at];
        if c == '\n' {
            if code.ends_with('\r') {
                code.pop();
            }
            lines.push(std::mem::take(&mut code));
            last_code = None;
            // A line comment ends here, and so does a character literal,
            // which no source spans.
            if matches!(state, State::LineComment | State::Char) {
                state = State::Code;
            }
            at += 1;
            continue;
        }
        match state {
            State::LineComment => at += 1,
            State::BlockComment(depth) => {
                if c == '/' && chars.get(at + 1) == Some(&'*') {
                    state = State::BlockComment(depth + 1);
                    at += 2;
                } else if c == '*' && chars.get(at + 1) == Some(&'/') {
                    state = if depth == 1 {
                        State::Code
                    } else {
                        State::BlockComment(depth - 1)
                    };
                    at += 2;
                } else {
                    at += 1;
                }
            }
            State::String | State::Char => {
                if c == '\\' {
                    // The escaped character, unless it is the newline that
                    // ends this line.
                    at += if chars.get(at + 1) == Some(&'\n') {
                        1
                    } else {
                        2
                    };
                } else if (state == State::String && c == '"')
                    || (state == State::Char && c == '\'')
                {
                    state = State::Code;
                    at += 1;
                } else {
                    at += 1;
                }
            }
            State::Raw(hashes) => {
                let closes = c == '"'
                    && chars
                        .get(at + 1..at + 1 + hashes)
                        .is_some_and(|tail| tail.iter().all(|&c| c == '#'));
                if closes {
                    state = State::Code;
                    at += 1 + hashes;
                } else {
                    at += 1;
                }
            }
            State::Code => {
                if c == '/' && chars.get(at + 1) == Some(&'/') {
                    state = State::LineComment;
                    at += 2;
                } else if c == '/' && chars.get(at + 1) == Some(&'*') {
                    state = State::BlockComment(1);
                    at += 2;
                } else if let Some((opened, next)) = literal_at(&chars, at, last_code) {
                    state = opened;
                    at = next;
                } else {
                    code.push(c);
                    last_code = Some(c);
                    at += 1;
                }
            }
        }
    }
    if !text.is_empty() && !text.ends_with('\n') {
        if code.ends_with('\r') {
            code.pop();
        }
        lines.push(code);
    }
    lines
}

/// The numbers (from 1) of the lines of the block that opens at the first
/// line equal to `opening` once trimmed, right after a `#[cfg(not(test))]`
/// line, until its braces balance; `None` if there is no such block.
pub(crate) fn cfg_not_test_block(text: &str, opening: &str) -> Option<RangeInclusive<usize>> {
    let code = code_lines(text);
    let start = code
        .windows(2)
        .position(|pair| pair[0].trim() == "#[cfg(not(test))]" && pair[1].trim() == opening)?
        + 1;
    let mut depth = 0_i64;
    for (index, line) in code.iter().enumerate().skip(start) {
        depth += line.matches('{').count() as i64 - line.matches('}').count() as i64;
        if depth == 0 {
            return Some(start + 1..=index + 1);
        }
    }
    None
}

/// The lines of `text` inside a fenced block of a doc comment, `///` or
/// `//!`, each with its number (from 1) and without the comment marker.
/// `cargo test` compiles such a block as a doctest, against the library
/// built without `cfg(test)`, so a call there reaches Windows.
pub(crate) fn doc_code_lines(text: &str) -> Vec<(usize, &str)> {
    let mut found = Vec::new();
    let mut in_fence = false;
    for (index, line) in text.lines().enumerate() {
        let trimmed = line.trim_start();
        let Some(doc) = trimmed
            .strip_prefix("///")
            .or_else(|| trimmed.strip_prefix("//!"))
        else {
            in_fence = false;
            continue;
        };
        if doc.trim_start().starts_with("```") {
            in_fence = !in_fence;
        } else if in_fence {
            found.push((index + 1, doc));
        }
    }
    found
}

/// The index of the line that opens the tests module of a source file
/// (`#[cfg(test)]` followed by `mod tests {`), or the line count.
pub(crate) fn tests_start(lines: &[&str]) -> usize {
    lines
        .windows(2)
        .position(|pair| pair[0].trim() == "#[cfg(test)]" && pair[1].trim() == "mod tests {")
        .unwrap_or(lines.len())
}

/// The numbers (from 1) of the lines of the first function whose line
/// contains `signature` before the tests module of `text`, from that
/// line until its braces balance. It reads code, not lines, so a brace in
/// a string literal or a comment is no brace. Panics if there is none, so
/// that a renamed function fails a scan loudly instead of passing it.
pub(crate) fn fn_lines(text: &str, signature: &str) -> RangeInclusive<usize> {
    let code = code_lines(text);
    let lines: Vec<&str> = code.iter().map(String::as_str).collect();
    let mut first = None;
    let mut depth = 0_i64;
    for (index, line) in lines[..tests_start(&lines)].iter().enumerate() {
        if first.is_none() && line.contains(signature) {
            first = Some(index + 1);
        }
        let Some(start) = first else {
            continue;
        };
        depth += line.matches('{').count() as i64 - line.matches('}').count() as i64;
        if depth == 0 && line.contains('}') {
            return start..=index + 1;
        }
    }
    panic!("no complete function `{signature}` before the tests module");
}

/// The lines of a file before its tests module, the `#[cfg(test)]` line
/// followed by `mod tests {`: all of them if it has none. They are what the
/// daemon compiles, the `#[cfg(test)]` items before the module aside.
pub(crate) fn production_lines<'a>(lines: &'a [&'a str]) -> &'a [&'a str] {
    let end = lines
        .windows(2)
        .position(|pair| pair[0].trim() == "#[cfg(test)]" && pair[1].trim() == "mod tests {")
        .unwrap_or(lines.len());
    &lines[..end]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_production_lines_end_at_the_tests_module() {
        let lines = ["fn a() {}", "#[cfg(test)]", "mod tests {", "}"];
        assert_eq!(production_lines(&lines), ["fn a() {}"]);
        assert_eq!(
            production_lines(&lines[..1]),
            ["fn a() {}"],
            "no tests module"
        );
    }

    /// The shared `fn_lines` and `tests_start` of the source scans read
    /// code, not lines (FU-S1): a brace in a string literal does not open a
    /// function, a brace in a comment does not close one, and a block
    /// comment that mentions the tests module is not the tests module.
    #[test]
    fn fn_lines_and_production_lines_read_code_not_lines() {
        let text = [
            "fn first() {",
            "    let open = \"{\";",
            "}",
            "/*",
            "#[cfg(test)]",
            "mod tests {",
            "*/",
            "fn second() {",
            "    // a } in a comment",
            "    let close = \"}\";",
            "}",
            "#[cfg(test)]",
            "mod tests {",
            "}",
        ]
        .join("\n");
        let code = code_lines(&text);
        let lines: Vec<&str> = code.iter().map(String::as_str).collect();
        assert_eq!(
            tests_start(&lines),
            11,
            "a block comment that mentions the tests module is not one"
        );
        assert_eq!(
            production_lines(&lines).len(),
            11,
            "the production lines end at the real tests module"
        );
        assert_eq!(
            fn_lines(&text, "fn first("),
            1..=3,
            "a brace in a string does not open the function"
        );
        assert_eq!(
            fn_lines(&text, "fn second("),
            8..=11,
            "a brace in a comment does not close it"
        );
    }

    #[test]
    fn every_source_line_yields_one_entry() {
        let text = [
            "fn a() {",
            r#"    let s = "one"#,
            r#"two";"#,
            "    /* a",
            "    block",
            "    end */ let t = 1;",
            "}",
        ]
        .join("\n");
        let lines = code_lines(&text);
        assert_eq!(lines.len(), text.lines().count(), "{lines:?}");
        assert_eq!(
            lines,
            [
                "fn a() {",
                "    let s = ",
                ";",
                "    ",
                "",
                " let t = 1;",
                "}"
            ]
        );
        assert_eq!(code_lines("a\n"), ["a"], "a trailing newline adds no entry");
        assert_eq!(code_lines("a\r\nb"), ["a", "b"], "no carriage return kept");
        assert!(code_lines("").is_empty(), "no line, no entry");
    }

    #[test]
    fn a_line_comment_ends_at_the_end_of_the_line() {
        assert_eq!(code_lines("a(); // b()"), ["a(); "]);
        assert_eq!(code_lines("/// b()"), [""]);
        assert_eq!(code_lines("//! b()"), [""]);
        assert_eq!(code_lines("// b()\nc()"), ["", "c()"]);
    }

    #[test]
    fn a_block_comment_spans_lines_and_nests() {
        assert_eq!(code_lines("a /* one /* two */ three */ b"), ["a  b"]);
        assert_eq!(code_lines("a /* one\ntwo */ b"), ["a ", " b"]);
    }

    #[test]
    fn a_string_spans_lines_and_honours_its_escapes() {
        let text = [r#"let a = "one \" two"#, r#"three"; let b = 1;"#].join("\n");
        assert_eq!(code_lines(&text), ["let a = ", "; let b = 1;"]);
    }

    #[test]
    fn a_raw_literal_ends_at_its_own_hashes() {
        for (text, code) in [
            (r#"let a = r"one two";"#, "let a = ;"),
            (r##"let a = r#"one " two"#;"##, "let a = ;"),
            (r##"let a = br#"one " two"#;"##, "let a = ;"),
            (r##"let a = cr#"one " two"#;"##, "let a = ;"),
            (r#"let a = b"one"; let b = c"two";"#, "let a = ; let b = ;"),
        ] {
            assert_eq!(code_lines(text), [code], "{text}");
        }
    }

    #[test]
    fn a_character_literal_is_dropped_whole() {
        for (text, code) in [
            ("let a = 'x';", "let a = ;"),
            (r"let a = '\n';", "let a = ;"),
            (r"let a = '\'';", "let a = ;"),
            (r"let a = '\u{1F600}';", "let a = ;"),
            ("let a = b'x';", "let a = ;"),
            (r#"let a = '"';"#, "let a = ;"),
        ] {
            assert_eq!(code_lines(text), [code], "{text}");
        }
    }

    #[test]
    fn a_lifetime_is_not_a_character_literal() {
        for (text, code) in [
            ("struct A<'a>(&'a str);", "struct A<'a>(&'a str);"),
            ("fn f<'_>(x: &'_ str) {}", "fn f<'_>(x: &'_ str) {}"),
            (r#"static X: &str = "'a";"#, "static X: &str = ;"),
        ] {
            assert_eq!(code_lines(text), [code], "{text}");
        }
    }

    #[test]
    fn a_comment_marker_inside_a_literal_is_not_a_comment() {
        assert_eq!(
            code_lines(r#"let a = "// not a comment"; b()"#),
            ["let a = ; b()"]
        );
        assert_eq!(code_lines(r#"let a = '"'; b()"#), ["let a = ; b()"]);
    }

    #[test]
    fn a_cfg_not_test_block_is_read_on_code_lines() {
        let commented = ["// #[cfg(not(test))]", "mod win32 {", "}"].join("\n");
        assert_eq!(cfg_not_test_block(&commented, "mod win32 {"), None);
        let real = [
            "#[cfg(not(test))]",
            "mod win32 {",
            r#"    let s = "}";"#,
            "}",
        ]
        .join("\n");
        assert_eq!(cfg_not_test_block(&real, "mod win32 {"), Some(2..=4));
    }

    #[test]
    fn the_integration_sources_are_read_recursively() {
        let root = crate::config::testing::TempDir::new("scan");
        assert!(
            integration_sources(root.path()).is_empty(),
            "no tests folder, no file"
        );
        let tests = root.path().join("tests");
        std::fs::create_dir_all(tests.join("nested")).expect("create the folders");
        std::fs::write(tests.join("top.rs"), "fn a() {}").expect("write the file");
        std::fs::write(tests.join("nested").join("inner.rs"), "fn b() {}").expect("write the file");
        std::fs::write(tests.join("notes.txt"), "not a source").expect("write the file");
        let found = integration_sources(root.path());
        assert_eq!(found.len(), 2, "{found:?}");
        assert!(found[0].ends_with("inner.rs"), "{found:?}");
        assert!(found[1].ends_with("top.rs"), "{found:?}");
    }

    #[test]
    fn the_code_of_a_line_leaves_out_its_comment_and_its_strings() {
        assert_eq!(code_lines(r#"call("a // b"); // note"#), ["call(); "]);
        assert_eq!(code_lines(r#"x("\"q\"") + y"#), ["x() + y"]);
    }

    #[test]
    fn a_doc_fence_is_read_and_its_markers_left_out() {
        let text = [
            "/// Text before.",
            "/// ```",
            "/// let a = 1;",
            "/// ```",
            "/// After.",
            "//! ```rust",
            "//! inner();",
            "fn f() {}",
            "/// let not_in_a_fence = 2;",
        ]
        .join("\n");
        assert_eq!(
            doc_code_lines(&text),
            [(3, " let a = 1;"), (7, " inner();")]
        );
    }
}
