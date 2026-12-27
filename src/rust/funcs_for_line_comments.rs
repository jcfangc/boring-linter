//! theme: line_comments
//! Extract genuine Rust line comments with their source coordinates.

const ORIGIN: usize = 0;
const FIRST_LINE: usize = 1;
const LF: u8 = b'\n';
const CR: char = '\r';

// Keep byte positions available to consumers matching exact syntax spans.
pub(super) struct LineComment<'a> {
    pub(super) line: usize,
    pub(super) offset: usize,
    pub(super) text: &'a str,
}

// boring:reason[26] Preserve the public line and text iterator for existing callers.
pub fn line_comments(source: &str) -> impl Iterator<Item = (usize, &str)> {
    positioned_comments(source).map(|comment| {
        // boring:reason[26] Project the internal coordinates into the public iterator item.
        (comment.line, comment.text)
    })
}

pub(super) fn positioned_comments(source: &str) -> impl Iterator<Item = LineComment<'_>> {
    let mut offset = ORIGIN;
    let mut line = FIRST_LINE;
    rustc_lexer::tokenize(source).filter_map(move |token| {
        // Advance across every token, including multiline strings and block comments.
        let start = offset;
        let start_line = line;
        offset += token.len;
        let text = &source[start..offset];
        line += text.bytes().filter(|&byte| byte == LF).count();
        matches!(token.kind, rustc_lexer::TokenKind::LineComment).then(|| LineComment {
            line: start_line,
            offset: start,
            text: text.strip_suffix(CR).unwrap_or(text),
        })
    })
    // boring:reason[51] The returned iterator must advance both cursors from the first token to exhaustion.
}

#[cfg(test)]
mod tests_for_line_comments;
#[cfg(test)]
mod tests_for_positioned_comments;
