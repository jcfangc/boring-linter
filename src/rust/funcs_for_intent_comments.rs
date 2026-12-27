//! theme: intent_comments
//! Combine Rust declaration locations and comment boundaries without treating string content as documentation.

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

use rustc_lexer::TokenKind;

const BOM: char = '\u{feff}';
const LF: char = '\n';
const RULE: &str = "RUST_INTENT_COMMENT";
const ORIGIN: usize = 0;
const BODY_DEPTH: usize = 1;
const DOC: &str = "doc";
const STRUCT: &str = "struct";
const ENUM: &str = "enum";
const TRAIT: &str = "trait";
const TYPE_KEYWORDS: &[&str] = &[STRUCT, ENUM, TRAIT];
const QUALIFIERS: &[&str] = &["unsafe", "async", "const", "auto", "default"];
const EXTERN: &str = "extern";

pub fn check_intent_comments<'a>(
    path: &'a Path,
    source: &str,
    boundaries: &IntentBoundaries,
) -> syn::Result<Vec<Diagnostic<'a>>> {
    let source = source.strip_prefix(BOM).unwrap_or(source);
    let syntax = syn::parse_file(source)?;
    // Syn removes the shebang but retains its newline, so physical line numbers already match.
    let source = &source[syntax.shebang.as_ref().map_or(ORIGIN, String::len)..];
    let missing = {
        // Resolve the default declaration categories directly from the parsed AST.
        let mut scan = IntentScan {
            source,
            boundaries,
            types_only: boundaries
                .keywords
                .iter()
                .all(|keyword| TYPE_KEYWORDS.contains(&keyword.as_str())),
            depth: None,
            function_inner_attrs_end: None,
            // boring:reason[24] Overlapping signals must report each source line once in ascending order.
            missing: BTreeSet::new(),
        };
        scan.visit_file(&syntax);
        scan.missing
        // boring:reason[51] Depth and missing sites change only during traversal of this syntax tree.
    };
    // boring:reason[24] Return the ordered diagnostic list required by the source checker, bounded by physical lines.
    Ok(missing
        .into_iter()
        .map(|line| intent_diagnostic(path, line, RULE))
        .collect())
}

/// One traversal shares the source slice and tracks depth independently for each function.
struct IntentScan<'a> {
    source: &'a str,
    boundaries: &'a IntentBoundaries,
    types_only: bool,
    depth: Option<usize>,
    function_inner_attrs_end: Option<usize>,
    missing: BTreeSet<usize>,
}

