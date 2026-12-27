//! theme: source_reasons
//! Track Rust loop context and numbered comments while reviewing allocations, tuples and owned parameters.

use std::path::Path;

use syn::ext::IdentExt;
use syn::spanned::Spanned;
use syn::visit::{self, Visit};
use syn::{Expr, Type};

use super::line_comments;
use crate::Diagnostic;
use crate::general::funcs_for_source_reasons::{
    BORROW_PARAMETER, LOOP_BRANCH, MATERIALIZATION, SourceReview, TUPLE, apply_reasons, finding,
};

const BOM: char = '\u{feff}';
pub fn review_source<'a>(
    path: &'a Path,
    source: &str,
    // boring:reason[50] SourceReview is a Copy selector stored directly in the visitor.
    mode: SourceReview,
) -> syn::Result<Vec<Diagnostic<'a>>> {
    let parsed = syn::parse_file(source)?;
    let mut scan = Scan {
        path,
        mode,
        in_loop: false,
        // boring:reason[24] Retain one record per candidate until the line index removes individually explained sites.
        findings: Vec::new(),
    };
    scan.visit_file(&parsed);
    // Match syn's treatment of the file header when checking comment indentation.
    let source = source.strip_prefix(BOM).unwrap_or(source);
    apply_reasons(
        source,
        line_comments(source).map(|token| token.0),
        &mut scan.findings,
    );
    Ok(scan.findings)
    // boring:reason[51] Only a complete traversal gives the local reason pass every candidate to filter.
}

// Keep the selected visitor and lexical loop state local to this parse.
struct Scan<'a> {
    path: &'a Path,
    mode: SourceReview,
    in_loop: bool,
    findings: Vec<Diagnostic<'a>>,
}

impl Scan<'_> {
    fn report(&mut self, node: &impl Spanned, rule: &'static str) {
        self.findings
            .push(finding(self.path, node.span().start().line, rule));
    }

    // boring:reason[50] Invoking the traversal consumes the FnOnce callback exactly once.
    fn with_loop(&mut self, active: bool, visit: impl FnOnce(&mut Self)) {
        let outer = std::mem::replace(&mut self.in_loop, active);
        visit(self);
        self.in_loop = outer;
    }
}

