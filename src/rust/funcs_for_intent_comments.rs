use std::collections::BTreeSet;
use std::path::Path;

use proc_macro2::{Span, TokenStream, TokenTree};
use syn::parse::{ParseStream, Parser};
use syn::spanned::Spanned;
use syn::visit::{self, Visit};
use syn::{Block, Item, Stmt};

use crate::Diagnostic;
use crate::general::type_intent_boundaries::{
    IntentBoundaries, has_blank_line, indentation_level, intent_diagnostic,
};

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
        .map(|line| intent_diagnostic(path, line + line_offset, "RUST_INTENT_COMMENT"))
        .collect())
}

struct IntentScan<'a> {
    source: &'a str,
    boundaries: &'a IntentBoundaries,
    depth: Option<usize>,
    missing: BTreeSet<usize>,
}

impl IntentScan<'_> {
    fn inspect(&mut self, previous_end: usize, first: bool, span: Span) {
        let start = span.byte_range().start;
        let Some(gap) = self.source.get(previous_end..start) else {
            return;
        };
        let gap = if first {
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
        indentation_level(prefix, self.boundaries.indent_width)
    }

    fn layout_boundary(&self, previous: &Stmt, current: &Stmt) -> bool {
        let before = previous.span().byte_range();
        let after = current.span().byte_range();
        let blank_line = self.boundaries.blank_line
            && self
                .source
                .get(before.end..after.start)
                .is_some_and(has_blank_line);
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

    fn keyword_candidate(&self, span: Span) -> bool {
        if self.boundaries.keywords.is_empty() {
            return false;
        }
        let Some(text) = self.source.get(span.byte_range()) else {
            return false;
        };
        let parser = |input: ParseStream<'_>| {
            let attrs = input.call(syn::Attribute::parse_outer)?;
            let visibility: syn::Visibility = input.parse()?;
            let tokens: TokenStream = input.parse()?;
            let Some(TokenTree::Ident(word)) = tokens.into_iter().next() else {
                return Ok(false);
            };
            let word = word.to_string();
            // The compiler's missing_docs lint owns Rust public declarations.
            Ok(!matches!(visibility, syn::Visibility::Public(_))
                && !has_docs(&attrs)
                && self.boundaries.keywords.contains(&word)
                && syn::parse_str::<syn::Ident>(&word).is_err())
        };
        parser.parse_str(text).unwrap_or(false)
    }

    fn inspect_items(&mut self, items: &[Item], opening: usize, attrs: &[syn::Attribute]) {
        if self.boundaries.keywords.is_empty() {
            return;
        }
        let inner = attrs
            .iter()
            .rev()
            .find(|attr| matches!(attr.style, syn::AttrStyle::Inner(_)));
        let mut end = inner.map_or(opening, |attr| attr.span().byte_range().end);
        let mut first = inner.is_none();
        for item in items {
            if self.keyword_candidate(item.span()) {
                self.inspect(end, first, item.span());
            }
            end = item.span().byte_range().end;
            first = false;
        }
    }
}

impl<'ast> Visit<'ast> for IntentScan<'_> {
    fn visit_file(&mut self, file: &'ast syn::File) {
        self.inspect_items(&file.items, 0, &file.attrs);
        visit::visit_file(self, file);
    }

    fn visit_item_mod(&mut self, module: &'ast syn::ItemMod) {
        if let Some((brace, items)) = &module.content {
            self.inspect_items(items, brace.span.open().byte_range().end, &module.attrs);
        }
        visit::visit_item_mod(self, module);
    }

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
            if layout_candidate || self.keyword_candidate(statement.span()) {
                let previous_end =
                    previous.map_or(opening, |before| before.span().byte_range().end);
                self.inspect(previous_end, previous.is_none(), statement.span());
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

fn has_docs(attrs: &[syn::Attribute]) -> bool {
    attrs.iter().any(|attr| {
        let syn::Meta::NameValue(meta) = &attr.meta else {
            return false;
        };
        let syn::Expr::Lit(syn::ExprLit {
            lit: syn::Lit::Str(text),
            ..
        }) = &meta.value
        else {
            return false;
        };
        attr.path().is_ident("doc") && text.value().chars().any(char::is_alphanumeric)
    })
}

fn comment_has_text(gap: &str) -> bool {
    // Rust has only line and block comments in this trivia, and either may
    // be preceded by blank lines. Delimiters and whitespace alone do not count.
    let gap = gap.trim_start();
    (gap.starts_with("//") || gap.starts_with("/*")) && gap.chars().any(char::is_alphanumeric)
}
