use std::collections::BTreeSet;
use std::path::Path;

use proc_macro2::{Span, TokenStream, TokenTree};
use syn::ext::IdentExt;
use syn::parse::{ParseStream, Parser};
use syn::spanned::Spanned;
use syn::visit::{self, Visit};
use syn::{Block, Item, Stmt};

use crate::Diagnostic;
use crate::general::type_intent_boundaries::{
    IntentBoundaries, has_blank_line, has_intent_text, indentation_level, intent_diagnostic,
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
        function_inner_attrs_end: None,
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
    function_inner_attrs_end: Option<usize>,
    missing: BTreeSet<usize>,
}

impl IntentScan<'_> {
    fn inspect(&mut self, previous_end: usize, first: bool, span: Span) {
        let start = span.byte_range().start;
        let Some(gap) = self.source.get(previous_end..start) else {
            return;
        };
        // The syntax tree bounds the gap to trivia, but comments can span lines.
        if !comment_has_text(gap, first) {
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
                .is_some_and(trivia_has_blank_line);
        let changed_indent = self.boundaries.indentation
            && self
                .indentation_at(before.start)
                .zip(self.indentation_at(after.start))
                .is_some_and(|(old, new)| old != new && new >= self.boundaries.indent_depth.get());
        blank_line || changed_indent
    }

    fn visit_function(&mut self, attrs: &[syn::Attribute], visit: impl FnOnce(&mut Self)) {
        let last_inner = attrs
            .iter()
            .rev()
            .find(|attr| matches!(attr.style, syn::AttrStyle::Inner(_)))
            .map(|attr| attr.span().byte_range().end);
        let outer = self.depth.replace(0);
        let outer_attrs = std::mem::replace(&mut self.function_inner_attrs_end, last_inner);
        visit(self);
        self.depth = outer;
        self.function_inner_attrs_end = outer_attrs;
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
            input.parse::<syn::Visibility>()?;
            let tokens: TokenStream = input.parse()?;
            Ok(!has_docs(&attrs) && starts_with_keyword(tokens, &self.boundaries.keywords))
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
        self.visit_function(&function.attrs, |scan| visit::visit_item_fn(scan, function));
    }

    fn visit_impl_item_fn(&mut self, method: &'ast syn::ImplItemFn) {
        self.visit_function(&method.attrs, |scan| {
            visit::visit_impl_item_fn(scan, method)
        });
    }

    fn visit_trait_item_fn(&mut self, method: &'ast syn::TraitItemFn) {
        self.visit_function(&method.attrs, |scan| {
            visit::visit_trait_item_fn(scan, method)
        });
    }

    fn visit_block(&mut self, block: &'ast Block) {
        let Some(outer) = self.depth else {
            visit::visit_block(self, block);
            return;
        };
        let depth = outer + 1;
        self.depth = Some(depth);
        let opening = block.brace_token.span.open().byte_range().end;
        let inner_attrs_end = self.function_inner_attrs_end.filter(|_| depth == 1);
        let mut previous: Option<&Stmt> = None;
        let mut first = true;
        for statement in &block.stmts {
            let executable = !matches!(statement, Stmt::Item(_));
            let layout_candidate = executable
                && ((first && self.boundaries.brace && depth >= self.boundaries.brace_depth.get())
                    || previous.is_some_and(|before| self.layout_boundary(before, statement)));
            if layout_candidate || self.keyword_candidate(statement.span()) {
                let previous_end = previous.map_or(inner_attrs_end.unwrap_or(opening), |before| {
                    before.span().byte_range().end
                });
                self.inspect(
                    previous_end,
                    previous.is_none() && inner_attrs_end.is_none(),
                    statement.span(),
                );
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

fn starts_with_keyword(tokens: TokenStream, keywords: &[String]) -> bool {
    // Qualifiers can precede the declaration keyword, e.g. unsafe trait or extern "C" fn.
    let mut tokens = tokens.into_iter().peekable();
    while let Some(TokenTree::Ident(word)) = tokens.next() {
        let word = word.to_string();
        if keywords.contains(&word) && syn::parse_str::<syn::Ident>(&word).is_err() {
            return true;
        }
        match word.as_str() {
            "unsafe" | "async" | "const" | "auto" | "default" => {}
            "extern" => {
                tokens.next_if(|token| matches!(token, TokenTree::Literal(_)));
            }
            _ => break,
        }
    }
    false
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
        attr.path()
            .get_ident()
            .is_some_and(|name| name.unraw() == "doc")
            && has_intent_text(&text.value())
    })
}

fn comment_has_text(gap: &str, first: bool) -> bool {
    let mut rest = gap;
    while !rest.is_empty() {
        rest = rest.trim_start();
        let offset = gap.len() - rest.len();
        let prefix = &gap[..offset];
        let starts_on_own_line = prefix
            .rsplit_once('\n')
            .is_some_and(|(_, line)| line.trim().is_empty());
        let Some(end) = comment_end(rest) else {
            return false;
        };
        if (first || starts_on_own_line) && has_intent_text(&rest[..end]) {
            return true;
        }
        rest = &rest[end..];
    }
    false
}

fn trivia_has_blank_line(mut trivia: &str) -> bool {
    loop {
        let rest = trivia.trim_start();
        if has_blank_line(&trivia[..trivia.len() - rest.len()]) {
            return true;
        }
        let Some(end) = comment_end(rest) else {
            return false;
        };
        trivia = &rest[end..];
    }
}

fn comment_end(trivia: &str) -> Option<usize> {
    if trivia.starts_with("//") {
        return Some(trivia.find('\n').unwrap_or(trivia.len()));
    }
    trivia
        .strip_prefix("/*")
        .map(|body| 2 + block_comment_end(body))
}

fn block_comment_end(body: &str) -> usize {
    let mut rest = body;
    let mut depth = 1;
    while let Some(position) = rest.find(['/', '*']) {
        rest = &rest[position..];
        if let Some(after) = rest.strip_prefix("/*") {
            depth += 1;
            rest = after;
        } else if let Some(after) = rest.strip_prefix("*/") {
            depth -= 1;
            if depth == 0 {
                return body.len() - after.len();
            }
            rest = after;
        } else {
            rest = &rest[1..];
        }
    }
    body.len()
}
