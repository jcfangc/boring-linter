//! theme: theme_header
//! Check the header of a Rust module that opted into a theme in the ownership graph.

use super::{Body, inner_doc};
use crate::consts::{MODULE_THEME, ONE_LINE};
use crate::general::{has_intent_text, reason_number};
use crate::rust::line_comments;
use syn::spanned::Spanned;

const BLANK: &str = "";
const DOC: &str = "//!";
const FIELD: &str = "//! theme: ";
const APPROVAL: &str = "110";
const BOM: char = '\u{feff}';

const ORDER: &str = "Start the module with `//! theme: <name>`, then explain its responsibility on the next `//!` line.";
const DESCRIPTION: &str =
    "Explain the module's responsibility on a `//!` line immediately after the theme.";
const PLACEMENT: &str = "In a themed file place a single `// boring:reason[110] ...` after the module docs and one blank line, before code.";

// A structural mismatch has a fixed repair and a physical site inside the selected source.
pub(super) struct Issue {
    pub(super) line: usize,
    pub(super) cause: &'static str,
}

pub(super) fn check_header(
    body: &Body<'_>,
    // boring:reason[50] A source span is a Copy handle to the inline module braces.
    inline: Option<proc_macro2::Span>,
) -> Option<Issue> {
    // Only literal inner module docs establish a theme. Ignore examples in code, strings and outer documentation.
    let declared = body.attrs.iter().filter_map(inner_doc).any(|doc| {
        // A declaration may occur inside a multiline attribute even when its layout is wrong.
        doc.lines()
            .any(|line| line.trim().starts_with(MODULE_THEME))
    });
    // Owner resolution and ordinary file approvals remain independent for unthemed modules.
    if !declared {
        // Absence of a theme never creates a new documentation obligation.
        return None;
    }
    let start = inline.map_or(ONE_LINE, |braces| braces.start().line + ONE_LINE);
    let mut lines = body
        .source
        .trim_start_matches(BOM)
        .lines()
        .skip(start - ONE_LINE);
    let first = lines.next().unwrap_or_default();
    // Only inline declarations indent the module header inside a surrounding block.
    let theme = if inline.is_some() {
        // An inline header is relative to the opening brace.
        first.trim_start()
    } else {
        // A file module begins at the left edge.
        first
    };
    // A field found later in the module cannot validate an unrelated first line.
    if theme
        .strip_prefix(FIELD)
        .is_none_or(|name| name.trim().is_empty())
    {
        // The first line is the insertion point for the theme declaration.
        return Some(Issue {
            line: start,
            cause: ORDER,
        });
    }
    // The same lexer prefix delimits both the initial explanation and optional continuation lines.
    let docs = lines.take_while(|line| line.trim_start().starts_with(DOC));
    let mut count = ONE_LINE;
    // The required explanation starts directly below the declaration.
    for line in docs {
        // A duplicate field is never an explanation, even in a crate root.
        let value = line
            .trim_start()
            .strip_prefix(DOC)
            .unwrap_or_default()
            .trim();
        // boring:reason[25] Only the first description line is mandatory. More doc lines are permitted.
        if value.starts_with(MODULE_THEME) || count == ONE_LINE && !has_intent_text(value) {
            // Identify the offending doc field before considering a file exception.
            return Some(Issue {
                line: start + count,
                cause: DESCRIPTION,
            });
        }
        count += ONE_LINE;
    }
    // Missing or interrupted module docs cannot borrow explanation text from after a reason.
    if count == ONE_LINE {
        // Mark the line where a responsibility must be introduced.
        return Some(Issue {
            line: start + ONE_LINE,
            cause: DESCRIPTION,
        });
    }
    // A later doc field cannot resume the header after a blank or an ordinary comment.
    if let Some(extra) = body.attrs.iter().find(|attr| {
        // Only local inner docs belong to this header.
        attr.span().start().line >= start + count && inner_doc(attr).is_some()
    }) {
        // This is the first detached line of the inner documentation.
        return Some(Issue {
            line: extra.span().start().line,
            cause: DESCRIPTION,
        });
    }
    // A length reason covers its whole file; no inline module can claim the enclosing file's reason.
    if inline.is_some() {
        // Inline docs have no separate file header.
        return None;
    }
    // A later approval cannot attach after an item. Inspect only lexer-confirmed comments.
    let mut reasons =
        line_comments(body.source).filter(|comment| reason_number(comment.1) == Some(APPROVAL));
    // A short themed file or a file approved at a broader scope needs no synthetic reason.
    // boring:reason[26] The existing lexer returns the comment and its one-based source line together.
    let (line, comment) = reasons.next()?;
    let mut tail = body.source.lines().skip(count);
    // The reason must occupy its own paragraph before the first item.
    if line != start + count + ONE_LINE
        || tail.next() != Some(BLANK)
        || tail.next() != Some(comment)
    {
        // Point at the actual misplaced approval, including one after the first item.
        return Some(Issue {
            line,
            cause: PLACEMENT,
        });
    }
    reasons.next().map(|extra| Issue {
        line: extra.0,
        cause: PLACEMENT,
    })
    // boring:reason[51] Count the entire doc block and search for a second approval before accepting the header.
}

#[cfg(test)]
mod tests_for_check_header;
