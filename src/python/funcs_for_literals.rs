//! theme: literals
//! Track Python constant and enum bindings while visiting expressions outside those declarations.

// boring:reason[110] Class, import and conditional evidence must evolve together within one lexical scope visitor.
use super::source_lines::{SourceLines, normalize};
use std::collections::BTreeMap;
use std::path::Path;

use rustpython_ast::Visitor;
use rustpython_parser::ast::{self, Constant, Expr, Ranged, Stmt};
use rustpython_parser::{Parse, ParseError};

use crate::Diagnostic;
use crate::general::funcs_for_literals::literal_diagnostic;

const ENUM: &str = "enum";
const TYPING: &str = "typing";
const EXTENSIONS: &str = "typing_extensions";
const WILDCARD: &str = "*";
const SEPARATOR: char = '.';
const ABSOLUTE: u32 = 0;
const ENUM_BASES: &[&str] = &["Enum", "IntEnum", "StrEnum", "Flag", "IntFlag"];

const SOURCE: &str = "<python source>";
const RULE: &str = "PYTHON_MAGIC_LITERAL";
const FINAL: &str = "Final";
const NUMERIC: &str = "numeric";
const STRING: &str = "string";

pub fn review_literals<'a>(
    path: &'a Path,
    source: &str,
) -> Result<Vec<Diagnostic<'a>>, ParseError> {
    let source = normalize(source);
    let suite = ast::Suite::parse(&source, SOURCE)?;
    let mut scan = Scan {
        path,
        lines: SourceLines::new(&source),
        scope: Scope::Function,
        // boring:reason[24] Track only active enum and typing imports for later shadowing checks.
        bindings: BTreeMap::new(),
        class_parent: None,
        // boring:reason[24] Restore source order after visiting nested expressions in AST order.
        findings: Vec::new(),
    };
    scan.visit_body(suite, Scope::Namespace);
    scan.findings.sort_by_key(|finding| finding.line);
    Ok(scan.findings)
    // boring:reason[51] The visitor accumulates diagnostics until the final in-place sort transfers them to the caller.
}

/// Declaration context determines which names can own a literal.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Scope {
    Namespace,
    Function,
    Enumeration,
}

/// Keep imports lexical while sharing one diagnostic buffer for the module.
struct Scan<'a> {
    path: &'a Path,
    lines: SourceLines,
    scope: Scope,
    bindings: BTreeMap<String, Binding>,
    class_parent: Option<BTreeMap<String, Binding>>,
    findings: Vec<Diagnostic<'a>>,
}

/// Imported identities that can authorize named literal declarations.
#[derive(Clone, Copy, Eq, PartialEq)]
enum Binding {
    EnumModule,
    EnumBase,
    TypingModule,
    Final,
}

