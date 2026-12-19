use std::path::Path;

use syn::ext::IdentExt;
use syn::spanned::Spanned;
use syn::visit::{self, Visit};
use syn::{Expr, Type};

use crate::Diagnostic;
use crate::general::funcs_for_source_reasons::{
    BORROW_PARAMETER, LOOP_BRANCH, MATERIALIZATION, SourceReview, TUPLE, apply_reasons, finding,
};

pub fn review_source<'a>(
    path: &'a Path,
    source: &str,
    mode: SourceReview,
) -> syn::Result<Vec<Diagnostic<'a>>> {
    let parsed = syn::parse_file(source)?;
    let mut scan = Scan {
        path,
        mode,
        in_loop: false,
        findings: Vec::new(),
    };
    scan.visit_file(&parsed);
    // Match syn's treatment of the file header when checking comment indentation.
    let source = source.strip_prefix('\u{feff}').unwrap_or(source);
    apply_reasons(source, line_comments(source), &mut scan.findings);
    Ok(scan.findings)
}

pub fn line_comments(source: &str) -> impl Iterator<Item = (usize, &str)> {
    let mut offset = 0;
    let mut line = 1;
    rustc_lexer::tokenize(source).filter_map(move |token| {
        let start = offset;
        let start_line = line;
        offset += token.len;
        let text = &source[start..offset];
        line += text.bytes().filter(|&b| b == b'\n').count();
        // The lexer keeps the CR in a line comment, while str::lines drops it.
        matches!(token.kind, rustc_lexer::TokenKind::LineComment)
            .then(|| (start_line, text.strip_suffix('\r').unwrap_or(text)))
    })
}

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

    fn with_loop(&mut self, active: bool, visit: impl FnOnce(&mut Self)) {
        let outer = std::mem::replace(&mut self.in_loop, active);
        visit(self);
        self.in_loop = outer;
    }
}

