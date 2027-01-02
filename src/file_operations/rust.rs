// boring:reason[110] A single expression walk follows an I/O result from invocation through wrappers to its immediate failure sink.
//! Match standard filesystem calls and direct Result sinks without executing project code.
use super::{DEFAULT, DELETE_ERROR, MIXED_CREATE, OVERWRITE, REOPEN, Report, TREE, WRITE_ERROR};
use crate::{Diagnostic, general::LineReasons};
use std::{
    collections::{BTreeMap, BTreeSet},
    io,
    path::Path,
};
use syn::{
    Expr, Lit, Pat, Stmt, UseTree,
    spanned::Spanned,
    visit::{self, Visit},
};

const APPEND: &str = "append";
const AS_PATH: &str = "as_path";
const AS_REF: &str = "as_ref";
const CREATE: &str = "create";
const CREATE_NEW: &str = "create_new";
const CURRENT_DIR: &str = "./";
const DOT: &str = ".";
const DROP: &str = "drop";
const EMPTY: &str = "";
const ENV_CURRENT_DIR: &str = "env::current_dir";
const EXISTS: &str = "exists";
const EXPECT: &str = "expect";
const FILE_CREATE: &str = "File::create";
const FILE_CREATE_NEW: &str = "File::create_new";
const FLUSH: &str = "flush";
const FS_COPY: &str = "fs::copy";
const FS_EXISTS: &str = "fs::exists";
const FS_FILE_CREATE: &str = "fs::File::create";
const FS_FILE_CREATE_NEW: &str = "fs::File::create_new";
const FS_METADATA: &str = "fs::metadata";
const FS_REMOVE_DIR: &str = "fs::remove_dir";
const FS_REMOVE_DIR_ALL: &str = "fs::remove_dir_all";
const FS_REMOVE_FILE: &str = "fs::remove_file";
const FS_RENAME: &str = "fs::rename";
const FS_SYMLINK_METADATA: &str = "fs::symlink_metadata";
const FS_WRITE: &str = "fs::write";
const IS_DIR: &str = "is_dir";
const IS_FILE: &str = "is_file";
const IS_SYMLINK: &str = "is_symlink";
const MEM_DROP: &str = "mem::drop";
const OK: &str = "ok";
const OPEN: &str = "open";
const PATH: &str = "path::";
const PATHBUF_DEFAULT: &str = "PathBuf::default";
const PATHBUF_FROM: &str = "PathBuf::from";
const PATHBUF_NEW: &str = "PathBuf::new";
const PATH_NEW: &str = "Path::new";
const PUSH: &str = "push";
const QUALIFIED_CURRENT_DIR: &str = "current_dir";
const SECOND: usize = 1;
const SELF: &str = "self";
const SEPARATOR: &str = "::";
const SET_LEN: &str = "set_len";
const STD: &str = "std::";
const STD_MEM_DROP: &str = "std::mem::drop";
const STD_PATH_PATHBUF_DEFAULT: &str = "std::path::PathBuf::default";
const STD_PATH_PATHBUF_NEW: &str = "std::path::PathBuf::new";
const SYNC_ALL: &str = "sync_all";
const SYNC_DATA: &str = "sync_data";
const TRUNCATE: &str = "truncate";
const TRY_EXISTS: &str = "try_exists";
const UNWRAP: &str = "unwrap";
const UNWRAP_OR: &str = "unwrap_or";
const UNWRAP_OR_DEFAULT: &str = "unwrap_or_default";
const UNWRAP_OR_ELSE: &str = "unwrap_or_else";
const WRITE: &str = "write";
const WRITE_ALL: &str = "write_all";
const WRITE_FMT: &str = "write_fmt";
const WRITE_VECTORED: &str = "write_vectored";

const ONE_ARGUMENT: usize = 1;