impl IntentScan<'_> {
    // boring:reason[50] Span is a Copy token location supplied by syn.
    fn inspect(&mut self, previous_end: usize, first: bool, candidate: Option<Span>) {
        // Unselected items still delimit the next candidate but need no trivia lookup.
        let Some(span) = candidate else {
            // No configured boundary starts here.
            return;
        };
        let start = span.byte_range().start;
        // Only examine gaps with ordered, in-bounds syntax locations.
        let Some(gap) = self.source.get(previous_end..start) else {
            // Synthetic spans do not define a checkable boundary.
            return;
        };
        // The syntax tree bounds the gap to trivia, but comments can span lines.
        if !comment_has_text(gap, first) {
            // Merge multiple signals pointing to the same physical line.
            self.missing.insert(span.start().line);
        }
    }

    fn indentation_at(&self, offset: usize) -> Option<usize> {
        let prefix = self.source.get(..offset)?.rsplit(LF).next()?;
        let boundaries = self.boundaries;
        indentation_level(prefix, boundaries.indent_width)
    }

    fn layout_boundary(&self, previous: &Stmt, current: &Stmt) -> bool {
        let before = previous.span().byte_range();
        let after = current.span().byte_range();
        let boundaries = self.boundaries;
        let blank_line = boundaries.blank_line
            && self
                .source
                .get(before.end..after.start)
                .is_some_and(trivia_has_blank_line);
        let changed_indent = boundaries.indentation
            && self
                .indentation_at(before.start)
                .zip(self.indentation_at(after.start))
                .is_some_and(|levels| {
                    // The destination level must reach the threshold even when moving outward.
                    levels.0 != levels.1 && levels.1 >= boundaries.indent_depth.get()
                });
        blank_line || changed_indent
    }

    // boring:reason[50] Consume the traversal callback exactly once within this depth frame.
    fn visit_function(&mut self, attrs: &[syn::Attribute], visit: impl FnOnce(&mut Self)) {
        let last_inner = attrs
            .iter()
            .rev()
            .find(|attr| matches!(attr.style, syn::AttrStyle::Inner(_)))
            .map(|attr| attr.span().byte_range().end);
        let outer = self.depth.replace(ORIGIN);
        let outer_attrs = std::mem::replace(&mut self.function_inner_attrs_end, last_inner);
        visit(self);
        self.depth = outer;
        self.function_inner_attrs_end = outer_attrs;
    }

    // boring:reason[50] Both the borrowed optional item and its syntax span implement Copy.
    fn keyword_candidate(&self, item: Option<&Item>, span: Span) -> bool {
        let boundaries = self.boundaries;
        let keywords = &boundaries.keywords;
        // Documentation on the declaration itself satisfies only that declaration.
        let needs_comment = |category: &str, attrs: &[syn::Attribute]| {
            // An explicit keyword subset can omit any of the default type categories.
            keywords.iter().any(|word| word == category) && !has_docs(attrs)
        };
        // Default type declarations already carry their attributes in the syntax tree.
        if self.types_only {
            // Exclude ordinary statements and type-like text inside expressions.
            return match item {
                // Struct declarations include unit and tuple structs.
                Some(Item::Struct(node)) => needs_comment(STRUCT, &node.attrs),
                // Enum variants have separate attributes from the enclosing declaration.
                Some(Item::Enum(node)) => needs_comment(ENUM, &node.attrs),
                // An unsafe qualifier does not change the trait keyword.
                Some(Item::Trait(node)) => needs_comment(TRAIT, &node.attrs),
                // Syn also represents trait aliases as declarations.
                Some(Item::TraitAlias(node)) => needs_comment(TRAIT, &node.attrs),
                // User-selected statement keywords are handled by the generic parser below.
                _ => false,
            };
        }
        // Custom keywords can refer to executable statements as well as declarations.
        let Some(text) = self.source.get(span.byte_range()) else {
            // Never parse outside the candidate's source range.
            return false;
        };
        let parser = |input: ParseStream<'_>| {
            // Skip outer attributes and visibility before testing declaration qualifiers.
            let attrs = input.call(syn::Attribute::parse_outer)?;
            input.parse::<syn::Visibility>()?;
            let tokens: TokenStream = input.parse()?;
            Ok(!has_docs(&attrs) && starts_with_keyword(tokens, keywords))
        };
        parser.parse_str(text).unwrap_or(false)
    }

    fn inspect_items(&mut self, items: &[Item], opening: usize, attrs: &[syn::Attribute]) {
        let boundaries = self.boundaries;
        // Layout signals apply only to executable statements.
        if boundaries.keywords.is_empty() {
            // No declaration scan is needed for a layout-only invocation.
            return;
        }
        let inner = attrs
            .iter()
            .rev()
            .find(|attr| matches!(attr.style, syn::AttrStyle::Inner(_)));
        let mut end = inner.map_or(opening, |attr| attr.span().byte_range().end);
        let mut first = inner.is_none();
        items.iter().for_each(|item| {
            // Capture one span for the candidate and the next boundary.
            let span = item.span();
            // Unselected declarations still delimit the next gap.
            let candidate = self.keyword_candidate(Some(item), span).then_some(span);
            self.inspect(end, first, candidate);
            end = span.byte_range().end;
            first = false;
        });
        // boring:reason[51] Both gap markers must advance together through this sibling list only.
    }
}

