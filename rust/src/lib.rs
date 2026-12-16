#![forbid(unsafe_code)]

/// Escapes a string for insertion into a JavaScript regular expression.
/// Hyphens become `\x2d` so the result works with Unicode patterns.
pub fn escape_string_regexp(input: &str) -> String {
    let mut escaped = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '-' => escaped.push_str(r"\x2d"),
            '|' | '\\' | '{' | '}' | '(' | ')' | '[' | ']' | '^' | '$' | '+' | '*' | '?' | '.' => {
                escaped.push('\\');
                escaped.push(ch);
            }
            _ => escaped.push(ch),
        }
    }
    escaped
}

#[cfg(test)]
mod tests {
    use super::escape_string_regexp;

    #[test]
    fn matches_upstream_fixtures() {
        for (input, expected) in [
            ("", ""),
            ("plain / text", "plain / text"),
            (
                r"\ ^ $ * + ? . ( ) | { } [ ]",
                r"\\ \^ \$ \* \+ \? \. \( \) \| \{ \} \[ \]",
            ),
            ("foo - bar", r"foo \x2d bar"),
            ("--", r"\x2d\x2d"),
            ("\u{1f680}-\u{e9}", "\u{1f680}\\x2d\u{e9}"),
            ("a\nb", "a\nb"),
        ] {
            assert_eq!(escape_string_regexp(input), expected, "{input:?}");
        }
    }
}