impl<'ast> Visit<'ast> for Scan<'_> {
    fn visit_signature(&mut self, signature: &'ast syn::Signature) {
        // Source ownership obligations arise on declared parameters only.
        if self.mode == SourceReview::BorrowParameters {
            // Include an explicit self receiver alongside ordinary inputs.
            for input in &signature.inputs {
                // boring:reason[25] Receiver and named argument nodes store their declared type separately.
                let ty = match input {
                    // Explicit self types may own the receiver.
                    syn::FnArg::Receiver(receiver) => &receiver.ty,
                    // Ordinary parameters use the type after the colon.
                    syn::FnArg::Typed(argument) => &argument.ty,
                };
                // boring:reason[25] One borrowed argument does not settle ownership for its neighbors.
                if takes_ownership(ty) {
                    // Attach the explanation to the individual parameter line.
                    self.report(input, BORROW_PARAMETER);
                }
            }
        }
        visit::visit_signature(self, signature);
    }

    fn visit_item_impl(&mut self, item: &'ast syn::ItemImpl) {
        // Inherent methods own their signatures. Other review modes need the complete impl.
        if self.mode != SourceReview::BorrowParameters || item.trait_.is_none() {
            // Delegate to syn to preserve nested expressions and types.
            visit::visit_item_impl(self, item);
            return;
        }
        // The trait owns the method signature. Functions inside its body own theirs.
        for member in &item.items {
            // boring:reason[25] Omit only signatures already defined by a trait.
            match member {
                // Local functions in the implementation body remain independently reviewable.
                syn::ImplItem::Fn(method) => self.visit_block(&method.block),
                // Associated constants and types can still contain nested declarations.
                _ => self.visit_impl_item(member),
            }
        }
    }

    fn visit_local(&mut self, local: &'ast syn::Local) {
        // A divergent let-else initializer adds a branch even without an if expression.
        if self.mode == SourceReview::Loops
            && self.in_loop
            && local
                .init
                .as_ref()
                .is_some_and(|init| init.diverge.is_some())
        {
            // Anchor the finding on let, where a standalone reason can precede it.
            self.report(local, LOOP_BRANCH);
        }
        visit::visit_local(self, local);
    }

    fn visit_stmt_macro(&mut self, stmt: &'ast syn::StmtMacro) {
        // A semicolon can make vec! a statement macro instead of an expression.
        if self.mode == SourceReview::Loops && vec_macro(&stmt.mac) {
            // Count this statement once without expanding arbitrary macros.
            self.report(stmt, MATERIALIZATION);
        }
        visit::visit_stmt_macro(self, stmt);
    }

    fn visit_expr(&mut self, expr: &'ast Expr) {
        // Dispatch each expression only to the requested family of checks.
        match self.mode {
            // Parameter checks belong to visit_signature.
            SourceReview::BorrowParameters => {}
            // Distinguish anonymous values from the unit expression.
            SourceReview::Tuples => {
                // A trailing comma creates a one-element tuple which still lacks field names.
                if matches!(expr, Expr::Tuple(node) if !node.elems.is_empty()) {
                    // Keep independent findings for nested tuples.
                    self.report(expr, TUPLE);
                }
            }
            // Loop branches and collection construction share one traversal.
            SourceReview::Loops => {
                // Conditions count only inside the loop body, not its initial iterator.
                if self.in_loop && matches!(expr, Expr::If(_) | Expr::Match(_)) {
                    // Record the decision rather than each branch arm.
                    self.report(expr, LOOP_BRANCH);
                }
                // Materialization also matters outside loops.
                if is_materialization_candidate(expr) {
                    // The caller must explain the allocation at the expression site.
                    self.report(expr, MATERIALIZATION);
                }
            }
        }
        visit::visit_expr(self, expr);
    }

    fn visit_expr_for_loop(&mut self, node: &'ast syn::ExprForLoop) {
        self.visit_pat(&node.pat);
        self.visit_expr(&node.expr);
        self.with_loop(true, |scan| scan.visit_block(&node.body));
    }

    fn visit_expr_while(&mut self, node: &'ast syn::ExprWhile) {
        self.visit_expr(&node.cond);
        self.with_loop(true, |scan| scan.visit_block(&node.body));
    }

    fn visit_expr_loop(&mut self, node: &'ast syn::ExprLoop) {
        self.with_loop(true, |scan| scan.visit_block(&node.body));
    }

    fn visit_expr_closure(&mut self, node: &'ast syn::ExprClosure) {
        self.with_loop(false, |scan| visit::visit_expr_closure(scan, node));
    }

    fn visit_item(&mut self, node: &'ast syn::Item) {
        self.with_loop(false, |scan| visit::visit_item(scan, node));
    }

    fn visit_type(&mut self, node: &'ast Type) {
        // A nonempty tuple type embeds anonymous fields even without a tuple value.
        if self.mode == SourceReview::Tuples
            && matches!(node, Type::Tuple(tuple) if !tuple.elems.is_empty())
        {
            // Keep the type location separate from any initializer.
            self.report(node, TUPLE);
        }
        visit::visit_type(self, node);
    }

    fn visit_pat(&mut self, node: &'ast syn::Pat) {
        // Tuple destructuring also relies on positional field order.
        if self.mode == SourceReview::Tuples
            && matches!(node, syn::Pat::Tuple(tuple) if !tuple.elems.is_empty())
        {
            // Anchor the obligation on the binding pattern.
            self.report(node, TUPLE);
        }
        visit::visit_pat(self, node);
    }
}

const STANDARD_CONTAINERS: &[&str] = &[
    "Vec",
    "VecDeque",
    "HashSet",
    "HashMap",
    "BTreeSet",
    "BTreeMap",
    "BinaryHeap",
    "LinkedList",
];