impl<'ast> Visit<'ast> for IntentScan<'_> {
    fn visit_file(&mut self, file: &'ast syn::File) {
        self.inspect_items(&file.items, ORIGIN, &file.attrs);
        visit::visit_file(self, file);
    }

    fn visit_item_mod(&mut self, module: &'ast syn::ItemMod) {
        // Only inline modules have a body in the current file.
        // boring:reason[26] Syn represents the opening brace and enclosed items as one pair.
        if let Some((brace, items)) = &module.content {
            // Use the opening brace as the first possible trivia boundary.
            self.inspect_items(items, brace.span.open().byte_range().end, &module.attrs);
        }
        visit::visit_item_mod(self, module);
    }

    fn visit_item_fn(&mut self, function: &'ast syn::ItemFn) {
        self.visit_function(&function.attrs, |scan| visit::visit_item_fn(scan, function));
    }

    fn visit_impl_item_fn(&mut self, method: &'ast syn::ImplItemFn) {
        self.visit_function(&method.attrs, |scan| {
            // Traverse the method body after resetting its enclosing depth.
            visit::visit_impl_item_fn(scan, method)
        });
    }

    fn visit_trait_item_fn(&mut self, method: &'ast syn::TraitItemFn) {
        self.visit_function(&method.attrs, |scan| {
            // Only provided trait methods contain executable blocks.
            visit::visit_trait_item_fn(scan, method)
        });
    }

    fn visit_block(&mut self, block: &'ast Block) {
        // Ignore executable layout outside function and method bodies.
        let Some(outer) = self.depth else {
            // Nested declarations may still contain functions that need inspection.
            visit::visit_block(self, block);
            return;
        };
        let depth = outer + BODY_DEPTH;
        self.depth = Some(depth);
        inspect_statements(self, block, depth);
        visit::visit_block(self, block);
        self.depth = Some(outer);
    }
}

fn inspect_statements(scan: &mut IntentScan<'_>, block: &Block, depth: usize) {
    let boundaries = scan.boundaries;
    let brace = &block.brace_token;
    let opening = brace.span.open().byte_range().end;
    let inner = scan
        .function_inner_attrs_end
        .filter(|_| depth == BODY_DEPTH);
    let mut end = inner.unwrap_or(opening);
    let mut previous: Option<&Stmt> = None;
    let mut first_executable = true;
    block.stmts.iter().for_each(|statement| {
        // Only item statements can declare a local type.
        let item = match statement {
            // Borrow local declarations directly from the enclosing block.
            Stmt::Item(item) => Some(item),
            // Expressions and locals participate in layout boundaries.
            _ => None,
        };
        let executable = item.is_none();
        let layout = executable
            && ((first_executable && boundaries.brace && depth >= boundaries.brace_depth.get())
                || previous.is_some_and(|before| scan.layout_boundary(before, statement)));
        let span = statement.span();
        let selected = layout || scan.keyword_candidate(item, span);
        scan.inspect(
            end,
            previous.is_none() && inner.is_none(),
            selected.then_some(span),
        );
        first_executable &= !executable;
        previous = Some(statement);
        end = span.byte_range().end;
    });
    // boring:reason[51] Keep the preceding sibling, its end and first-executable flag only until this block finishes.
}

// boring:reason[50] Consume the syntax tokens to advance over qualifiers without cloning their token trees.
fn starts_with_keyword(tokens: TokenStream, keywords: &[String]) -> bool {
    let mut tokens = tokens.into_iter().peekable();
    // Only leading identifiers can be declaration qualifiers.
    while let Some(TokenTree::Ident(word)) = tokens.next() {
        // Raw names and ordinary identifiers cannot introduce a keyword boundary.
        let word = word.to_string();
        // boring:reason[25] Stop at the first configured reserved keyword before consuming another qualifier.
        if keywords.contains(&word) && syn::parse_str::<syn::Ident>(&word).is_err() {
            // The current token starts a configured declaration or statement.
            return true;
        }
        // boring:reason[25] Only extern may consume a following ABI string.
        if word == EXTERN {
            // Keep the next identifier for the following iteration.
            tokens.next_if(|token| matches!(token, TokenTree::Literal(_)));
        // boring:reason[25] A nonqualifier ends the prefix even when later tokens contain keywords.
        } else if !QUALIFIERS.contains(&word.as_str()) {
            // Stop before reaching a type or expression body.
            break;
        }
    }
    false
    // boring:reason[51] Lookahead across the declaration prefix must share the token cursor until the first nonqualifier.
}