impl<'ast> Visit<'ast> for Scan<'_> {
    fn visit_signature(&mut self, signature: &'ast syn::Signature) {
        if self.mode == SourceReview::BorrowParameters {
            for input in &signature.inputs {
                let ty = match input {
                    syn::FnArg::Receiver(receiver) => &receiver.ty,
                    syn::FnArg::Typed(argument) => &argument.ty,
                };
                if takes_ownership(ty) {
                    self.report(input, BORROW_PARAMETER);
                }
            }
        }
        visit::visit_signature(self, signature);
    }

    fn visit_item_impl(&mut self, item: &'ast syn::ItemImpl) {
        if self.mode != SourceReview::BorrowParameters || item.trait_.is_none() {
            visit::visit_item_impl(self, item);
            return;
        }
        // The trait owns the method signature. Functions inside its body own theirs.
        for member in &item.items {
            match member {
                syn::ImplItem::Fn(method) => self.visit_block(&method.block),
                _ => self.visit_impl_item(member),
            }
        }
    }

    fn visit_local(&mut self, local: &'ast syn::Local) {
        if self.mode == SourceReview::Loops
            && self.in_loop
            && local
                .init
                .as_ref()
                .is_some_and(|init| init.diverge.is_some())
        {
            self.report(local, LOOP_BRANCH);
        }
        visit::visit_local(self, local);
    }

    fn visit_stmt_macro(&mut self, stmt: &'ast syn::StmtMacro) {
        if self.mode == SourceReview::Loops && vec_macro(&stmt.mac) {
            self.report(stmt, MATERIALIZATION);
        }
        visit::visit_stmt_macro(self, stmt);
    }

    fn visit_expr(&mut self, expr: &'ast Expr) {
        match self.mode {
            SourceReview::BorrowParameters => {}
            SourceReview::Tuples => {
                if matches!(expr, Expr::Tuple(node) if !node.elems.is_empty()) {
                    self.report(expr, TUPLE);
                }
            }
            SourceReview::Loops => {
                if self.in_loop && matches!(expr, Expr::If(_) | Expr::Match(_)) {
                    self.report(expr, LOOP_BRANCH);
                }
                if is_materialization_candidate(expr) {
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
        if self.mode == SourceReview::Tuples
            && matches!(node, Type::Tuple(tuple) if !tuple.elems.is_empty())
        {
            self.report(node, TUPLE);
        }
        visit::visit_type(self, node);
    }

    fn visit_pat(&mut self, node: &'ast syn::Pat) {
        if self.mode == SourceReview::Tuples
            && matches!(node, syn::Pat::Tuple(tuple) if !tuple.elems.is_empty())
        {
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

fn vec_macro(mac: &syn::Macro) -> bool {
    standard_path_or_unqualified(&mac.path, 1)
        && mac
            .path
            .segments
            .last()
            .is_some_and(|s| s.ident.unraw() == "vec")
}

fn is_materialization_candidate(expr: &Expr) -> bool {
    match expr {
        Expr::MethodCall(node) => matches!(
            node.method.unraw().to_string().as_str(),
            "collect" | "to_vec" | "partition" | "unzip"
        ),
        Expr::Macro(node) => vec_macro(&node.mac),
        Expr::Call(node) => {
            let mut callee = node.func.as_ref();
            while let Expr::Paren(inner) = callee {
                callee = &inner.expr;
            }
            matches!(callee, Expr::Path(path) if materializing_call(path))
        }
        _ => false,
    }
}

fn materializing_call(function: &syn::ExprPath) -> bool {
    let path = &function.path;
    let mut parts = path.segments.iter().rev();
    let Some(method) = parts.next() else {
        return false;
    };
    let method = method.ident.unraw().to_string();
    let owner = parts.next();
    if owner.is_some_and(|part| part.ident.unraw() == "Iterator")
        && standard_path_or_unqualified(path, 2)
    {
        return matches!(method.as_str(), "collect" | "partition" | "unzip");
    }
    if function.qself.is_none()
        && owner.is_some_and(|part| part.ident.unraw() == "FromIterator")
        && standard_path_or_unqualified(path, 2)
        && method == "from_iter"
    {
        return true;
    }
    let container = if let Some(qualified) = &function.qself {
        if qualified.position > 0 && !standard_path_or_unqualified(path, 2) {
            return false;
        }
        match super::funcs_for_named_results::unparenthesized(&qualified.ty) {
            Type::Slice(_) => return method == "to_vec",
            Type::Path(ty) if standard_path_or_unqualified(&ty.path, 1) => ty.path.segments.last(),
            _ => None,
        }
    } else {
        owner.filter(|_| standard_path_or_unqualified(path, 2))
    };
    container
        .is_some_and(|part| STANDARD_CONTAINERS.contains(&part.ident.unraw().to_string().as_str()))
        && matches!(
            method.as_str(),
            "new"
                | "with_capacity"
                | "with_hasher"
                | "with_capacity_and_hasher"
                | "from"
                | "from_iter"
                | "default"
        )
}

// An unqualified standard spelling is review evidence. Explicit qualified
// paths must start with a standard-library namespace.
fn standard_path_or_unqualified(path: &syn::Path, unqualified_segments: usize) -> bool {
    path.segments.len() == unqualified_segments
        || path.segments.first().is_some_and(|segment| {
            matches!(
                segment.ident.unraw().to_string().as_str(),
                "std" | "alloc" | "core"
            )
        })
}

fn takes_ownership(ty: &Type) -> bool {
    match ty {
        Type::Reference(_) | Type::Ptr(_) | Type::BareFn(_) | Type::Never(_) => false,
        Type::Tuple(tuple) => tuple.elems.iter().any(takes_ownership),
        Type::Paren(paren) => takes_ownership(&paren.elem),
        Type::Group(group) => takes_ownership(&group.elem),
        Type::Path(path) if path.qself.is_none() => {
            let mut parts = path.path.segments.iter();
            let name = match (parts.next(), parts.next(), parts.next(), parts.next()) {
                (Some(name), None, None, None) => name,
                (Some(root), Some(module), Some(name), None)
                    if (root.ident.unraw() == "std" || root.ident.unraw() == "core")
                        && module.ident.unraw() == "primitive" =>
                {
                    name
                }
                _ => return true,
            };
            !matches!(
                name.ident.unraw().to_string().as_str(),
                "bool"
                    | "char"
                    | "u8"
                    | "u16"
                    | "u32"
                    | "u64"
                    | "u128"
                    | "usize"
                    | "i8"
                    | "i16"
                    | "i32"
                    | "i64"
                    | "i128"
                    | "isize"
                    | "f32"
                    | "f64"
            )
        }
        _ => true,
    }
}