impl Scan<'_> {
    fn report(&mut self, kind: &str, offset: usize) {
        let line = self.lines.line(offset);
        self.findings
            .push(literal_diagnostic(self.path, RULE, line, kind));
    }

    // boring:reason[50] RustPython consumes each statement and Scope is a Copy discriminator.
    fn visit_body(&mut self, body: Vec<Stmt>, scope: Scope) {
        let outer = std::mem::replace(&mut self.scope, scope);
        // Only an initial string expression qualifies as a docstring.
        let has_doc = matches!(body.first(), Some(Stmt::Expr(node)) if matches!(node.value.as_ref(),
            Expr::Constant(lit) if matches!(lit.value, Constant::Str(_))));
        body.into_iter()
            .skip(usize::from(has_doc))
            .for_each(|stmt| self.visit_stmt(stmt));
        self.scope = outer;
    }

    // boring:reason[50] Both expected binding categories are Copy enum tags.
    fn member(&self, expr: &Expr, module: Binding, member: Binding, names: &[&str]) -> bool {
        // Only imports tracked in this lexical scope can authorize declarations.
        match expr {
            // Resolve a directly imported symbol through its alias.
            Expr::Name(name) => self.bindings.get(name.id.as_str()) == Some(&member),
            // Qualified names require a matching module binding.
            Expr::Attribute(attr) => {
                // Reject unrelated attributes even on the correct module.
                names.contains(&attr.attr.as_str())
                    && matches!(attr.value.as_ref(), Expr::Name(name) if self.bindings.get(name.id.as_str()) == Some(&module))
            }
            // Dynamic expressions carry no verifiable import identity.
            _ => false,
        }
    }

    fn is_final(&self, annotation: &Expr) -> bool {
        // Both parameterized and bare Final are valid.
        let name = match annotation {
            // Discard the type argument without visiting annotation literals.
            Expr::Subscript(node) => node.value.as_ref(),
            // Preserve the original qualified or imported symbol.
            expr => expr,
        };
        self.member(name, Binding::TypingModule, Binding::Final, &[FINAL])
    }

    // boring:reason[50] Optional binding tags are Copy and are stored directly in the scope.
    fn bind(&mut self, name: &str, binding: Option<Binding>) {
        // Retain only imports that can authorize a literal.
        if let Some(binding) = binding {
            // Own the name beyond the lifetime of the AST node.
            self.bindings.insert(name.into(), binding);
        } else {
            // Other assignments invalidate any previous import with this spelling.
            self.bindings.remove(name);
        }
    }

    // boring:reason[50] Each AST subtree transfers ownership to the RustPython visitor without cloning expressions.
    fn function_body(&mut self, args: ast::Arguments, decorators: Vec<Expr>, body: Vec<Stmt>) {
        let args = {
            // Move defaults out without copying each argument or its annotations.
            let mut args = args;
            args.posonlyargs
                .iter_mut()
                .chain(&mut args.args)
                .chain(&mut args.kwonlyargs)
                .filter_map(|arg| arg.default.take())
                .for_each(|value| self.visit_expr(*value));
            args
            // boring:reason[51] Detach default expressions from all three parameter groups before borrowing their names.
        };
        decorators
            .into_iter()
            .for_each(|expr| self.visit_expr(expr));
        // Defaults and decorators run in the defining scope; the function body
        // resolves unqualified names past the class namespace.
        let class_parent = self.class_parent.take();
        let outer = self.bindings.clone();
        // A method cannot see imports local to its enclosing class.
        if let Some(parent) = &class_parent {
            // Start the method from the lexical parent before applying argument shadowing.
            self.bindings.clone_from(parent);
        }
        args.posonlyargs
            .iter()
            .chain(&args.args)
            .chain(&args.kwonlyargs)
            .map(|arg| &arg.def)
            .chain(args.vararg.as_deref())
            .chain(args.kwarg.as_deref())
            .for_each(|arg| self.bind(arg.arg.as_str(), None));
        self.visit_body(body, Scope::Function);
        self.bindings = outer;
        self.class_parent = class_parent;
    }

    // boring:reason[50] The FnOnce traversal consumes the expression it captured.
    fn scoped_expression(&mut self, scan: impl FnOnce(&mut Self)) {
        let bindings = self.bindings.clone();
        scan(self);
        self.bindings = bindings;
    }
}