const ONE_SEGMENT: usize = 1;
const ASSOCIATED: usize = 2;
const FULL_PRIMITIVE: usize = 3;
const NO_TRAIT: usize = 0;
const VEC_MACRO: &str = "vec";
const ITERATOR: &str = "Iterator";
const FROM_ITERATOR: &str = "FromIterator";
const FROM_ITER: &str = "from_iter";
const TO_VEC: &str = "to_vec";
const PRIMITIVE: &str = "primitive";
const STD: &str = "std";
const CORE: &str = "core";
const ALLOC: &str = "alloc";
const TERMINALS: &[&str] = &["collect", "partition", "unzip"];
const CONSTRUCTORS: &[&str] = &[
    "new",
    "with_capacity",
    "with_hasher",
    "with_capacity_and_hasher",
    "from",
    FROM_ITER,
    "default",
];
const SCALARS: &[&str] = &[
    "bool", "char", "u8", "u16", "u32", "u64", "u128", "usize", "i8", "i16", "i32", "i64", "i128",
    "isize", "f32", "f64",
];

fn vec_macro(mac: &syn::Macro) -> bool {
    let path = &mac.path;
    standard_path_or_unqualified(path, ONE_SEGMENT)
        && path
            .segments
            .last()
            .is_some_and(|s| s.ident.unraw() == VEC_MACRO)
}

fn is_materialization_candidate(expr: &Expr) -> bool {
    // Only known collection operations are candidates. Arbitrary helper bodies are opaque.
    match expr {
        // Receiver types are unavailable in a syntax-only pass.
        Expr::MethodCall(node) => {
            // Raw identifiers have the same method name after normalization.
            let name = node.method.unraw().to_string();
            name == TO_VEC || TERMINALS.contains(&name.as_str())
        }
        // Both vec literal forms allocate through the same macro.
        Expr::Macro(node) => vec_macro(&node.mac),
        // A parenthesized constructor is still a direct call.
        Expr::Call(node) => {
            // Parentheses may legally nest around the callee.
            let mut callee = node.func.as_ref();
            // Preserve function identity through grouping parentheses.
            while let Expr::Paren(inner) = callee {
                // Stop at the first operation that could change the target.
                callee = &inner.expr;
            }
            matches!(callee,Expr::Path(path) if materializing_call(path))
            // boring:reason[51] The final unwrapped callee is consumed immediately by the path check.
        }
        // References to constructors alone do not materialize a value.
        _ => false,
    }
}

fn materializing_call(function: &syn::ExprPath) -> bool {
    let path = &function.path;
    let mut parts = path.segments.iter().rev();
    // An empty path cannot identify a callable.
    let Some(method) = parts.next() else {
        // Do not assume syn nodes always originate from a successful parser.
        return false;
    };
    let method = method.ident.unraw().to_string();
    let owner = parts.next();
    // A trait terminal can be called without method syntax.
    if owner.is_some_and(|part| part.ident.unraw() == ITERATOR)
        && standard_path_or_unqualified(path, ASSOCIATED)
    {
        // Iterator adapters remain lazy until a recognized terminal.
        return TERMINALS.contains(&method.as_str());
    }
    // In an unqualified FromIterator call the result type can be inferred.
    if function.qself.is_none()
        && owner.is_some_and(|part| part.ident.unraw() == FROM_ITERATOR)
        && standard_path_or_unqualified(path, ASSOCIATED)
        && method == FROM_ITER
    {
        // This trait method consumes a complete input stream.
        return true;
    }
    // A qualified call stores the concrete owner separately from its trait.
    let container = if let Some(qualified) = &function.qself {
        // Explicitly qualified third-party traits may define unrelated methods.
        if qualified.position > NO_TRAIT && !standard_path_or_unqualified(path, ASSOCIATED) {
            // An unrelated namespace is insufficient evidence.
            return false;
        }
        // Slice conversion and named containers have different construction APIs.
        match super::funcs_for_named_results::unparenthesized(&qualified.ty) {
            // A slice has a direct owned conversion.
            Type::Slice(_) => return method == TO_VEC,
            // The final path segment identifies the container after namespace validation.
            Type::Path(ty) => {
                // Reject custom::Vec even if its method spelling matches.
                let target = &ty.path;
                target
                    .segments
                    .last()
                    .filter(|_| standard_path_or_unqualified(target, ONE_SEGMENT))
            }
            // A more complex type needs semantic resolution.
            _ => None,
        }
    } else {
        // The ordinary path stores the owner immediately before the method name.
        owner.filter(|_| standard_path_or_unqualified(path, ASSOCIATED))
    };
    CONSTRUCTORS.contains(&method.as_str())
        && container.is_some_and(|part| {
            // The owner must be in the documented standard collection set.
            STANDARD_CONTAINERS.contains(&part.ident.unraw().to_string().as_str())
        })
    // boring:reason[51] Method and owner must come from adjacent segments of the same reverse iterator.
}

