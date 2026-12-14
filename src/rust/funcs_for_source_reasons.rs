use std::path::Path;

use syn::spanned::Spanned;
use syn::visit::{self, Visit};
use syn::{Expr, Type};

use crate::Diagnostic;
use crate::general::funcs_for_source_reasons::{
    LOOP_BRANCH, MATERIALIZATION, SourceReview, TUPLE, apply_reasons, finding,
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
    let mut offset = 0;
    let mut line = 1;
    let comments = rustc_lexer::tokenize(source).filter_map(|token| {
        let start = offset;
        let start_line = line;
        offset += token.len;
        let text = &source[start..offset];
        line += text.bytes().filter(|&b| b == b'\n').count();
        matches!(token.kind, rustc_lexer::TokenKind::LineComment).then_some((start_line, text))
    });
    apply_reasons(source, comments, &mut scan.findings);
    Ok(scan.findings)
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
    fn visit_expr(&mut self, expr: &'ast Expr) {
        match self.mode {
            SourceReview::Tuples => {
                if matches!(expr, Expr::Tuple(node) if !node.elems.is_empty()) {
                    self.report(expr, TUPLE);
                }
            }
            SourceReview::Loops => {
                if self.in_loop && matches!(expr, Expr::If(_) | Expr::Match(_)) {
                    self.report(expr, LOOP_BRANCH);
                }
                let materializes = match expr {
                    Expr::MethodCall(node) => matches!(
                        node.method.to_string().as_str(),
                        "collect" | "to_vec" | "partition" | "unzip"
                    ),
                    Expr::Macro(node) => node
                        .mac
                        .path
                        .segments
                        .last()
                        .is_some_and(|s| s.ident == "vec"),
                    Expr::Call(node) => matches!(node.func.as_ref(), Expr::Path(path) if {
                        let mut parts = path.path.segments.iter().rev();
                        parts.next().is_some_and(|part| matches!(part.ident.to_string().as_str(), "new" | "with_capacity" | "from" | "from_iter" | "default"))
                            && parts.next().is_some_and(|part| matches!(part.ident.to_string().as_str(),
                                "Vec" | "VecDeque" | "HashSet" | "HashMap" | "BTreeSet" | "BTreeMap" | "AHashSet" | "AHashMap" | "BinaryHeap" | "LinkedList"))
                    }),
                    _ => false,
                };
                if materializes {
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
