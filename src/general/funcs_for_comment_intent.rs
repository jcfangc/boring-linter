//! theme: comment_intent
//! Keep standalone Python metadata out of declaration and decision explanations.
use super::has_intent_text;
const FIRST: usize = 1;
const COMMENT: char = '#';
const REASON: &str = "boring:reason[";
const END: char = ']';
const SECOND: usize = 2;
const SHEBANG: char = '!';
const COLON: char = ':';
const NOQA: &str = "noqa";
const TOOLS: [&str; 4] = ["fmt:", "ruff:", "pylint:", "pyright:"];
const TYPE_IGNORE: &str = "type: ignore";
const IGNORE_CODES: &str = "type: ignore[";
const ENCODINGS: [&str; 2] = ["coding:", "coding="];

pub(super) fn explanation(body: &str) -> &str {
    body.strip_prefix(REASON).map_or(body, |suffix| {
        // A rule number alone says nothing about the intent.
        suffix
            .split_once(END)
            .map(|parts| parts.1)
            .unwrap_or_default()
    })
}

pub(crate) fn python_explanation(first: &str, line: usize, text: &str) -> bool {
    let text = text.trim();
    let first = first.trim();
    let encoding_line =
        line == FIRST || (line == SECOND && (first.is_empty() || first.starts_with(COMMENT)));
    let name = text
        .split_once(COLON)
        .map_or(text, |parts| parts.0.trim_end());
    let directive = name.eq_ignore_ascii_case(NOQA)
        || TOOLS.iter().any(|prefix| text.starts_with(prefix))
        || text == TYPE_IGNORE
        || text.starts_with(IGNORE_CODES);
    !(directive
        || (line == FIRST && text.starts_with(SHEBANG))
        || (encoding_line && ENCODINGS.iter().any(|marker| text.contains(marker))))
        && has_intent_text(explanation(text))
}
#[cfg(test)]
mod tests_for_explanation;
#[cfg(test)]
mod tests_for_python_explanation;
