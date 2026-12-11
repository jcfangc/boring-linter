use std::collections::BTreeSet;
use std::num::NonZeroUsize;
use std::path::Path;

use syn::spanned::Spanned;
use syn::visit::{self, Visit};
use syn::{Block, Item, Stmt};

use crate::{Diagnostic, Severity};

pub struct IntentBoundaries {
    pub blank_line: bool,
    pub brace: bool,
    pub indentation: bool,
    pub declaration: bool,
    pub brace_depth: NonZeroUsize,
    pub indent_depth: NonZeroUsize,
    pub indent_width: NonZeroUsize,
}

pub fn check_intent_comments<'a>(
    path: &'a Path,
    source: &str,
    boundaries: &IntentBoundaries,
) -> syn::Result<Vec<Diagnostic<'a>>> {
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
    let mut scan = IntentScan {
        source,
        boundaries,
        depth: None,
        missing: BTreeSet::new(),
    };
    scan.visit_file(&syntax);
    Ok(scan
        .missing
        .into_iter()
        .map(|line| Diagnostic {
            rule: "RUST_INTENT_COMMENT",
            path,
            line: line + line_offset,
            severity: Severity::Review,
            cause: "Candidate logic block has no explanatory comment before its first statement.".into(),
            remedy: "If this block has an independent purpose, add a preceding comment explaining that purpose or the invariant it protects.",
            exemption_reason: None,
        })
        .collect())
}

struct IntentScan<'a> {
    source: &'a str,
    boundaries: &'a IntentBoundaries,
    depth: Option<usize>,
    missing: BTreeSet<usize>,
}

impl IntentScan<'_> {
    fn inspect(&mut self, previous_end: usize, follows_open_brace: bool, statement: &Stmt) {
        let span = statement.span();
        let start = span.byte_range().start;
        let Some(gap) = self.source.get(previous_end..start) else {
            return;
        };
        let gap = if follows_open_brace {
            gap
        } else {
            gap.split_once('\n').map_or("", |(_, later)| later)
        };
        // The syntax tree bounds this gap to trivia. String literals and
        // tokens inside a macro cannot masquerade as preceding comments.
        if !comment_has_text(gap) {
            self.missing.insert(span.start().line);
        }
    }

    fn indentation_at(&self, offset: usize) -> Option<usize> {
        let prefix = self.source.get(..offset)?.rsplit('\n').next()?;
        let mut spaces = 0;
        let mut tabs = 0;
        for byte in prefix.bytes() {
            match byte {
                b' ' => spaces += 1,
                b'\t' => tabs += 1,
                _ => return None,
            }
        }
        Some(tabs + spaces / self.boundaries.indent_width)
    }

    fn layout_boundary(&self, previous: &Stmt, current: &Stmt) -> bool {
        let before = previous.span().byte_range();
        let after = current.span().byte_range();
        let blank_line = self.boundaries.blank_line
            && self
                .source
                .get(before.end..after.start)
                .and_then(|gap| gap.split_once('\n')?.1.rsplit_once('\n'))
                .is_some_and(|(whole_lines, _)| {
                    whole_lines.split('\n').any(|line| line.trim().is_empty())
                });
        let changed_indent = self.boundaries.indentation
            && self
                .indentation_at(before.start)
                .zip(self.indentation_at(after.start))
                .is_some_and(|(old, new)| old != new && new >= self.boundaries.indent_depth.get());
        blank_line || changed_indent
    }

    fn visit_function(&mut self, visit: impl FnOnce(&mut Self)) {
        let outer = self.depth.replace(0);
        visit(self);
        self.depth = outer;
    }
}

impl<'ast> Visit<'ast> for IntentScan<'_> {
    fn visit_item_fn(&mut self, function: &'ast syn::ItemFn) {
        self.visit_function(|scan| visit::visit_item_fn(scan, function));
    }

    fn visit_impl_item_fn(&mut self, method: &'ast syn::ImplItemFn) {
        self.visit_function(|scan| visit::visit_impl_item_fn(scan, method));
    }

    fn visit_trait_item_fn(&mut self, method: &'ast syn::TraitItemFn) {
        self.visit_function(|scan| visit::visit_trait_item_fn(scan, method));
    }

    fn visit_block(&mut self, block: &'ast Block) {
        let Some(outer) = self.depth else {
            visit::visit_block(self, block);
            return;
        };
        let depth = outer + 1;
        self.depth = Some(depth);
        let opening = block.brace_token.span.open().byte_range().end;
        let mut previous: Option<&Stmt> = None;
        let mut first = true;
        for statement in &block.stmts {
            let executable = !matches!(statement, Stmt::Item(_));
            let layout_candidate = executable
                && ((first && self.boundaries.brace && depth >= self.boundaries.brace_depth.get())
                    || previous.is_some_and(|before| self.layout_boundary(before, statement)));
            let declaration_candidate = self.boundaries.declaration
                && matches!(
                    statement,
                    Stmt::Local(_) | Stmt::Item(Item::Const(_) | Item::Static(_))
                );
            if layout_candidate || declaration_candidate {
                let previous_end =
                    previous.map_or(opening, |before| before.span().byte_range().end);
                self.inspect(previous_end, previous.is_none(), statement);
            }
            if executable {
                first = false;
            }
            previous = Some(statement);
        }
        visit::visit_block(self, block);
        self.depth = Some(outer);
    }
}

fn comment_has_text(gap: &str) -> bool {
    // Rust has only line and block comments in this trivia, and either may
    // be preceded by blank lines. Delimiters and whitespace alone do not count.
    let gap = gap.trim_start();
    (gap.starts_with("//") || gap.starts_with("/*")) && gap.chars().any(char::is_alphanumeric)
}