fn standard_path_or_unqualified(path: &syn::Path, unqualified_segments: usize) -> bool {
    path.segments.len() == unqualified_segments
        || path.segments.first().is_some_and(|segment| {
            // Explicitly qualified names require a standard library root.
            matches!(
                segment.ident.unraw().to_string().as_str(),
                STD | ALLOC | CORE
            )
        })
}

fn takes_ownership(ty: &Type) -> bool {
    // Only syntax that establishes a borrowed or trivially copied value can bypass review.
    match ty {
        // Passing these forms does not transfer ownership of a referent.
        Type::Reference(_) | Type::Ptr(_) | Type::BareFn(_) | Type::Never(_) => false,
        // Unit and all-Copy tuples need no ownership explanation.
        Type::Tuple(tuple) => tuple.elems.iter().any(takes_ownership),
        // Explicit parentheses do not alter ownership.
        Type::Paren(paren) => takes_ownership(&paren.elem),
        // Macro-generated groups retain the enclosed type.
        Type::Group(group) => takes_ownership(&group.elem),
        // Primitive names may be bare or explicitly rooted in std or core.
        Type::Path(ty) => {
            // An associated type called u32 need not be a scalar.
            if ty.qself.is_some() {
                // Without type resolution its Copy implementation is unknown.
                return true;
            }
            let path = &ty.path;
            let parts = &path.segments;
            let primitive = parts.len() == ONE_SEGMENT
                || parts.len() == FULL_PRIMITIVE
                    && parts.first().is_some_and(|p| {
                        // Primitive modules outside the standard roots may define arbitrary types.
                        matches!(p.ident.unraw().to_string().as_str(), STD | CORE)
                    })
                    && parts
                        .iter()
                        .nth(ONE_SEGMENT)
                        .is_some_and(|p| p.ident.unraw() == PRIMITIVE);
            !primitive
                || !parts
                    .last()
                    .is_some_and(|name| SCALARS.contains(&name.ident.unraw().to_string().as_str()))
        }
        // Unresolved user-defined types require explicit review.
        _ => true,
    }
}

#[cfg(test)]
mod test_support_for_review_source;

#[cfg(test)]
mod tests_for_is_materialization_candidate;

#[cfg(test)]
mod tests_for_materializing_call;

#[cfg(test)]
mod tests_for_report;

#[cfg(test)]
mod tests_for_review_source;

#[cfg(test)]
mod tests_for_standard_path_or_unqualified;

#[cfg(test)]
mod tests_for_takes_ownership;

#[cfg(test)]
mod tests_for_vec_macro;

#[cfg(test)]
mod tests_for_visit_expr;

#[cfg(test)]
mod tests_for_visit_expr_closure;

#[cfg(test)]
mod tests_for_visit_expr_for_loop;

#[cfg(test)]
mod tests_for_visit_expr_loop;

#[cfg(test)]
mod tests_for_visit_expr_while;

#[cfg(test)]
mod tests_for_visit_item;

#[cfg(test)]
mod tests_for_visit_item_impl;

#[cfg(test)]
mod tests_for_visit_local;

#[cfg(test)]
mod tests_for_visit_pat;

#[cfg(test)]
mod tests_for_visit_signature;

#[cfg(test)]
mod tests_for_visit_stmt_macro;

#[cfg(test)]
mod tests_for_visit_type;

#[cfg(test)]
mod tests_for_with_loop;
