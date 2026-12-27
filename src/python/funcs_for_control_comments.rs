//! theme: control_comments
//! Count Python control keywords, including clauses that share one AST node.

use super::source_lines::{SourceLines, normalize};
use crate::Diagnostic;
use crate::general::funcs_for_control_comments::ControlComments;
use rustpython_parser::{Mode, ParseError, Tok, lexer, parse_tokens};
use std::path::Path;

const INPUT: &str = "<python source>";
const FOR: &str = "for loop";
const WHILE: &str = "while loop";
const IF: &str = "if condition";
const ELIF: &str = "elif condition";
const MATCH: &str = "match statement";
const CASE: &str = "case branch";
const ELSE: &str = "else branch";

/// Preserve separate decisions even when they share a physical line.
struct Decision {
    line: usize,
    kind: &'static str,
    fallback: Option<usize>,
}

pub fn check_control_comments<'a>(
    path: &'a Path,
    source: &str,
) -> Result<Vec<Diagnostic<'a>>, ParseError> {
    let source = normalize(source);
    let lines = SourceLines::new(&source);
    // boring:reason[24] Keep one borrowed span per comment until syntax validation finishes.
    let mut comments = Vec::new();
    // boring:reason[24] Defer one entry per decision until fallback comments have been lexed.
    let mut sites = Vec::new();
    let mut pending_else = None;
    let tokens = lexer::lex(&source, Mode::Module).inspect(|item| {
        // The parser handles malformed input and discards all provisional sites on error.
        let Ok(entry) = item else {
            // Do not assign a location to a failed token.
            return;
        };
        let token = &entry.0;
        let span = entry.1;
        let start = span.start().to_usize();
        let alternative = pending_else.take();
        // Record decisions before the parser discards comments and continuation tokens.
        let kind = match token {
            // Only lexer-confirmed comments can supply intent.
            Tok::Comment(_) => {
                // boring:reason[26] ControlComments consumes each line paired with its borrowed token.
                comments.push((lines.line(start), &source[start..span.end().to_usize()]));
                return;
            }
            // Async loops and comprehensions share this iteration token.
            Tok::For => FOR,
            // The termination predicate needs an explanation.
            Tok::While => WHILE,
            // Conditional expressions and comprehension filters also select a path.
            Tok::If => IF,
            // Keep chained alternatives independent of the initial test.
            Tok::Elif => ELIF,
            // The parser resolves the soft keyword in statement position.
            Tok::Match => MATCH,
            // Each pattern explains its own outcome.
            Tok::Case => CASE,
            // Wait for a colon to distinguish a suite from a conditional expression.
            Tok::Else => {
                // Retain the keyword location through explicit line continuation.
                pending_else = Some(lines.line(start));
                return;
            }
            // The colon opens the fallback, even when it follows a continued line.
            // An unrelated colon cannot consume a decision credit.
            Tok::Colon if alternative.is_some() => ELSE,
            // Names and literal contents do not introduce control flow.
            _ => return,
        };
        let line = lines.line(start);
        sites.push(Decision {
            line: alternative.unwrap_or(line),
            kind,
            fallback: alternative.map(|_| line),
        });
    });
    parse_tokens(tokens, Mode::Module, INPUT)?;
    let mut scan = ControlComments::new(&source, comments.into_iter());
    // Resolve each standalone comment once in source order.
    for site in sites {
        // Fallback sites can also use the first comment inside the block.
        scan.inspect(site.line, site.kind, site.fallback);
    }
    Ok(scan.diagnostics(path))
    // boring:reason[51] Token collection feeds the validated decision list, then the scan consumes it before returning diagnostics.
}
#[cfg(test)]
mod tests_for_check_control_comments;
