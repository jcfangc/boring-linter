//! theme: mutable_scopes
//! Pair mutable locals with the innermost block that bounds their lifetime and its closing explanation.

use std::collections::BTreeMap;
use std::path::Path;

use syn::visit::{self, Visit};

use crate::general::reason_number;
use crate::{Diagnostic, Severity};

const BOM: char = '\u{feff}';
const ORIGIN: usize = 0;
const FIRST_LINE: usize = 1;
const LF: char = '\n';
const RULE: &str = "51";
const SUFFIX: [char; 4] = [';', ',', ')', ']'];
const CODE: &str = "RUST_MUTABLE_SCOPE";
const CAUSE: &str = "This block contains a mutable local binding.";
const REMEDY: &str = "Keep mutable bindings in the smallest possible block. Explain which operations require this scope and when it could be narrowed with boring:reason[51] at the closing brace or on the preceding line.";

pub fn review_mutable_scopes<'a>(path: &'a Path, source: &str) -> syn::Result<Vec<Diagnostic<'a>>> {
    // Keep byte offsets relative to the exact input syn tokenized, including the first newline.
    let source = source.strip_prefix(BOM).unwrap_or(source);
    let syntax = syn::parse_file(source)?;
    let source = &source[syntax.shebang.as_ref().map_or(ORIGIN, String::len)..];
    // boring:reason[24] Each closing brace probes two lines in the same sparse index.
    let comments = super::funcs_for_line_comments::positioned_comments(source)
        .filter(|comment| reason_number(comment.text) == Some(RULE))
        .map(|comment| {
            // boring:reason[26] BTreeMap consumes a line key and byte offset as a pair.
            (comment.line, comment.offset)
        })
        .collect();
    let mut scan = ScopeReview {
        path,
        source,
        comments,
        // boring:reason[24] Return one diagnostic per unexplained block in traversal order.
        findings: Vec::new(),
    };
    scan.visit_file(&syntax);
    Ok(scan.findings)
    // boring:reason[51] The visitor accumulates findings until the last nested block is visited.
}

// Keep the reason index and span coordinates tied to the same source slice.
struct ScopeReview<'a, 'source> {
    path: &'a Path,
    source: &'source str,
    comments: BTreeMap<usize, usize>,

    findings: Vec<Diagnostic<'a>>,
}

impl ScopeReview<'_, '_> {
    fn has_closing_reason(&self, block: &syn::Block) -> bool {
        let braces = &block.brace_token;
        let delimiters = braces.span;
        let close = delimiters.close();
        let range = close.byte_range();
        let line = close.start().line;

        // A trailing reason belongs to the final brace on its line.
        if let Some(&offset) = self.comments.get(&line)
            && self.source.get(range.end..offset).is_some_and(|gap| {
                // Check the complete gap so an earlier brace cannot share this explanation.
                gap.chars().all(|character| {
                    // Permit only punctuation terminating the surrounding expression.
                    character.is_whitespace() || SUFFIX.contains(&character)
                })
            })
        {
            // No intervening code can claim this reason.
            return true;
        }

        // A standalone reason immediately before the closing brace is inside this block.
        let Some(&offset) = self.comments.get(&line.saturating_sub(FIRST_LINE)) else {
            // No matching evidence at this position.
            return false;
        };
        offset >= delimiters.open().byte_range().end
            && self.source[..offset]
                .rsplit(LF)
                .next()
                .is_some_and(|text| text.trim().is_empty())
            && self.source[..range.start]
                .rsplit(LF)
                .next()
                .is_some_and(|text| text.trim().is_empty())
    }
}

impl<'ast> Visit<'ast> for ScopeReview<'_, '_> {
    fn visit_block(&mut self, block: &'ast syn::Block) {
        let has_mutable_binding = block.stmts.iter().any(|statement| {
            // Count declarations directly owned by this block.
            let syn::Stmt::Local(local) = statement else {
                // No matching evidence at this position.
                return false;
            };
            let mut binding = MutableBinding::default();
            binding.visit_pat(&local.pat);
            binding.0
            // boring:reason[51] The flag must survive the entire pattern traversal and is reset per local.
        });
        // Multiple locals share one closing explanation.
        if has_mutable_binding && !self.has_closing_reason(block) {
            // Report the exact line where a trailing reason would be accepted.
            let braces = &block.brace_token;
            let span = braces.span;
            self.findings.push(Diagnostic {
                rule: CODE,
                path: self.path,
                line: span.close().start().line,
                severity: Severity::Review,
                cause: CAUSE.into(),
                remedy: REMEDY,
                exemption_reason: None,
            });
        }
        visit::visit_block(self, block);
    }
}

// boring:reason[69] A local flag type lets us implement the external syn visitor trait.
#[derive(Default)]
struct MutableBinding(bool);

impl<'ast> Visit<'ast> for MutableBinding {
    fn visit_pat_ident(&mut self, pattern: &'ast syn::PatIdent) {
        self.0 |= pattern.mutability.is_some();
        visit::visit_pat_ident(self, pattern);
    }
}

#[cfg(test)]
mod test_support_for_review_mutable_scopes;

#[cfg(test)]
mod tests_for_review_mutable_scopes;

#[cfg(test)]
mod tests_for_has_closing_reason;

#[cfg(test)]
mod tests_for_visit_block;

#[cfg(test)]
mod tests_for_visit_pat_ident;
