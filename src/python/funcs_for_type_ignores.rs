//! theme: type_ignores
//! Find suppression directives in Python comment tokens, independently of type inference.
use super::source_lines::{SourceLines, normalize};
use crate::consts::PYRIGHT_DIRECTIVE;
use crate::{Diagnostic, Severity, general::LineReasons};
use rustpython_parser::{Mode, Tok, lexer};
use std::path::Path;
const RULE: &str = "PYTHON_TYPE_IGNORE";
const NUMBER: u16 = 109;
const ACTION: &str =
    "Fix the type or document this one suppression with a preceding boring:reason[109].";
const HASH: char = '#';
const COLON: char = ':';
const TYPE: &str = "type";
const PYRIGHT: &str = "pyright";
const IGNORE: &str = "ignore";
const BRACKET: char = '[';
const CLOSE: char = ']';
const SOURCE: &str = "<python>";
const TYPE_DIRECTIVE: &str = "type: ignore";

pub fn review_type_ignores<'a>(
    path: &'a Path,
    source: &str,
) -> Result<Vec<Diagnostic<'a>>, rustpython_parser::ParseError> {
    let source = normalize(source);
    let starts = SourceLines::new(&source);
    // boring:reason[24] Retain only comment lines for adjacent reason matching after a successful parse.
    let mut comments = Vec::new();
    // boring:reason[24] Store each affected site until its reason and the entire input have been verified.
    let mut findings = Vec::new();
    let tokens = lexer::lex(&source, Mode::Module).inspect(|item| {
        // A string containing a hash cannot authorize or suppress a check.
        // boring:reason[26] RustPython delivers the comment together with its source range.
        let Ok((Tok::Comment(comment), span)) = item else {
            // Pass every token to the parser for syntax validation.
            return;
        };
        let line = starts.line(span.start().to_usize());
        comments.push(line);
        // One finding per affected comment identifies the directive family.
        if let Some(directive) = directive(comment) {
            // Preserve the physical line even when the comment follows code.
            findings.push(Diagnostic {
                rule: RULE,
                path,
                line,
                severity: Severity::Review,
                cause: format!("Python type checking is suppressed by {directive}."),
                remedy: ACTION,
                exemption_reason: None,
            });
        }
    });
    rustpython_parser::parse_tokens(tokens, Mode::Module, SOURCE)?;
    let reasons = LineReasons::new(&source, comments.into_iter());
    findings.retain(|row| !reasons.contains(row.line, NUMBER));
    Ok(findings)
    // boring:reason[51] The final pass removes only sites with matching lexer-confirmed reasons.
}

fn directive(comment: &str) -> Option<&'static str> {
    comment.strip_prefix(HASH)?.split(HASH).find_map(|piece| {
        // A directive begins a comment section, including a second tool after another hash.
        // boring:reason[26] split_once separates the checker name and its directive argument.
        let (family, value) = piece.trim_start().split_once(COLON)?;
        let suffix = value.trim_start().strip_prefix(IGNORE)?;
        // Ordinary words such as ignored and ignoreMe have no directive boundary.
        if let Some(codes) = suffix.trim_start().strip_prefix(BRACKET) {
            // Unterminated codes are prose or a malformed directive.
            codes.split_once(CLOSE)?;
        } else if suffix.starts_with(|ch: char| !ch.is_whitespace()) {
            // Keep the keyword distinct from neighboring text.
            return None;
        }
        // Type checking and Pyright share the ignore keyword.
        match family {
            // Retain the tool in the user-facing message.
            TYPE => Some(TYPE_DIRECTIVE),
            // Pyright also supports bracketed report codes.
            PYRIGHT => Some(PYRIGHT_DIRECTIVE),
            // Other tools own their independent directives.
            _ => None,
        }
    })
}

#[cfg(test)]
mod tests_for_directive {
    use super::*;
    const NOTE: &str = "# noqa: ANN401 # pyright: ignore[reportAny]";
    const PROSE: &str = "# explain type: ignore";
    const UNRELATED: &str = "# type: ignoreSomething";
    #[test]
    fn a_secondary_tool_has_its_own_section() {
        assert_eq!(directive(NOTE), Some(PYRIGHT_DIRECTIVE));
        assert_eq!(directive(PROSE), None);
        assert_eq!(directive(UNRELATED), None);
    }
    proptest::proptest! {
        #[test]
        fn bracketed_codes_preserve_the_checker(tool in "type|pyright", codes in "[a-zA-Z0-9_-]{1,16}",pad in "[ \\t]{0,9}") {
            let text=format!("#{pad}{tool}:{pad}ignore[{codes}]");
            assert_eq!(directive(&text).unwrap(),format!("{tool}: ignore"));
        }
    }
}

#[cfg(test)]
mod tests_for_review_type_ignores {
    use super::*;
    const INPUT: &str = "app.py";
    const CODE: &str =
        "\u{feff}# type: ignore\r\nx = 1  # pyright: ignore[reportUnknownMemberType]";
    #[test]
    fn bom_and_crlf_keep_physical_sites() {
        let findings = review_type_ignores(Path::new(INPUT), CODE).unwrap();
        assert!(findings.iter().map(|row| row.line).eq([1, 2]));
    }
    proptest::proptest! {
        #[test]
        fn quoted_markers_are_never_comments(prefix in "[a-z]{0,32}",tool in "type|pyright") {
            let source=format!("x = '{prefix}# {tool}: ignore[code]'");
            assert!(review_type_ignores(Path::new(INPUT),&source).unwrap().is_empty());
        }
    }
}
