use std::collections::BTreeMap;
use std::path::Path;

use syn::visit::{self, Visit};

use crate::general::funcs_for_source_reasons::reason_number;
use crate::{Diagnostic, Severity};

pub fn review_mutable_scopes<'a>(path: &'a Path, source: &str) -> syn::Result<Vec<Diagnostic<'a>>> {
    let source = source.strip_prefix('\u{feff}').unwrap_or(source);
    let (source, line_offset) = if source
        .strip_prefix("#!")
        .is_some_and(|rest| !rest.trim_start().starts_with('['))
    {
        (source.split_once('\n').map_or("", |(_, code)| code), 1)
    } else {
        (source, 0)
    };
    let syntax = syn::parse_str::<syn::File>(source)?;
    let mut comments = BTreeMap::new();
    let mut offset = 0;
    let mut line = 1;
    for token in rustc_lexer::tokenize(source) {
        let text = &source[offset..offset + token.len];
        if matches!(token.kind, rustc_lexer::TokenKind::LineComment)
            && reason_number(text) == Some("51")
        {
            comments.insert(line, offset);
        }
        offset += token.len;
        line += text.bytes().filter(|&byte| byte == b'\n').count();
    }
    let mut scan = ScopeReview {
        path,
        source,
        comments,
        line_offset,
        findings: Vec::new(),
    };
    scan.visit_file(&syntax);
    Ok(scan.findings)
}

struct ScopeReview<'a, 'source> {
    path: &'a Path,
    source: &'source str,
    comments: BTreeMap<usize, usize>,
    line_offset: usize,
    findings: Vec<Diagnostic<'a>>,
}

impl ScopeReview<'_, '_> {
    fn has_closing_reason(&self, block: &syn::Block) -> bool {
        let close = block.brace_token.span.close();
        let range = close.byte_range();
        let line = close.start().line;

        // A trailing reason belongs to the final brace on its line.
        if let Some(&offset) = self.comments.get(&line)
            && offset >= range.end
            && self.source[range.end..offset].chars().all(|character| {
                character.is_whitespace() || matches!(character, ';' | ',' | ')' | ']')
            })
        {
            return true;
        }

        // A standalone reason immediately before the closing brace is inside this block.
        let Some(&offset) = self.comments.get(&line.saturating_sub(1)) else {
            return false;
        };
        offset >= block.brace_token.span.open().byte_range().end
            && self.source[..offset]
                .rsplit('\n')
                .next()
                .is_some_and(|text| text.trim().is_empty())
            && self.source[..range.start]
                .rsplit('\n')
                .next()
                .is_some_and(|text| text.trim().is_empty())
    }
}

impl<'ast> Visit<'ast> for ScopeReview<'_, '_> {
    fn visit_block(&mut self, block: &'ast syn::Block) {
        let has_mutable_binding = block.stmts.iter().any(|statement| {
            let syn::Stmt::Local(local) = statement else {
                return false;
            };
            let mut binding = MutableBinding(false);
            binding.visit_pat(&local.pat);
            binding.0
        });
        if has_mutable_binding && !self.has_closing_reason(block) {
            self.findings.push(Diagnostic {
                rule: "RUST_MUTABLE_SCOPE",
                path: self.path,
                line: block.brace_token.span.close().start().line + self.line_offset,
                severity: Severity::Review,
                cause: "This block contains a mutable local binding.".into(),
                remedy: "Keep mutable bindings in the smallest possible block. Explain which operations require this scope and when it could be narrowed with boring:reason[51] at the closing brace or on the preceding line.",
                exemption_reason: None,
            });
        }
        visit::visit_block(self, block);
    }
}

struct MutableBinding(bool);

impl<'ast> Visit<'ast> for MutableBinding {
    fn visit_pat_ident(&mut self, pattern: &'ast syn::PatIdent) {
        self.0 |= pattern.mutability.is_some();
        visit::visit_pat_ident(self, pattern);
    }
}