pub fn scan<'a>(path: &'a Path, source: &str) -> io::Result<Vec<Diagnostic<'a>>> {
    let file = syn::parse_file(source).map_err(io::Error::other)?;
    let comments = crate::rust::line_comments(source).map(|item| item.0);
    let mut visitor = Rust {
        report: Report {
            path,
            reasons: LineReasons::new(source, comments),
            // boring:reason[24] Return at most one report per rule and operation in this file.
            findings: Vec::new(),
        },
        bindings: Bindings::default(),
        // boring:reason[24] Match mutations against the active path predicates, bounded by lexical depth and guard length.
        checked: Vec::new(),
    };
    visitor.imports(&file.items);
    visitor.visit_file(&file);
    let report = visitor.report;
    Ok(report.findings)
    // boring:reason[51] All items share the import map and report until traversal ends.
}

// Import aliases and pending empty paths belong to a lexical scope.
#[derive(Default, Clone)]
struct Bindings {
    imports: BTreeMap<String, String>,
    empty: BTreeSet<String>,
    // Only direct setters on named builders are retained within a lexical block.
    creation: BTreeMap<String, Creation>,
}

// Preserve the final setting of each independent creation flag.
#[derive(Default, Clone)]
struct Creation {
    create: bool,
    exclusive: bool,
}

// Keep scoped bindings independent of the file-wide report.
struct Rust<'a> {
    report: Report<'a>,
    bindings: Bindings,
    checked: Vec<String>,
}

fn plain(expr: &Expr) -> &Expr {
    // References and grouping do not select a different resource.
    match expr {
        // Borrowing keeps the path identity.
        Expr::Reference(reference) => plain(&reference.expr),
        // Parentheses can wrap the entire callee.
        Expr::Paren(group) => plain(&group.expr),
        // Macro token groups can survive parsing.
        Expr::Group(group) => plain(&group.expr),
        // Stop before any computation that could change the path.
        _ => expr,
    }
}

fn key(expr: &Expr) -> Option<String> {
    // Only stable projections participate in path identity comparisons.
    match plain(expr) {
        // Require a simple local binding.
        Expr::Path(path) => Some(path.path.get_ident()?.to_string()),
        // Attribute projections need their owner to distinguish sibling objects.
        Expr::Field(field) => {
            // Numeric tuple slots lack a named field.
            let syn::Member::Named(name) = &field.member else {
                // Do not compare an incomplete projection.
                return None;
            };
            Some(format!("{}.{name}", key(&field.base)?))
        }
        // Recognize standard borrowed path views.
        // Restrict projection to transparent adapters.
        Expr::MethodCall(call) if call.method == AS_PATH || call.method == AS_REF => {
            // Both views refer to the original storage.
            key(&call.receiver)
        }
        // A call or index can resolve to another object.
        _ => None,
    }
}

fn flag(call: &syn::ExprMethodCall) -> bool {
    matches!(call.args.first(),Some(Expr::Lit(value)) if matches!(&value.lit,Lit::Bool(lit) if lit.value))
}

fn option(expr: &Expr, name: &str, bindings: &Bindings) -> bool {
    // The final setter wins when an OpenOptions chain repeats the same option.
    match plain(expr) {
        // The nearest setter overrides earlier settings.
        // Inspect the requested flag only.
        Expr::MethodCall(call) if call.method == name => flag(call),
        // Unrelated builder steps retain the option.
        Expr::MethodCall(call) => option(&call.receiver, name, bindings),
        // A preceding statement can have set the flag on this builder.
        _ => key(expr)
            .and_then(|id| bindings.creation.get(&id))
            .is_some_and(|state| {
                // Only creation settings are tracked across statements.
                match name {
                    // Opening with create does not imply exclusive access.
                    CREATE => state.create,
                    // The exclusive setter takes precedence over ordinary creation.
                    CREATE_NEW => state.exclusive,
                    // Other flags require direct evidence on the chain.
                    _ => false,
                }
            }),
    }
}

