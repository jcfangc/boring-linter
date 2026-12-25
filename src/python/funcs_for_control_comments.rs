//! Count Python control keywords, including clauses that share one AST node.

use crate::Diagnostic;
use crate::general::funcs_for_control_comments::ControlComments;
use rustpython_parser::{Mode, Parse, ParseError, Tok, ast, lexer};
use std::path::Path;

pub fn check_control_comments<'a>(
    path: &'a Path,
    source: &str,
) -> Result<Vec<Diagnostic<'a>>, ParseError> {
    let source = source.strip_prefix('\u{feff}').unwrap_or(source);
    let source = source.replace("\r\n", "\n").replace('\r', "\n");
    // Validate the module before using the parser's soft-keyword and comment tokens.
    ast::Suite::parse(&source, "<python source>")?;
    let mut comments = Vec::new();
    let mut sites = Vec::new();
    let mut line = 1;
    let mut offset = 0;
    let mut tokens = lexer::lex(&source, Mode::Module).flatten().peekable();
    // Visit every clause, including filters in comprehensions and ternary decisions.
    while let Some((token, span)) = tokens.next() {
        let start = span.start().to_usize();
        line += source[offset..start]
            .bytes()
            .filter(|&b| b == b'\n')
            .count();
        offset = start;
        // A conditional expression has one decision. Only a statement else has a colon.
        let kind = match token {
            // Only lexer-confirmed comments can supply intent.
            Tok::Comment(_) => {
                comments.push((line, &source[start..span.end().to_usize()]));
                continue;
            }
            // Async loops and comprehensions share this iteration token.
            Tok::For => "for loop",
            // The termination predicate needs its own explanation.
            Tok::While => "while loop",
            // Conditional expressions and comprehension filters also select a path.
            Tok::If => "if condition",
            // Keep chained alternatives independent of the initial test.
            Tok::Elif => "elif condition",
            // The parser resolves the soft keyword in statement position.
            Tok::Match => "match statement",
            // Each pattern explains its own outcome.
            Tok::Case => "case branch",
            // A ternary fallback shares the explanation of its condition.
            // The colon distinguishes a suite from the value in a conditional expression.
            Tok::Else if matches!(tokens.peek(), Some((Tok::Colon, _))) => "else branch",
            // Names and literal contents do not introduce control flow.
            _ => continue,
        };
        sites.push((line, kind, matches!(token, Tok::Else).then_some(line)));
    }
    let mut scan = ControlComments::new(&source, comments.into_iter());
    // Resolve the following line of a fallback only after lexing its comments.
    for (line, kind, body) in sites {
        scan.inspect(line, kind, body);
    }
    Ok(scan.diagnostics(path))
}
