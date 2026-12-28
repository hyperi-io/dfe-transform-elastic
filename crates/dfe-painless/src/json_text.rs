// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! JSON read as its own text, for an edit that must keep every other byte or a
//! repeated key.

/// Each token of JSON text and the byte it starts at, white space left out.
///
/// A string keeps its quotes and escapes. The text is taken as valid, so one that
/// isn't still ends, with its last token cut short.
pub(crate) fn tokens(text: &str) -> impl Iterator<Item = (usize, &str)> {
    let mut at = 0;
    std::iter::from_fn(move || {
        let rest = &text[at..];
        let start = at + rest.find(|c: char| !c.is_ascii_whitespace())?;
        let rest = &text[start..];
        let len = match rest.as_bytes()[0] {
            b'"' => string_len(rest),
            b'{' | b'}' | b'[' | b']' | b':' | b',' => 1,
            _ => rest
                .find(|c: char| c.is_ascii_whitespace() || "{}[]:,\"".contains(c))
                .unwrap_or(rest.len()),
        };
        at = start + len;
        Some((start, &text[start..at]))
    })
}

/// How long the string that `text` opens with is, quotes included.
fn string_len(text: &str) -> usize {
    let mut escaped = false;
    for (at, byte) in text.bytes().enumerate().skip(1) {
        match byte {
            _ if escaped => escaped = false,
            b'\\' => escaped = true,
            b'"' => return at + 1,
            _ => {}
        }
    }
    text.len()
}

#[cfg(test)]
mod tests {
    use super::tokens;

    #[test]
    fn json_text_splits_into_its_tokens() {
        for (text, expected) in [
            (
                r#" {"a\"}" : [1.50, "é,\\"], "b":null}"#,
                r#"{ "a\"}" : [ 1.50 , "é,\\" ] , "b" : null }"#,
            ),
            (r#"{"a":"cut"#, r#"{ "a" : "cut"#),
            (r#""a\"#, r#""a\"#),
            (" ", ""),
        ] {
            let read: Vec<&str> = tokens(text).map(|(_, token)| token).collect();
            assert_eq!(read.join(" "), expected, "{text}");
            assert!(tokens(text).all(|(at, token)| text[at..].starts_with(token)));
        }
    }
}
