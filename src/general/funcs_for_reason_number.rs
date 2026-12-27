//! theme: reason_number
//! Parse the canonical positive rule number and require visible explanation text.

const RUST: &str = "//";
const PYTHON: &str = "#";
const SQL: &str = "--";
const PREFIX: &str = "boring:reason[";
const CLOSE: char = ']';
const ZERO: char = '0';
const FILLERS: &[char] = &['\u{115f}', '\u{1160}', '\u{3164}', '\u{ffa0}'];

pub fn reason_number(comment: &str) -> Option<&str> {
    let body = comment
        .strip_prefix(RUST)
        .or_else(|| comment.strip_prefix(PYTHON))
        .or_else(|| comment.strip_prefix(SQL))?
        .trim_start()
        .strip_prefix(PREFIX)?;
    // boring:reason[26] split_once borrows both sides of the closing bracket without copying the comment.
    let (number, reason) = body.split_once(CLOSE)?;
    // Signed, zero-padded and out-of-range identifiers cannot join two valid reasons.
    if number.starts_with(ZERO)
        || !number.bytes().all(|b| b.is_ascii_digit())
        || number.parse::<u16>().is_err()
    {
        // A malformed selector breaks the contiguous explanation block.
        return None;
    }
    // Unicode classifies blank Hangul fillers as letters, but they explain nothing.
    (reason.starts_with(char::is_whitespace)
        && reason
            .chars()
            .any(|c| c.is_alphanumeric() && !FILLERS.contains(&c)))
    .then_some(number)
}

#[cfg(test)]
mod tests_for_reason_number;