impl Visitor for Scan<'_> {
    fn visit_stmt_if(&mut self, node: ast::StmtIf) {
        // Resolve literal conditions before consuming the predicate and its assignments.
        let condition = match node.test.as_ref() {
            // Literal booleans select a unique outgoing binding environment.
            Expr::Constant(ast::ExprConstant {
                value: Constant::Bool(flag),
                ..
            }) => Some(*flag),
            // All other expressions can reach either successor.
            _ => None,
        };
        self.visit_expr(*node.test);
        // boring:reason[24] Both branches need the same precondition, bounded by visible imports.
        let incoming = self.bindings.clone();
        node.body.into_iter().for_each(|stmt| self.visit_stmt(stmt));
        let mut positive = std::mem::replace(&mut self.bindings, incoming);
        node.orelse
            .into_iter()
            .for_each(|stmt| self.visit_stmt(stmt));
        // A binding can survive the join only if all reachable alternatives agree.
        match condition {
            // Only the true suite can establish subsequent imports.
            Some(true) => self.bindings = positive,
            // The false suite already holds the reachable state.
            Some(false) => {}
            // A missing else carries the incoming environment unchanged.
            None => {
                // Retain equal binding kinds even when the imports use different spellings.
                positive.retain(|name, kind| self.bindings.get(name) == Some(kind));
                self.bindings = positive;
            }
        }
        // boring:reason[51] Retain both outcomes until the condition selects or intersects them.
    }
    fn visit_stmt_import(&mut self, node: ast::StmtImport) {
        node.names.into_iter().for_each(|alias| {
            // Resolve the complete module before applying the local alias.
            let module = alias.name.as_str();
            // Bind only the standard modules used for declaration checks.
            let binding = match module {
                // A qualified enum base can refer back to this import.
                ENUM => Some(Binding::EnumModule),
                // The backport exposes the same Final qualifier.
                TYPING | EXTENSIONS => Some(Binding::TypingModule),
                // A local import can shadow an earlier alias.
                _ => None,
            };
            let root = module.split_once(SEPARATOR).map_or(module, |parts| parts.0);
            self.bind(
                alias.asname.as_ref().map_or(root, |name| name.as_str()),
                binding,
            );
        });
    }

    fn visit_stmt_import_from(&mut self, node: ast::StmtImportFrom) {
        let module = node
            .module
            .filter(|_| node.level.is_none_or(|level| level.to_u32() == ABSOLUTE));
        node.names.into_iter().for_each(|alias| {
            // Classify the original symbol even when its local name differs.
            let symbol = alias.name.as_str();
            // A wildcard may replace any tracked alias.
            if symbol == WILDCARD {
                // Require explicit imports again before trusting an unqualified name.
                self.bindings.clear();
                return;
            }
            // Relative imports cannot prove a standard-library identity.
            let binding = match module.as_ref().map(|name| name.as_str()) {
                // Only the supported enum bases establish membership.
                Some(ENUM) => ENUM_BASES.contains(&symbol).then_some(Binding::EnumBase),
                // Accept Final from either typing implementation.
                Some(TYPING | EXTENSIONS) => (symbol == FINAL).then_some(Binding::Final),
                // All other imports invalidate a matching outer alias.
                _ => None,
            };
            self.bind(
                alias.asname.as_ref().unwrap_or(&alias.name).as_str(),
                binding,
            );
        });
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
        node.bases
            .into_iter()
            .chain(node.decorator_list)
            .for_each(|base| self.visit_expr(base));
        node.keywords
            .into_iter()
            .for_each(|keyword| self.visit_keyword(keyword));
        let outer = self.bindings.clone();
        let class_parent = self.class_parent.take();
        // Nested classes skip the immediately enclosing class namespace.
        if let Some(parent) = &class_parent {
            // Use the lexical parent while retaining the outer class for restoration.
            self.bindings.clone_from(parent);
        }
        self.class_parent = Some(self.bindings.clone());
        // Only recognized enum classes allow lowercase member names.
        let scope = if is_enum {
            // Enum assignments name values even with lowercase targets.
            Scope::Enumeration
        // Ordinary classes follow module-level naming conventions.
        } else {
            // Reserve implicit constant status for uppercase names.
            Scope::Namespace
        };
        self.visit_body(node.body, scope);
        self.class_parent = class_parent;
        self.bindings = outer;
        self.bind(node.name.as_str(), None);
    }

    fn visit_stmt_assign(&mut self, node: ast::StmtAssign) {
        // Skip named values but still visit every target to invalidate shadowed imports.
        let declared = match self.scope {
            // A local assignment needs an explicit Final annotation.
            Scope::Function => false,
            // Module and ordinary class constants use uppercase names.
            Scope::Namespace => node.targets.iter().all(is_named_constant),
            // Enum membership is independent of capitalization.
            Scope::Enumeration => node.targets.iter().all(is_simple_name),
        };
        // Mixed assignments expose the literal through an unnamed destination.
        if !declared {
            // Inspect the value before a target changes name resolution.
            self.visit_expr(*node.value);
        }
        node.targets
            .into_iter()
            .for_each(|target| self.visit_expr(target));
    }

    fn visit_stmt_ann_assign(&mut self, node: ast::StmtAnnAssign) {
        let named = is_simple_name(&node.target)
            && (self.is_final(&node.annotation)
                || self.scope == Scope::Enumeration
                || (self.scope == Scope::Namespace && is_named_constant(&node.target)));
        // An annotation without an initializer does not rebind the imported name.
        let Some(value) = node.value else {
            // No assignment or runtime literal to inspect.
            return;
        };
        // Resolve the initializer in the scope preceding the assignment.
        if !named {
            // Traverse only runtime values outside the declaration whitelist.
            self.visit_expr(*value);
        }
        self.visit_expr(*node.target);
    }

    fn visit_expr_name(&mut self, node: ast::ExprName) {
        // Reading a name leaves its imported identity intact.
        if matches!(node.ctx, ast::ExprContext::Store | ast::ExprContext::Del) {
            // Both rebinding and deletion invalidate a previously recognized import.
            self.bind(node.id.as_str(), None);
        }
    }

    fn visit_stmt_type_alias(&mut self, node: ast::StmtTypeAlias) {
        // The alias replaces an import, but its lazy type expression is annotation syntax.
        self.visit_expr(*node.name);
    }

    fn visit_arguments(&mut self, node: ast::Arguments) {
        node.posonlyargs
            .into_iter()
            .chain(node.args)
            .chain(node.kwonlyargs)
            .filter_map(|arg| arg.default)
            .for_each(|value| self.visit_expr(*value));
    }

    fn visit_keyword(&mut self, node: ast::Keyword) {
        self.visit_expr(node.value);
    }

    fn visit_withitem(&mut self, node: ast::WithItem) {
        self.visit_expr(node.context_expr);
        // An as-clause can replace an imported qualifier.
        if let Some(target) = node.optional_vars {
            // Process the assignment after the context expression.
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
        node.ifs
            .into_iter()
            .for_each(|condition| self.visit_expr(condition));
    }

    fn visit_excepthandler_except_handler(&mut self, node: ast::ExceptHandlerExceptHandler) {
        // A bare except clause has no exception filter.
        if let Some(ty) = node.type_ {
            // Inspect filter expressions before introducing the exception alias.
            self.visit_expr(*ty);
        }
        // An exception alias shadows a prior import even after handler cleanup.
        if let Some(name) = node.name {
            // Do not restore the import when Python deletes the alias.
            self.bind(name.as_str(), None);
        }
        node.body
            .into_iter()
            .for_each(|statement| self.visit_stmt(statement));
    }

    fn visit_pattern_match_as(&mut self, node: ast::PatternMatchAs) {
        // Wildcard patterns have no binding to invalidate.
        if let Some(name) = &node.name {
            // The capture is visible inside the case guard and body.
            self.bind(name.as_str(), None);
        }
        self.generic_visit_pattern_match_as(node);
    }

    fn visit_pattern_match_star(&mut self, node: ast::PatternMatchStar) {
        // Only named star captures introduce a binding.
        if let Some(name) = node.name {
            // The captured sequence cannot authorize a constant declaration.
            self.bind(name.as_str(), None);
        }
    }

    fn visit_pattern_match_mapping(&mut self, node: ast::PatternMatchMapping) {
        // A mapping may also bind its unmatched entries.
        if let Some(name) = &node.rest {
            // Invalidate the rest name before visiting the case body.
            self.bind(name.as_str(), None);
        }
        self.generic_visit_pattern_match_mapping(node);
    }

    fn visit_match_case(&mut self, node: ast::MatchCase) {
        self.visit_pattern(node.pattern);
        // A guard executes after successful pattern binding.
        if let Some(guard) = node.guard {
            // Review literals in the predicate independently of the case body.
            self.visit_expr(*guard);
        }
        node.body
            .into_iter()
            .for_each(|statement| self.visit_stmt(statement));
    }

    fn visit_expr_joined_str(&mut self, node: ast::ExprJoinedStr) {
        node.values.into_iter().for_each(|value| {
            // Literal f-string fragments are formatting syntax, not independent values.
            if let Expr::FormattedValue(formatted) = value {
                // Descend into interpolations and their nested format expressions.
                self.visit_expr_formatted_value(formatted);
            }
        });
    }

    fn visit_expr_unary_op(&mut self, node: ast::ExprUnaryOp) {
        // Treat a unary sign and its numeric operand as a single site.
        if matches!(node.op, ast::UnaryOp::USub | ast::UnaryOp::UAdd)
            && let Expr::Constant(literal) = node.operand.as_ref()
            && is_number(&literal.value)
        {
            // Report the sign location even when the operand starts on a later line.
            self.report(NUMERIC, node.range.start().to_usize());
        // Other operators can contain nested literal expressions.
        } else {
            // Let RustPython traverse those operands exactly once.
            self.generic_visit_expr_unary_op(node);
        }
    }

    fn visit_expr_constant(&mut self, node: ast::ExprConstant) {
        // Only numbers and text or byte strings require names.
        let kind = match &node.value {
            // Text and bytes share the same remediation.
            Constant::Str(_) | Constant::Bytes(_) => STRING,
            // Preserve numeric kind across real and imaginary forms.
            Constant::Int(_) | Constant::Float(_) | Constant::Complex { .. } => NUMERIC,
            // Boolean, None and ellipsis literals have no naming requirement.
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

#[cfg(test)]
mod tests_for_is_named_constant;
#[cfg(test)]
mod tests_for_is_number;
#[cfg(test)]
mod tests_for_is_simple_name;
#[cfg(test)]
mod tests_for_review_literals;

#[cfg(test)]
mod test_support_for_review_literals;
#[cfg(test)]
mod tests_for_bind;
#[cfg(test)]
mod tests_for_function_body;
#[cfg(test)]
mod tests_for_is_final;
#[cfg(test)]
mod tests_for_member;
#[cfg(test)]
mod tests_for_report;
#[cfg(test)]
mod tests_for_scoped_expression;
#[cfg(test)]
mod tests_for_visit_arguments;
#[cfg(test)]
mod tests_for_visit_body;
#[cfg(test)]
mod tests_for_visit_comprehension;
#[cfg(test)]
mod tests_for_visit_excepthandler_except_handler;
#[cfg(test)]
mod tests_for_visit_expr_constant;
#[cfg(test)]
mod tests_for_visit_expr_dict_comp;
#[cfg(test)]
mod tests_for_visit_expr_generator_exp;
#[cfg(test)]
mod tests_for_visit_expr_joined_str;
#[cfg(test)]
mod tests_for_visit_expr_lambda;
#[cfg(test)]
mod tests_for_visit_expr_list_comp;
#[cfg(test)]
mod tests_for_visit_expr_name;
#[cfg(test)]
mod tests_for_visit_expr_set_comp;
#[cfg(test)]
mod tests_for_visit_expr_unary_op;
#[cfg(test)]
mod tests_for_visit_keyword;
#[cfg(test)]
mod tests_for_visit_match_case;
#[cfg(test)]
mod tests_for_visit_pattern_match_as;
#[cfg(test)]
mod tests_for_visit_pattern_match_mapping;
#[cfg(test)]
mod tests_for_visit_pattern_match_star;
#[cfg(test)]
mod tests_for_visit_stmt_ann_assign;
#[cfg(test)]
mod tests_for_visit_stmt_assign;
#[cfg(test)]
mod tests_for_visit_stmt_async_function_def;
#[cfg(test)]
mod tests_for_visit_stmt_class_def;
#[cfg(test)]
mod tests_for_visit_stmt_function_def;
#[cfg(test)]
mod tests_for_visit_stmt_import;
#[cfg(test)]
mod tests_for_visit_stmt_import_from;
#[cfg(test)]
mod tests_for_visit_stmt_type_alias;
#[cfg(test)]
mod tests_for_visit_withitem;

#[cfg(test)]
mod tests_for_visit_stmt_if;