impl Bindings {
    fn import(&mut self, prefix: &str, tree: &UseTree) {
        // Preserve grouped imports and aliases of both functions and modules.
        match tree {
            // Keep each namespace component.
            UseTree::Path(path) => self.import(&format!("{prefix}{}::", path.ident), &path.tree),
            // A group shares its enclosing prefix.
            UseTree::Group(group) => group
                .items
                .iter()
                .for_each(|item| self.import(prefix, item)),
            // A grouped self import binds the module itself.
            // The self keyword requires a module rather than a member name.
            UseTree::Name(item) if item.ident == SELF => {
                // Drop the final separator before extracting the binding.
                let name = prefix.trim_end_matches(SEPARATOR);
                self.imports.insert(
                    name.rsplit(SEPARATOR).next().unwrap_or_default().to_owned(),
                    name.to_owned(),
                );
            }
            // Ordinary imports preserve the last identifier.
            UseTree::Name(item) => {
                // Record the full path before its first use.
                self.imports
                    .insert(item.ident.to_string(), format!("{prefix}{}", item.ident));
            }
            // Renames replace the local binding only.
            UseTree::Rename(item) => {
                // Preserve the original target for matching.
                self.imports
                    .insert(item.rename.to_string(), format!("{prefix}{}", item.ident));
            }
            // A wildcard provides no explicit list of names.
            UseTree::Glob(_) => {}
        }
    }

    fn name(&self, expr: &Expr) -> String {
        // A computed callee needs type information.
        let Expr::Path(path) = plain(expr) else {
            // Leave unresolved dispatch outside direct-call checks.
            return String::new();
        };
        let qualified = &path.path;
        let mut parts = qualified.segments.iter();
        // A qualified name starts with a root identifier.
        let Some(head) = parts.next() else {
            // An empty path cannot denote a filesystem API.
            return String::new();
        };
        let root = head.ident.to_string();
        parts.fold(
            self.imports.get(&root).cloned().unwrap_or(root),
            |prefix, segment| format!("{prefix}::{}", segment.ident),
        )
        // boring:reason[51] Extract the import root before folding the remaining segments.
    }

    fn missing(&self, expr: &Expr) -> bool {
        // An empty PathBuf is legitimate until it reaches a mutation without being populated.
        match plain(expr) {
            // A literal can select the working directory directly.
            Expr::Lit(lit) => {
                // Keep explicit empty and dot paths visible at mutation sites.
                matches!(&lit.lit,Lit::Str(s) if matches!(s.value().as_str(),EMPTY|DOT|CURRENT_DIR))
            }
            // Distinguish default constructors from ordinary conversions.
            // Strip standard library prefixes before classifying constructors.
            Expr::Call(call) => match self
                .name(&call.func)
                .trim_start_matches(STD)
                .trim_start_matches(PATH)
            {
                // Default constructors do not supply a resource name.
                PATHBUF_NEW | PATHBUF_DEFAULT | ENV_CURRENT_DIR | QUALIFIED_CURRENT_DIR => true,
                // Conversion preserves the argument fallback.
                PATH_NEW | PATHBUF_FROM => {
                    // Inspect the wrapped path expression.
                    call.args.first().is_some_and(|arg| self.missing(arg))
                }
                // Unknown constructors provide no proof of an empty path.
                _ => false,
            },
            // A default path can be selected when the option is absent.
            // The conversion discards the reason the path was absent.
            Expr::MethodCall(call) if call.method == UNWRAP_OR_DEFAULT => true,
            // Explicit fallbacks remain part of the operation.
            // These methods supply a value or a lazy producer.
            Expr::MethodCall(call) if call.method == UNWRAP_OR || call.method == UNWRAP_OR_ELSE => {
                // Inspect only the value used on failure.
                call.args.first().is_some_and(|value| self.missing(value))
            }
            // A constructor can also be passed as a function item.
            Expr::Path(_)
                // Match only known empty-path constructor items.
                if matches!(
                    self.name(expr).as_str(),
                    PATHBUF_NEW | PATHBUF_DEFAULT | STD_PATH_PATHBUF_NEW | STD_PATH_PATHBUF_DEFAULT
                ) =>
            {
                // These function items produce empty paths when invoked.
                true
            }
            // A lazy fallback may create a default inside its closure.
            Expr::Closure(closure) => self.missing(&closure.body),
            // Propagation preserves the successful path.
            Expr::Try(value) => self.missing(&value.expr),
            // Unwrapping retains the original default.
            // Both unwrap and expect retain the success value.
            Expr::MethodCall(call) if call.method == UNWRAP || call.method == EXPECT => {
                // Follow the result back to its source.
                self.missing(&call.receiver)
            }
            // A previously initialized local can carry the same default.
            other => key(other).is_some_and(|name| self.empty.contains(&name)),
        }
    }
}

