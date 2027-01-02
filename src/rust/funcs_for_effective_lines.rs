//! theme: effective_lines
//! Rust lexer boundaries preserve raw strings and exclude nested block comments.
use crate::{Diagnostic, general::funcs_for_effective_lines::Counter};
use rustc_lexer::TokenKind;
use std::{io, path::Path};
const BOM: char = '\u{feff}';
pub fn review_effective_lines<'a>(path: &'a Path, source: &str) -> io::Result<Vec<Diagnostic<'a>>> {
    let text = source.strip_prefix(BOM).unwrap_or(source);
    let mut count = Counter::default();
    let mut start = rustc_lexer::strip_shebang(text).unwrap_or_default();
    // Preserve the original offset even when documentation spans several lines.
    for token in rustc_lexer::tokenize(&text[start..]) {
        // Each token belongs to exactly one language category.
        let end = start + token.len;
        // boring:reason[25] Only a line comment can carry an approval for the file.
        match token.kind {
            // Rust doc comments are comments in the lexer, before macro expansion.
            TokenKind::LineComment => count.header(&text[start..end]),
            // Nested comments and whitespace never supply code.
            TokenKind::BlockComment { .. } | TokenKind::Whitespace => {}
            // Punctuation, identifiers and strings are all source evidence.
            _ => count.code(text, start, end),
        }
        start = end;
    }
    Ok(count.report(path, text))
    // boring:reason[51] Both lexer cursors must process the final token before the report is known.
}

#[cfg(test)]
mod tests_for_review_effective_lines;
