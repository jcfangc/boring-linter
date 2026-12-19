//! Extract genuine Rust line comments with their source line numbers.

pub fn line_comments(source: &str) -> impl Iterator<Item = (usize, &str)> {
    let mut offset = 0;
    let mut line = 1;
    rustc_lexer::tokenize(source).filter_map(move |token| {
        let start = offset;
        let start_line = line;
        offset += token.len;
        let text = &source[start..offset];
        line += text.bytes().filter(|&b| b == b'\n').count();
        // The lexer keeps the CR in a line comment, while str::lines drops it.
        matches!(token.kind, rustc_lexer::TokenKind::LineComment)
            .then(|| (start_line, text.strip_suffix('\r').unwrap_or(text)))
    })
}