impl Rust<'_> {
    fn imports(&mut self, items: &[syn::Item]) {
        // Rust use declarations apply to the entire scope, including preceding functions.
        for item in items {
            // boring:reason[25] Only use items contribute bindings to this scope.
            if let syn::Item::Use(item) = item {
                // Start each import at the module root.
                self.bindings.import(EMPTY, &item.tree);
            }
        }
    }

    fn guard(&mut self, expr: &Expr) {
        // Preserve the exact checked name, including its owner for field projections.
        match plain(expr) {
            // Negated existence still tests the same name.
            Expr::Unary(op) => self.guard(&op.expr),
            // Compound guards can check several paths.
            Expr::Binary(op) => {
                // Collect both sides for later comparison.
                self.guard(&op.left);
                self.guard(&op.right);
            }
            // A fallible existence test may propagate its error.
            Expr::Try(value) => self.guard(&value.expr),
            // Path predicates use the receiver as the resource.
            Expr::MethodCall(call)
                // Require a method that actually inspects path state.
                if matches!(
                    call.method.to_string().as_str(),
                    EXISTS | TRY_EXISTS | IS_FILE | IS_DIR | IS_SYMLINK
                ) =>
            {
                // Skip dynamic receivers whose identity cannot be compared.
                self.checked.extend(key(&call.receiver))
            }
            // Free functions take the checked path as their first argument.
            Expr::Call(call)
                // Match the resolved standard function rather than its import alias.
                if matches!(
                    self.bindings.name(&call.func).trim_start_matches(STD),
                    FS_EXISTS | FS_METADATA | FS_SYMLINK_METADATA
                ) =>
            {
                // Share the same key format as method calls.
                self.checked.extend(call.args.first().and_then(key))
            }
            // Other predicates do not establish a path check.
            _ => {}
        }
    }

    fn operation(&mut self, expr: &Expr, discard: bool) {
        let mut paths = None;
        let mut second = None;
        let mut deletion = false;
        let mut tree = false;
        let overwrite;
        let write;
        let mut exclusive = false;
        let mut mixed_create = false;
        // Only known standard calls and I/O methods create obligations.
        match plain(expr) {
            // Free functions name the resource in their arguments.
            Expr::Call(call) => {
                // Resolve aliases before matching the standard namespace.
                let name = self.bindings.name(&call.func);
                let name = name.trim_start_matches(STD);
                tree = name == FS_REMOVE_DIR_ALL;
                mixed_create = matches!(name, FS_WRITE | FS_FILE_CREATE | FILE_CREATE);
                deletion = tree || matches!(name, FS_REMOVE_FILE | FS_REMOVE_DIR);
                overwrite = matches!(
                    name,
                    FS_WRITE | FS_RENAME | FS_COPY | FS_FILE_CREATE | FILE_CREATE
                );
                write = overwrite || matches!(name, FS_FILE_CREATE_NEW | FILE_CREATE_NEW);
                exclusive = write && !overwrite;
                // Unrelated calls have no file operation to classify.
                if !deletion && !write {
                    // Do not infer effects from arguments alone.
                    return;
                }
                paths = call.args.first();
                // Two-path operations can invalidate either checked name.
                if matches!(name, FS_RENAME | FS_COPY) {
                    // The second argument names the destination.
                    second = call.args.iter().nth(SECOND);
                }
            }
            // Methods distinguish builder flags from handle operations.
            Expr::MethodCall(call) => {
                // Inspect the terminal method before walking its receiver.
                let method = call.method.to_string();
                // OpenOptions can combine multiple setters.
                if method == OPEN {
                    // Exclusive creation prevents a pre-existing target from being truncated.
                    exclusive = option(&call.receiver, CREATE_NEW, &self.bindings);
                    mixed_create = !exclusive && option(&call.receiver, CREATE, &self.bindings);
                    overwrite = !exclusive && option(&call.receiver, TRUNCATE, &self.bindings);
                    write = overwrite
                        || exclusive
                        || option(&call.receiver, WRITE, &self.bindings)
                        || option(&call.receiver, APPEND, &self.bindings)
                        || mixed_create;
                    // Read-only opens do not mutate the path.
                    if !write {
                        // No failure of a write can occur here.
                        return;
                    }
                    paths = call.args.first();
                // Handle operations have no pathname argument.
                } else {
                    // Length changes can destroy data even without a write.
                    overwrite = method == SET_LEN;
                    // The Write trait consumes one buffer. Helpers accepting a path and data have a different contract.
                    write = match method.as_str() {
                        // Buffer-taking methods have one explicit argument.
                        WRITE | WRITE_ALL | WRITE_FMT | WRITE_VECTORED | SET_LEN => {
                            // Reject unrelated helpers that accept both a path and data.
                            call.args.len() == ONE_ARGUMENT
                        }
                        // Synchronization needs only the receiver.
                        FLUSH | SYNC_DATA | SYNC_ALL => call.args.is_empty(),
                        // Other method signatures are outside this check.
                        _ => false,
                    };
                }
            }
            // The visitor only classifies call expressions.
            _ => return,
        }
        let line = expr.span().start().line;
        // Result sinks report error handling independently of the operation visitor.
        if discard {
            // Lost deletion errors hide partial cleanup.
            if deletion {
                // Keep cleanup failure separate from the recursion ban.
                self.report.record(line, DELETE_ERROR);
            }
            // A lost write error can precede a false success report.
            if write {
                // Report the actual failed operation location.
                self.report.record(line, WRITE_ERROR);
            }
            return;
        }
        // Recursive deletion is forbidden even if errors propagate.
        if tree {
            // Identify the traversal independently of path provenance.
            self.report.record(line, TREE);
        }
        // Nonexclusive creation can mutate an existing file even without truncation.
        if mixed_create {
            // Classify the final open once, after all builder setters.
            self.report.record(line, MIXED_CREATE);
        }
        // Replacement is destructive even when atomic.
        if overwrite {
            // Record the overwrite at its call site.
            self.report.record(line, OVERWRITE);
        }
        let targets = paths.into_iter().chain(second);
        // Either operand can carry a missing path.
        if targets.clone().any(|target| self.bindings.missing(target)) {
            // One report covers the same operation even if both paths are empty.
            self.report.record(line, DEFAULT);
        }
        // Exclusive creation validates absence in the operation itself.
        if !exclusive
            && targets
                .filter_map(key)
                .any(|name| self.checked.contains(&name))
        {
            // Record only a matching path under an active predicate.
            self.report.record(line, REOPEN);
        }
        // boring:reason[51] Both call forms supply classification flags and path arguments used until the final identity check.
    }
    fn discarded(&mut self, expr: &Expr) {
        // Propagation and explicit handling stop the discarded-result check.
        if matches!(plain(expr), Expr::Call(_) | Expr::MethodCall(_)) {
            // Inspect the discarded result without consuming nested argument results.
            self.operation(expr, true);
        }
    }
}

