use std::borrow::Cow;
use std::collections::BTreeMap;
use std::path::Path;

use rustpython_ast::Visitor;
use rustpython_parser::ast::{self, Constant, Expr, Ranged, Stmt};
use rustpython_parser::{Parse, ParseError};

use crate::Diagnostic;
use crate::general::funcs_for_literals::literal_diagnostic;

const ENUM_BASES: &[&str] = &["Enum", "IntEnum", "StrEnum", "Flag", "IntFlag"];

pub fn review_literals<'a>(
    path: &'a Path,
    source: &str,
) -> Result<Vec<Diagnostic<'a>>, ParseError> {
    let source = source.strip_prefix('\u{feff}').unwrap_or(source);
    let source = if source.contains('\r') {
        Cow::Owned(source.replace("\r\n", "\n").replace('\r', "\n"))
    } else {
        Cow::Borrowed(source)
    };
    let suite = ast::Suite::parse(&source, "<python source>")?;
    let mut scan = Scan {
        path,
        lines: std::iter::once(0)
            .chain(source.match_indices('\n').map(|(offset, _)| offset + 1))
            .collect(),
        constants_allowed: false,
        bindings: BTreeMap::new(),
        class_parent: None,
        findings: Vec::new(),
    };
    scan.visit_body(suite, true, false);
    scan.findings.sort_by_key(|finding| finding.line);
    Ok(scan.findings)
}

struct Scan<'a> {
    path: &'a Path,
    lines: Vec<usize>,
    constants_allowed: bool,
    bindings: BTreeMap<String, Binding>,
    class_parent: Option<BTreeMap<String, Binding>>,
    findings: Vec<Diagnostic<'a>>,
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum Binding {
    EnumModule,
    EnumBase,
    TypingModule,
    Final,
}

impl Scan<'_> {
    fn report(&mut self, kind: &str, offset: usize) {
        let line = self.lines.partition_point(|&start| start <= offset);
        self.findings.push(literal_diagnostic(
            self.path,
            "PYTHON_MAGIC_LITERAL",
            line,
            kind,
        ));
    }

    fn visit_body(&mut self, body: Vec<Stmt>, constants_allowed: bool, enum_members: bool) {
        let outer = std::mem::replace(&mut self.constants_allowed, constants_allowed);
        let mut statements = body.into_iter().peekable();
        if statements.peek().is_some_and(|stmt| {
            matches!(stmt, Stmt::Expr(node) if matches!(node.value.as_ref(),
                Expr::Constant(lit) if matches!(lit.value, Constant::Str(_))))
        }) {
            statements.next();
        }
        for statement in statements {
            let named_member = match &statement {
                Stmt::Assign(assign) => assign.targets.iter().all(is_simple_name),
                Stmt::AnnAssign(assign) => is_simple_name(&assign.target),
                _ => false,
            };
            if !(enum_members && named_member) {
                self.visit_stmt(statement);
            }
        }
        self.constants_allowed = outer;
    }

    fn member(&self, expr: &Expr, module: Binding, member: Binding, names: &[&str]) -> bool {
        match expr {
            Expr::Name(name) => self.bindings.get(name.id.as_str()) == Some(&member),
            Expr::Attribute(attr) => {
                names.contains(&attr.attr.as_str())
                    && matches!(attr.value.as_ref(), Expr::Name(name) if self.bindings.get(name.id.as_str()) == Some(&module))
            }
            _ => false,
        }
    }

    fn is_final(&self, annotation: &Expr) -> bool {
        let name = match annotation {
            Expr::Subscript(node) => node.value.as_ref(),
            expr => expr,
        };
        self.member(name, Binding::TypingModule, Binding::Final, &["Final"])
    }

    fn bind(&mut self, name: &str, binding: Option<Binding>) {
        if let Some(binding) = binding {
            self.bindings.insert(name.into(), binding);
        } else {
            self.bindings.remove(name);
        }
    }

    fn function_body(&mut self, args: ast::Arguments, decorators: Vec<Expr>, body: Vec<Stmt>) {
        let parameters: Vec<_> = args
            .posonlyargs
            .iter()
            .chain(&args.args)
            .chain(&args.kwonlyargs)
            .map(|arg| arg.def.arg.to_string())
            .chain(
                args.vararg
                    .iter()
                    .chain(&args.kwarg)
                    .map(|arg| arg.arg.to_string()),
            )
            .collect();
        self.visit_arguments(args);
        for decorator in decorators {
            self.visit_expr(decorator);
        }
        // Defaults and decorators run in the defining scope; the function body
        // resolves unqualified names past the class namespace.
        let class_parent = self.class_parent.take();
        let outer = self.bindings.clone();
        if let Some(parent) = &class_parent {
            self.bindings.clone_from(parent);
        }
        for parameter in parameters {
            self.bind(&parameter, None);
        }
        self.visit_body(body, false, false);
        self.bindings = outer;
        self.class_parent = class_parent;
    }

    fn scoped_expression(&mut self, scan: impl FnOnce(&mut Self)) {
        let bindings = self.bindings.clone();
        scan(self);
        self.bindings = bindings;
    }
}

