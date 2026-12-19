//! Parse a non-empty numbered local explanation.

pub fn reason_number(comment: &str) -> Option<&str> {
    let (number, reason) = comment
        .strip_prefix("//")
        .or_else(|| comment.strip_prefix('#'))
        .or_else(|| comment.strip_prefix("--"))
        .unwrap_or("")
        .trim_start()
        .strip_prefix("boring:reason[")?
        .split_once(']')?;
    (reason.starts_with(char::is_whitespace)
        && reason.chars().any(|c| {
            c.is_alphanumeric() && !matches!(c, '\u{115f}' | '\u{1160}' | '\u{3164}' | '\u{ffa0}')
        }))
    .then_some(number)
}