impl<'ast> Visit<'ast> for Rust<'_> {
    fn visit_item_mod(&mut self, item: &'ast syn::ItemMod) {
        let outer = std::mem::take(&mut self.bindings);
        // An inline module supplies its own imports.
        if let Some(content) = &item.content {
            // Collect aliases before checking its functions.
            self.imports(&content.1);
        }
        visit::visit_item_mod(self, item);
        self.bindings = outer;
    }

    fn visit_block(&mut self, block: &'ast syn::Block) {
        let outer = self.bindings.clone();
        // Local imports are visible throughout their block.
        for stmt in &block.stmts {
            // boring:reason[25] A statement contributes to name resolution only when it imports an item.
            if let Stmt::Item(syn::Item::Use(item)) = stmt {
                // Block-local aliases shadow outer bindings.
                self.bindings.import(EMPTY, &item.tree);
            }
        }
        let count = self.checked.len();
        // A guard that exits the block also constrains the statements following it.
        for stmt in &block.stmts {
            // Inspect the current statement before carrying its exit guard forward.
            self.visit_stmt(stmt);
            // boring:reason[25] Only a terminating branch constrains the following statements.
            if let Stmt::Expr(Expr::If(branch), _) = stmt
                && branch.else_branch.is_none()
                && matches!(
                    branch.then_branch.stmts.last(),
                    Some(Stmt::Expr(
                        Expr::Return(_) | Expr::Break(_) | Expr::Continue(_),
                        _
                    ))
                )
            {
                // A later mutation can reuse this predicate after the guard returns.
                self.guard(&branch.cond);
            }
        }
        self.checked.truncate(count);
        self.bindings = outer;
    }

    fn visit_expr_if(&mut self, node: &'ast syn::ExprIf) {
        let count = self.checked.len();
        self.guard(&node.cond);
        visit::visit_expr_if(self, node);
        self.checked.truncate(count);
    }

    fn visit_stmt(&mut self, stmt: &'ast Stmt) {
        // A trailing semicolon discards the expression result.
        if let Stmt::Expr(expr, Some(_)) = stmt {
            // An explicit question mark still propagates errors.
            self.discarded(expr);
        }
        visit::visit_stmt(self, stmt);
    }

    fn visit_local(&mut self, local: &'ast syn::Local) {
        // A declaration without an initializer consumes no result.
        if let Some(init) = &local.init {
            // Destructuring and named bindings have different ownership semantics.
            match &local.pat {
                // The wildcard immediately discards the value.
                Pat::Wild(_) => self.discarded(&init.expr),
                // A binding may carry an empty fallback into a later operation.
                Pat::Ident(name) => {
                    // Use the local identifier as the key until shadowed.
                    let id = name.ident.to_string();
                    // Shadowing must not inherit authority from the previous builder.
                    let bindings = &mut self.bindings;
                    bindings.creation.remove(&id);
                    // Track only potential missing paths.
                    if self.bindings.missing(&init.expr) {
                        // Store the binding until a subsequent assignment.
                        let names = &mut self.bindings;
                        names.empty.insert(id);
                    // A fresh binding shadows an outer default.
                    } else {
                        // Do not associate the previous value with this path.
                        let names = &mut self.bindings;
                        names.empty.remove(&id);
                    }
                }
                // Other patterns require more detailed binding analysis.
                _ => {}
            }
        }
        visit::visit_local(self, local);
    }

    fn visit_expr_assign(&mut self, node: &'ast syn::ExprAssign) {
        // Assignment to the wildcard also discards a Result.
        if matches!(node.left.as_ref(), Expr::Infer(_)) {
            // Check the assigned operation directly.
            self.discarded(&node.right);
        }
        // Only comparable targets can update a tracked binding.
        if let Some(id) = key(&node.left) {
            // A replacement builder has independent flags.
            let bindings = &mut self.bindings;
            bindings.creation.remove(&id);
            // An assignment replaces the previous path provenance.
            if self.bindings.missing(&node.right) {
                // Remember a newly installed sentinel.
                let names = &mut self.bindings;
                names.empty.insert(id);
            // A concrete path replaces the sentinel.
            } else {
                // A concrete reassignment clears the previous marker.
                let names = &mut self.bindings;
                names.empty.remove(&id);
            }
        }
        visit::visit_expr_assign(self, node);
    }

    fn visit_expr(&mut self, expr: &'ast Expr) {
        // Inspect the original node once, then let syn traverse its descendants.
        if matches!(expr, Expr::Call(_) | Expr::MethodCall(_)) {
            // Reuse the original expression span for diagnostic positions.
            self.operation(expr, false);
        }
        visit::visit_expr(self, expr);
    }

    fn visit_expr_call(&mut self, call: &'ast syn::ExprCall) {
        // Explicitly dropping a Result loses the error.
        if matches!(
            self.bindings.name(&call.func).as_str(),
            DROP | STD_MEM_DROP | MEM_DROP
        ) && let Some(arg) = call.args.first()
        {
            // Examine the dropped value before descending into arguments.
            self.discarded(arg);
        }

        // Nested operations can violate other rules independently.
        visit::visit_expr_call(self, call);
    }

    fn visit_expr_method_call(&mut self, call: &'ast syn::ExprMethodCall) {
        // These conversions discard the original error.
        if matches!(
            call.method.to_string().as_str(),
            OK | UNWRAP_OR_DEFAULT | UNWRAP_OR
        ) {
            // Check the receiver producing the Result.
            self.discarded(&call.receiver);
        }
        // Adding a component populates an initially empty builder.
        if call.method == PUSH
            && let Some(id) = key(&call.receiver)
        {
            // Clear the empty state for this binding only.
            let names = &mut self.bindings;
            names.empty.remove(&id);
        }

        // Continue into method receivers and arguments.
        visit::visit_expr_method_call(self, call);
        // Visit receivers first so later setters take precedence over earlier ones.
        if call.method == CREATE || call.method == CREATE_NEW {
            // Find the builder at the base of this setter chain.
            let mut base = plain(&call.receiver);
            // Each method consumes one layer of the receiver expression.
            while let Expr::MethodCall(step) = base {
                // Stop at the original builder or an unnamed constructor.
                base = plain(&step.receiver);
            }
            // Only named builders can be observed by subsequent statements.
            if let Some(id) = key(base) {
                // Update the selected flag without resetting its sibling.
                let bindings = &mut self.bindings;
                let state = bindings.creation.entry(id).or_default();
                // The two settings have independent last-setter semantics.
                if call.method == CREATE {
                    // Ordinary creation can reuse an existing path.
                    state.create = flag(call);
                // Exclusive creation rejects collisions.
                } else {
                    // Explicit false cancels an earlier exclusive request.
                    state.exclusive = flag(call);
                }
            }
            // boring:reason[51] The receiver cursor is needed until its builder identity is resolved.
        }
    }
}
#[cfg(test)]
mod test_support_for_scan;
#[cfg(test)]
mod tests_for_discarded;
#[cfg(test)]
mod tests_for_flag;
#[cfg(test)]
mod tests_for_guard;
#[cfg(test)]
mod tests_for_import;
#[cfg(test)]
mod tests_for_imports;
#[cfg(test)]
mod tests_for_key;
#[cfg(test)]
mod tests_for_missing;
#[cfg(test)]
mod tests_for_name;
#[cfg(test)]
mod tests_for_operation;
#[cfg(test)]
mod tests_for_option;
#[cfg(test)]
mod tests_for_plain;
#[cfg(test)]
mod tests_for_scan;
#[cfg(test)]
mod tests_for_visit_block;
#[cfg(test)]
mod tests_for_visit_expr;
#[cfg(test)]
mod tests_for_visit_expr_assign;
#[cfg(test)]
mod tests_for_visit_expr_call;
#[cfg(test)]
mod tests_for_visit_expr_if;
#[cfg(test)]
mod tests_for_visit_expr_method_call;
#[cfg(test)]
mod tests_for_visit_item_mod;
#[cfg(test)]
mod tests_for_visit_local;
#[cfg(test)]
mod tests_for_visit_stmt;