fn has_docs(attrs: &[syn::Attribute]) -> bool {
    attrs.iter().any(|attr| {
        // Support both ordinary doc attributes and raw identifiers.
        let syn::Meta::NameValue(meta) = &attr.meta else {
            // Marker attributes cannot contain literal documentation.
            return false;
        };
        // A computed value cannot establish visible intent from the local source.
        let syn::Expr::Lit(syn::ExprLit {
            lit: syn::Lit::Str(text),
            ..
        }) = &meta.value
        else {
            // Only a string literal is directly inspectable.
            return false;
        };
        attr.path()
            .get_ident()
            .is_some_and(|name| name.unraw() == DOC)
            && has_intent_text(&text.value())
    })
}

fn comment_has_text(gap: &str, first: bool) -> bool {
    let mut own_line = first;
    let mut offset = ORIGIN;
    rustc_lexer::tokenize(gap).any(|token| {
        // Lexer lengths are bytes, including any Unicode comment content.
        let start = offset;
        offset += token.len;
        let text = &gap[start..offset];
        // An internal newline in a block comment cannot start an independent comment.
        match token.kind {
            // Whitespace outside comments establishes the next line boundary.
            TokenKind::Whitespace => {
                // Preserve the opening boundary while consuming leading indentation.
                own_line |= text.contains(LF);
                false
            }
            // Only complete comments can carry intent.
            TokenKind::LineComment | TokenKind::BlockComment { terminated: true } => {
                // Ignore comments trailing an earlier statement.
                let accepted = (first || own_line) && has_intent_text(text);
                own_line = false;
                accepted
            }
            // An unexpected token breaks the whitespace prefix.
            _ => {
                // Text in a literal or attribute is not a comment.
                own_line = false;
                false
            }
        }
    })
    // boring:reason[51] Byte position and line ownership advance together until the first explanatory comment.
}

fn trivia_has_blank_line(trivia: &str) -> bool {
    let mut offset = ORIGIN;
    rustc_lexer::tokenize(trivia).any(|token| {
        // Only whitespace tokens can contain a gap between syntactic statements.
        let start = offset;
        offset += token.len;
        matches!(token.kind, TokenKind::Whitespace) && has_blank_line(&trivia[start..offset])
    })
    // boring:reason[51] The lexer supplies relative lengths, so the cursor spans exactly one trivia scan.
}

#[cfg(test)]
mod test_support_for_check_intent_comments;

#[cfg(test)]
mod tests_for_check_intent_comments;

#[cfg(test)]
mod tests_for_comment_has_text;

#[cfg(test)]
mod tests_for_has_docs;

#[cfg(test)]
mod tests_for_indentation_at;

#[cfg(test)]
mod tests_for_starts_with_keyword;

#[cfg(test)]
mod tests_for_trivia_has_blank_line;

#[cfg(test)]
mod tests_for_inspect;

#[cfg(test)]
mod tests_for_layout_boundary;

#[cfg(test)]
mod tests_for_visit_function;

#[cfg(test)]
mod tests_for_keyword_candidate;

#[cfg(test)]
mod tests_for_inspect_items;

#[cfg(test)]
mod tests_for_visit_file;

#[cfg(test)]
mod tests_for_visit_item_mod;

#[cfg(test)]
mod tests_for_visit_item_fn;

#[cfg(test)]
mod tests_for_visit_impl_item_fn;

#[cfg(test)]
mod tests_for_visit_trait_item_fn;

#[cfg(test)]
mod tests_for_visit_block;

#[cfg(test)]
mod tests_for_inspect_statements;