impl Visitor for Scan<'_> {
    fn visit_stmt_import(&mut self, node: ast::StmtImport) {
        for alias in node.names {
            let binding = match alias.name.as_str() {
                "enum" => Some(Binding::EnumModule),
                "typing" | "typing_extensions" => Some(Binding::TypingModule),
                _ => None,
            };
            let name = alias.asname.as_ref().map_or_else(
                || alias.name.as_str().split('.').next().unwrap_or(""),
                |name| name.as_str(),
            );
            self.bind(name, binding);
        }
    }

    fn visit_stmt_import_from(&mut self, node: ast::StmtImportFrom) {
        let module = node
            .module
            .filter(|_| node.level.is_none_or(|level| level.to_u32() == 0));
        for alias in node.names {
            if alias.name.as_str() == "*" {
                self.bindings.clear();
                continue;
            }
            let binding = match module.as_ref().map(|module| module.as_str()) {
                Some("enum") if ENUM_BASES.contains(&alias.name.as_str()) => {
                    Some(Binding::EnumBase)
                }
                Some("typing" | "typing_extensions") if alias.name.as_str() == "Final" => {
                    Some(Binding::Final)
                }
                _ => None,
            };
            self.bind(
                alias.asname.as_ref().unwrap_or(&alias.name).as_str(),
                binding,
            );
        }
    }

    fn visit_stmt_function_def(&mut self, node: ast::StmtFunctionDef) {
        self.function_body(*node.args, node.decorator_list, node.body);
        self.bind(node.name.as_str(), None);
    }

    fn visit_stmt_async_function_def(&mut self, node: ast::StmtAsyncFunctionDef) {
        self.function_body(*node.args, node.decorator_list, node.body);
        self.bind(node.name.as_str(), None);
    }

    fn visit_stmt_class_def(&mut self, node: ast::StmtClassDef) {
        let is_enum = node
            .bases
            .iter()
            .any(|base| self.member(base, Binding::EnumModule, Binding::EnumBase, ENUM_BASES));
        for base in node.bases.into_iter().chain(node.decorator_list) {
            self.visit_expr(base);
        }
        for keyword in node.keywords {
            self.visit_keyword(keyword);
        }
        let outer = self.bindings.clone();
        let class_parent = self.class_parent.take();
        if let Some(parent) = &class_parent {
            self.bindings.clone_from(parent);
        }
        self.class_parent = Some(self.bindings.clone());
        self.visit_body(node.body, true, is_enum);
        self.class_parent = class_parent;
        self.bindings = outer;
        self.bind(node.name.as_str(), None);
    }

    fn visit_stmt_assign(&mut self, node: ast::StmtAssign) {
        if !(self.constants_allowed && node.targets.iter().all(is_named_constant)) {
            self.visit_expr(*node.value);
        }
        for target in node.targets {
            self.visit_expr(target);
        }
    }

    fn visit_stmt_ann_assign(&mut self, node: ast::StmtAnnAssign) {
        let named = is_simple_name(&node.target)
            && (self.is_final(&node.annotation)
                || (self.constants_allowed && is_named_constant(&node.target)));
        if node.value.is_some() {
            self.visit_expr(*node.target);
        }
        if let Some(value) = node.value
            && !named
        {
            self.visit_expr(*value);
        }
    }

    fn visit_expr_name(&mut self, node: ast::ExprName) {
        if matches!(node.ctx, ast::ExprContext::Store | ast::ExprContext::Del) {
            self.bind(node.id.as_str(), None);
        }
    }

    fn visit_stmt_type_alias(&mut self, _: ast::StmtTypeAlias) {}

    fn visit_arguments(&mut self, node: ast::Arguments) {
        for value in node
            .posonlyargs
            .into_iter()
            .chain(node.args)
            .chain(node.kwonlyargs)
            .filter_map(|arg| arg.default)
        {
            self.visit_expr(*value);
        }
    }

    fn visit_keyword(&mut self, node: ast::Keyword) {
        self.visit_expr(node.value);
    }

    fn visit_withitem(&mut self, node: ast::WithItem) {
        self.visit_expr(node.context_expr);
        if let Some(target) = node.optional_vars {
            self.visit_expr(*target);
        }
    }

    fn visit_expr_list_comp(&mut self, node: ast::ExprListComp) {
        self.scoped_expression(|scan| scan.generic_visit_expr_list_comp(node));
    }

    fn visit_expr_set_comp(&mut self, node: ast::ExprSetComp) {
        self.scoped_expression(|scan| scan.generic_visit_expr_set_comp(node));
    }

    fn visit_expr_dict_comp(&mut self, node: ast::ExprDictComp) {
        self.scoped_expression(|scan| scan.generic_visit_expr_dict_comp(node));
    }

    fn visit_expr_generator_exp(&mut self, node: ast::ExprGeneratorExp) {
        self.scoped_expression(|scan| scan.generic_visit_expr_generator_exp(node));
    }

    fn visit_expr_lambda(&mut self, node: ast::ExprLambda) {
        self.visit_arguments(*node.args);
        self.scoped_expression(|scan| scan.visit_expr(*node.body));
    }

    fn visit_comprehension(&mut self, node: ast::Comprehension) {
        self.visit_expr(node.iter);
        self.visit_expr(node.target);
        for condition in node.ifs {
            self.visit_expr(condition);
        }
    }

    fn visit_excepthandler_except_handler(&mut self, node: ast::ExceptHandlerExceptHandler) {
        if let Some(ty) = node.type_ {
            self.visit_expr(*ty);
        }
        if let Some(name) = node.name {
            self.bind(name.as_str(), None);
        }
        for statement in node.body {
            self.visit_stmt(statement);
        }
    }

    fn visit_pattern_match_as(&mut self, node: ast::PatternMatchAs) {
        if let Some(name) = &node.name {
            self.bind(name.as_str(), None);
        }
        self.generic_visit_pattern_match_as(node);
    }

    fn visit_pattern_match_star(&mut self, node: ast::PatternMatchStar) {
        if let Some(name) = node.name {
            self.bind(name.as_str(), None);
        }
    }

    fn visit_pattern_match_mapping(&mut self, node: ast::PatternMatchMapping) {
        if let Some(name) = &node.rest {
            self.bind(name.as_str(), None);
        }
        self.generic_visit_pattern_match_mapping(node);
    }

    fn visit_match_case(&mut self, node: ast::MatchCase) {
        self.visit_pattern(node.pattern);
        if let Some(guard) = node.guard {
            self.visit_expr(*guard);
        }
        for statement in node.body {
            self.visit_stmt(statement);
        }
    }

    fn visit_expr_joined_str(&mut self, node: ast::ExprJoinedStr) {
        for value in node.values {
            if let Expr::FormattedValue(formatted) = value {
                self.visit_expr_formatted_value(formatted);
            }
        }
    }

    fn visit_expr_unary_op(&mut self, node: ast::ExprUnaryOp) {
        if matches!(node.op, ast::UnaryOp::USub | ast::UnaryOp::UAdd)
            && let Expr::Constant(literal) = node.operand.as_ref()
            && is_number(&literal.value)
        {
            self.report("numeric", node.range.start().to_usize());
        } else {
            self.generic_visit_expr_unary_op(node);
        }
    }

    fn visit_expr_constant(&mut self, node: ast::ExprConstant) {
        let kind = match &node.value {
            Constant::Str(_) | Constant::Bytes(_) => "string",
            value if is_number(value) => "numeric",
            _ => return,
        };
        self.report(kind, node.range().start().to_usize());
    }
}

fn is_number(value: &Constant) -> bool {
    matches!(
        value,
        Constant::Int(_) | Constant::Float(_) | Constant::Complex { .. }
    )
}

fn is_simple_name(expr: &Expr) -> bool {
    matches!(expr, Expr::Name(_))
}

fn is_named_constant(expr: &Expr) -> bool {
    matches!(expr, Expr::Name(name) if {
        let name = name.id.as_str();
        name.bytes().any(|byte| byte.is_ascii_uppercase())
            && name.bytes().all(|byte| byte.is_ascii_uppercase() || byte.is_ascii_digit() || byte == b'_')
    })
}
