// boring:reason[110] The Python visitor must invalidate aliases, track handles and evaluate error handlers in the same statement order.
//! Recognize Python filesystem calls, including imported aliases and explicit error suppression.
use super::{DEFAULT, DELETE_ERROR, MIXED_CREATE, OVERWRITE, REOPEN, Report, TREE, WRITE_ERROR};
use crate::{
    Diagnostic,
    general::LineReasons,
    python::source_lines::{SourceLines, normalize},
};
use rustpython_ast::Visitor;
use rustpython_parser::{
    Mode, Parse, Tok,
    ast::{self, Constant, Expr, Ranged, Stmt},
    lexer,
};
use std::{collections::BTreeMap, io, path::Path};

const TAR_NAME: &str = "name";
const TAR_OPEN: &str = "tarfile.open";
const FILE_OBJECT: &str = "fileobj";
const COPY: &str = "shutil.copy";
const COPY_FILE: &str = "shutil.copyfile";
const COPY_META: &str = "shutil.copy2";
const APPEND_MODE: char = 'a';
const BASEEXCEPTION: &str = "BaseException";
const BUILTINS_OPEN: &str = "builtins.open";
const CONTEXTLIB_SUPPRESS: &str = "contextlib.suppress";
const CURRENT_DIR: &str = "./";
const DEFAULT_KEY: &str = "default";
const DOT: &str = ".";
const DST: &str = "dst";
const EMPTY: &str = "";
const EXCEPTION: &str = "Exception";
const EXCLUSIVE_MODE: char = 'x';
const EXISTS: &str = ".exists";
const FDATASYNC: &str = "fdatasync";
const FILE: &str = "file";
const FILENOTFOUNDERROR: &str = "FileNotFoundError";
const FIRST: usize = 0;
const MEMORY_BUFFER: &str = "io.BytesIO";
const OPEN_STREAM: &str = "<open stream>";
const TAR_HANDLE: usize = 2;
const FLAGS: &str = "flags";
const FLUSH: &str = "flush";
const FSYNC: &str = "fsync";
const IGNORE_ERRORS: &str = "ignore_errors";
const IOERROR: &str = "IOError";
const IO_OPEN: &str = "io.open";
const ISADIRECTORYERROR: &str = "IsADirectoryError";
const IS_DIR: &str = ".is_dir";
const IS_FILE: &str = ".is_file";
const MODE: &str = "mode";
const NOTADIRECTORYERROR: &str = "NotADirectoryError";
const OPEN: &str = "open";
const OS: &str = "os.";
const OSERROR: &str = "OSError";
const OS_ACCESS: &str = "os.access";
const OS_ENVIRON_GET: &str = "os.environ.get";
const OS_GETCWD: &str = "os.getcwd";
const OS_GETENV: &str = "os.getenv";
const OS_OPEN: &str = "os.open";
const OS_O_CREAT: &str = "os.O_CREAT";
const OS_O_EXCL: &str = "os.O_EXCL";
const OS_O_TRUNC: &str = "os.O_TRUNC";
const OS_PATH_EXISTS: &str = "os.path.exists";
const OS_PATH_ISDIR: &str = "os.path.isdir";
const OS_PATH_ISFILE: &str = "os.path.isfile";
const OS_REMOVE: &str = "os.remove";
const OS_RENAME: &str = "os.rename";
const OS_REPLACE: &str = "os.replace";
const OS_RMDIR: &str = "os.rmdir";
const OS_TRUNCATE: &str = "os.truncate";
const OS_UNLINK: &str = "os.unlink";
const PATHLIB_PATH: &str = "pathlib.Path";
const PATHLIB_PATH_CWD: &str = "pathlib.Path.cwd";
const PATHLIB_POSIXPATH: &str = "pathlib.PosixPath";
const PATHLIB_WINDOWSPATH: &str = "pathlib.WindowsPath";
const PATH_CLASS: &str = "Path";
const PATH_CWD: &str = "Path.cwd";
const PATH_KEY: &str = "path";
const PERMISSIONERROR: &str = "PermissionError";
const RENAME: &str = "rename";
const REPLACE: &str = "replace";
const RMDIR: &str = "rmdir";
const SECOND: usize = 1;
const SHUTIL: &str = "shutil.";
const SHUTIL_MOVE: &str = "shutil.move";
const SHUTIL_RMTREE: &str = "shutil.rmtree";
const SOURCE_LABEL: &str = "<python>";
const SRC: &str = "src";
const TARGET: &str = "target";
const TRUNCATE: &str = "truncate";
const TRUNCATING_MODE: char = 'w';
const UNLINK: &str = "unlink";
const UPDATE_MODE: char = '+';
const WRITE: &str = "write";
const WRITELINES: &str = "writelines";
const WRITE_BYTES: &str = "write_bytes";
const WRITE_TEXT: &str = "write_text";

const ONE_ARGUMENT: usize = 1;

const FALLBACK_INDEX: usize = 1;

pub fn scan<'a>(path: &'a Path, source: &str) -> io::Result<Vec<Diagnostic<'a>>> {
    let source = normalize(source);
    let lines = SourceLines::new(&source);
    let suite = ast::Suite::parse(&source, SOURCE_LABEL).map_err(io::Error::other)?;
    let comments = lexer::lex(&source, Mode::Module).filter_map(|item| {
        // Only lexer-confirmed comments can explain a path check.
        let entry = item.ok()?;
        matches!(entry.0, Tok::Comment(_)).then(|| lines.line(entry.1.start().to_usize()))
    });
    let mut visitor = Python {
        report: Report {
            path,
            reasons: LineReasons::new(&source, comments),
            // boring:reason[24] Retain at most one report per matching rule and operation in this file.
            findings: Vec::new(),
        },
        lines,
        // boring:reason[24] Resolve later references using one entry per visible import alias.
        aliases: BTreeMap::new(),
        // boring:reason[24] Resolve explicit string modes with one entry per visible literal binding.
        strings: BTreeMap::new(),
        silent: false,
        // boring:reason[24] Compare writes with active guards only, bounded by the current control-flow depth.
        checked: Vec::new(),
    };
    visitor.body(suite);
    let report = visitor.report;
    Ok(report.findings)
    // boring:reason[51] The file visitor must retain imports and discovered findings until the last statement.
}

// Branch checks and exception handlers are active only inside their respective suites.
struct Python<'a> {
    report: Report<'a>,
    lines: SourceLines,
    aliases: BTreeMap<String, String>,
    strings: BTreeMap<String, String>,
    silent: bool,
    checked: Vec<String>,
}

fn text(value: &Expr) -> Option<&str> {
    // Reject dynamic expressions instead of interpreting their source text.
    match value {
        // Only a literal can prove the requested mode or path.
        Expr::Constant(ast::ExprConstant {
            value: Constant::Str(value),
            ..
        }) => Some(value),
        // Computed values do not establish a literal mode.
        _ => None,
    }
}

fn arg<'a>(call: &'a ast::ExprCall, index: usize, key: &str) -> Option<&'a Expr> {
    call.args.get(index).or_else(|| {
        // Keyword calls can supply an argument without its positional slot.
        call.keywords
            .iter()
            .find(|kw| kw.arg.as_ref().is_some_and(|name| name == key))
            .map(|kw| &kw.value)
    })
}

fn receiver(call: &ast::ExprCall) -> Option<&Expr> {
    // Bound methods keep the target in the receiver.
    match call.func.as_ref() {
        // The attribute base supplies the method receiver.
        Expr::Attribute(attr) => Some(&attr.value),
        // Free functions take paths as arguments.
        _ => None,
    }
}

fn identity(expr: &Expr) -> Option<String> {
    // Compare stable names and attributes without evaluating calls or subscripts.
    match expr {
        // Local names are comparable within this scope.
        Expr::Name(name) => Some(name.id.to_string()),
        // Include the owner so unrelated fields do not match.
        Expr::Attribute(attr) => Some(format!("{}.{}", identity(&attr.value)?, attr.attr)),
        // Calls and subscriptions may select a different object each time.
        _ => None,
    }
}

impl Python<'_> {
    fn name(&self, expr: &Expr) -> String {
        // Resolve the leading import binding while preserving the rest of the qualified name.
        match expr {
            // Imported aliases can stand for modules or individual functions.
            Expr::Name(name) => self
                .aliases
                .get(name.id.as_str())
                .cloned()
                .unwrap_or_else(|| name.id.to_string()),
            // Preserve qualification when an alias names a module.
            Expr::Attribute(attr) => format!("{}.{}", self.name(&attr.value), attr.attr),
            // Computed dispatch has no directly visible function name.
            _ => String::new(),
        }
    }

    // boring:reason[50] RustPython consumes its statement vector in source order.
    fn body(&mut self, body: Vec<Stmt>) {
        // Process imports in lexical order and preserve the surrounding suite's bindings.
        let count = self.checked.len();
        // Imports and early exits affect following statements only.
        for stmt in body {
            // Remember an early-exit check only for the rest of this suite.
            // boring:reason[25] A terminating branch constrains the remaining statements in this suite.
            if let Stmt::If(node) = &stmt
                && node.orelse.is_empty()
                && matches!(
                    node.body.last(),
                    Some(Stmt::Return(_) | Stmt::Raise(_) | Stmt::Continue(_) | Stmt::Break(_))
                )
            {
                // Carry the predicate forward until this suite ends.
                self.guard(&node.test);
            }
            // RustPython consumes statements during traversal.
            self.visit_stmt(stmt);
        }
        self.checked.truncate(count);
    }

    // boring:reason[50] Transfer the owned body to the nested namespace visitor.
    fn nested(&mut self, body: Vec<Stmt>) {
        let outer = self.aliases.clone();
        let strings = self.strings.clone();
        let checked = std::mem::take(&mut self.checked);
        let silent = std::mem::take(&mut self.silent);
        self.body(body);
        self.aliases = outer;
        self.strings = strings;
        self.checked = checked;
        self.silent = silent;
    }

    fn literal<'s>(&'s self, value: &'s Expr) -> Option<&'s str> {
        // Reuse a known string binding only inside its lexical namespace.
        if let Expr::Name(name) = value {
            // A dynamic reassignment removes the literal from this table.
            return self.strings.get(name.id.as_str()).map(String::as_str);
        }
        text(value)
    }

    fn fallback(&self, expr: &Expr) -> bool {
        // Empty literals and implicit fallbacks can select the working directory.
        match expr {
            // An empty or dot string can select the current directory.
            Expr::Constant(_) | Expr::Name(_) => {
                // Resolve named literals before comparing the directory spelling.
                matches!(self.literal(expr), Some(EMPTY | DOT | CURRENT_DIR))
            }
            // An or expression can silently supply a default.
            // Other operators do not select the first truthy value.
            Expr::BoolOp(op) if op.op == ast::BoolOp::Or => {
                // The leading operand is the requested path.
                op.values
                    .iter()
                    .skip(FALLBACK_INDEX)
                    .any(|item| self.fallback(item))
            }
            // Only explicit fallback APIs reveal their default here.
            // The callee selects the fallback convention.
            Expr::Call(call) => match self.name(&call.func).as_str() {
                // These calls produce the current directory.
                PATHLIB_PATH_CWD | PATH_CWD | OS_GETCWD => true,
                // Environment lookups may return a caller-provided default.
                OS_GETENV | OS_ENVIRON_GET => {
                    // The key itself does not select the fallback.
                    arg(call, SECOND, DEFAULT_KEY).is_some_and(|value| self.fallback(value))
                }
                // Unknown calls do not prove a fallback.
                _ => false,
            },
            // Other expressions need value analysis.
            _ => false,
        }
    }

    fn guard(&mut self, test: &Expr) {
        // Only explicit path predicates supply evidence for the race heuristic.
        match test {
            // Negation retains the same path predicate.
            Expr::UnaryOp(op) => self.guard(&op.operand),
            // A Boolean chain may check several paths.
            Expr::BoolOp(op) => op.values.iter().for_each(|value| self.guard(value)),
            // A direct call can expose a known predicate.
            Expr::Call(call) => {
                // Resolve module aliases before classifying the call.
                let name = self.name(&call.func);
                // Functions and methods take the checked object in different positions.
                let path = match name.as_str() {
                    // Standard path functions receive a path argument.
                    OS_PATH_EXISTS | OS_PATH_ISFILE | OS_PATH_ISDIR | OS_ACCESS => {
                        // Account for both positional and keyword arguments.
                        arg(call, FIRST, PATH_KEY)
                    }
                    // Path methods query their receiver.
                    // Only existence and type checks are predicates here.
                    _ if name.ends_with(EXISTS)
                        || name.ends_with(IS_FILE)
                        || name.ends_with(IS_DIR) =>
                    {
                        // Keep the receiver identity for matching later mutations.
                        receiver(call)
                    }
                    // Other calls do not establish a path check.
                    _ => None,
                };
                self.checked.extend(path.and_then(identity));
            }
            // Ignore non-predicate expressions.
            _ => {}
        }
    }

    fn catches_io(&self, expr: &Expr) -> bool {
        // A tuple of exception classes catches any matching member.
        if let Expr::Tuple(tuple) = expr {
            // Any caught I/O class can silence failures.
            return tuple.elts.iter().any(|item| self.catches_io(item));
        }
        matches!(
            self.name(expr).as_str(),
            OSERROR
                | IOERROR
                | EXCEPTION
                | BASEEXCEPTION
                | FILENOTFOUNDERROR
                | PERMISSIONERROR
                | ISADIRECTORYERROR
                | NOTADIRECTORYERROR
        )
    }

    fn has_flag(&self, expr: &Expr, name: &str) -> bool {
        // Only literal bitwise unions supply positive flag evidence.
        match expr {
            // Flags combine through bitwise union.
            // Require union rather than testing or clearing a bit.
            Expr::BinOp(op) if op.op == ast::Operator::BitOr => {
                // An explicit flag on either side contributes to the result.
                self.has_flag(&op.left, name) || self.has_flag(&op.right, name)
            }
            // Resolve constants imported under a local alias.
            _ => self.name(expr) == name,
        }
    }

    fn operation(&mut self, call: &ast::ExprCall) {
        let name = self.name(&call.func);
        let method = name.rsplit(DOT).next().unwrap_or_default();
        let line = self.lines.line(call.start().to_usize());
        let first = call.args.first();
        // Path construction itself can erase the distinction between missing and current.
        if matches!(
            name.as_str(),
            PATH_CLASS | PATHLIB_PATH | PATHLIB_POSIXPATH | PATHLIB_WINDOWSPATH
        ) {
            // No argument or an empty fallback can point at the working directory.
            if first.is_none_or(|value| self.fallback(value)) {
                // Report the construction before a later call loses its origin.
                self.report.record(line, DEFAULT);
            }
            return;
        }
        let tree = name == SHUTIL_RMTREE;
        let delete = tree
            || matches!(name.as_str(), OS_REMOVE | OS_UNLINK | OS_RMDIR)
            || matches!(method, UNLINK | RMDIR);
        let rename =
            matches!(name.as_str(), OS_RENAME | OS_REPLACE | SHUTIL_MOVE) || method == RENAME;
        let replace = name == OS_REPLACE
            || method == REPLACE
                && receiver(call).is_some()
                && (call.args.len() == ONE_ARGUMENT
                    || call.args.is_empty() && arg(call, FIRST, TARGET).is_some());
        let direct_open = matches!(name.as_str(), OPEN | BUILTINS_OPEN | IO_OPEN);
        let mode = arg(call, usize::from(direct_open || name == TAR_OPEN), MODE)
            .filter(|_| name != OS_OPEN)
            .and_then(|value| self.literal(value));
        // A tar writer given an existing file object has no path to reopen.
        let supplied_handle = name == TAR_OPEN
            && (arg(call, FIRST, TAR_NAME).is_none() || arg(call, TAR_HANDLE, FILE_OBJECT).is_some_and(|value| {
                // A missing or unproven stream can leave the archive path active.
                self.name(value) == OPEN_STREAM || matches!(value, Expr::Call(factory) if matches!(self.name(&factory.func).as_str(), OPEN | IO_OPEN | BUILTINS_OPEN | MEMORY_BUFFER))
            }));
        let flags = arg(call, SECOND, FLAGS).filter(|_| name == OS_OPEN);
        let truncates = flags.is_some_and(|expr| self.has_flag(expr, OS_O_TRUNC));
        let creates = flags.is_some_and(|expr| self.has_flag(expr, OS_O_CREAT));
        let open = creates
            || truncates
            || method == OPEN
                && !supplied_handle
                && mode.is_some_and(|m| {
                    // A read-only mode cannot mutate a pre-existing file.
                    m.contains([TRUNCATING_MODE, APPEND_MODE, EXCLUSIVE_MODE, UPDATE_MODE])
                });
        let exclusive = flags.is_none() && open && mode.is_some_and(|m| m.contains(EXCLUSIVE_MODE))
            || flags.is_some_and(|expr| {
                // Exclusive creation requires both flags on the same call.
                creates && self.has_flag(expr, OS_O_EXCL)
            });
        let copy = matches!(name.as_str(), COPY | COPY_FILE | COPY_META);
        let overwrite = copy
            || truncates && !exclusive
            || rename
            || replace
            || matches!(method, WRITE_TEXT | WRITE_BYTES | TRUNCATE)
            || name == OS_TRUNCATE
            || open && mode.is_some_and(|m| m.contains(TRUNCATING_MODE));
        let write =
            overwrite || open || matches!(method, WRITE | WRITELINES | FLUSH | FSYNC | FDATASYNC);
        // Append modes also create absent paths. Existing-only descriptors omit O_CREAT.
        if creates && !exclusive
            || matches!(method, WRITE_TEXT | WRITE_BYTES)
            || open
                && flags.is_none()
                && mode.is_some_and(|m| m.contains([TRUNCATING_MODE, APPEND_MODE]))
        {
            // A prior path check cannot replace exclusive creation.
            self.report.record(line, MIXED_CREATE);
        }
        // Recursive traversal has its own independent prohibition.
        if tree {
            // Error handling cannot confer ownership of a directory.
            self.report.record(line, TREE);
        }
        let ignored = tree
            && arg(call, SECOND, IGNORE_ERRORS).is_some_and(
                |flag| matches!(flag,Expr::Constant(value) if value.value==Constant::Bool(true)),
            );
        // A handler can hide failures even when ignore_errors is false.
        if ignored || delete && self.silent {
            // Record a single failure regardless of overlapping suppression.
            self.report.record(line, DELETE_ERROR);
        }
        // Truncation and replacement both threaten existing data.
        if overwrite {
            // Keep overwrite separate from any suppressed write error.
            self.report.record(line, OVERWRITE);
        }
        // Only active handlers can swallow this failure.
        if write && self.silent {
            // Highlight the write inside the protected suite.
            self.report.record(line, WRITE_ERROR);
        }
        // Read-only and unrelated operations have no mutation target.
        if !(delete || overwrite || open) {
            // Avoid comparing unrelated path-like arguments.
            return;
        }
        let target =
            // Free functions receive paths as arguments.
            if tree || direct_open || name.starts_with(OS) || name.starts_with(SHUTIL) {
                // Use the declared keyword if the caller omits the positional path.
                arg(
                    call,
                    FIRST,
                    // Built-in open names its path argument file.
                    if direct_open {
                        // Look up the file argument independently of mode.
                        FILE
                    // Rename APIs distinguish source from destination.
                    } else if rename || replace || copy {
                        // The source mapping can also disappear.
                        SRC
                    // Other path functions share the path keyword.
                    } else {
                        // Use the explicit path for deletion or creation.
                        PATH_KEY
                    },
                )
            // Bound methods already carry the path.
            } else {
                // Do not confuse payload data with the target.
                receiver(call)
            };
        let destination = (rename || replace || copy)
            .then(|| {
                // The destination index differs for bound methods.
                arg(
                    call,
                    usize::from(name.starts_with(OS) || name.starts_with(SHUTIL)),
                    // Module functions accept dst as a keyword.
                    if name.starts_with(OS) || name.starts_with(SHUTIL) {
                        // Use the standard destination parameter.
                        DST
                    // Path methods call their argument target.
                    } else {
                        // Keep the destination separate from the receiver.
                        TARGET
                    },
                )
            })
            .flatten();
        let paths = target.into_iter().chain(destination);
        // Check both operands before reporting a single operation.
        if paths.clone().any(|value| self.fallback(value)) {
            // An implicit working directory can affect either operand.
            self.report.record(line, DEFAULT);
        }
        // Only non-exclusive operations can rely on a stale absence check.
        if !exclusive
            && paths
                .filter_map(identity)
                .any(|key| self.checked.contains(&key))
        {
            // Match actual path expressions against active guards.
            self.report.record(line, REOPEN);
        }
    }
}

// Apply a pending name update only after visiting its right-hand side.
struct Binding {
    name: String,
    value: Option<String>,
}

impl Visitor for Python<'_> {
    fn visit_stmt(&mut self, node: Stmt) {
        // The right hand side sees the old value until assignment completes.
        let binding = match &node {
            // A single name has unambiguous literal provenance.
            // Require a single target so an unpacked element cannot inherit the whole value.
            Stmt::Assign(assign) if assign.targets.len() == ONE_ARGUMENT => {
                // Unpacking does not preserve a string as a single value.
                assign
                    .targets
                    .first()
                    .and_then(identity)
                    .map(|name| Binding {
                        name,
                        value: self.literal(&assign.value).map(str::to_owned),
                    })
            }
            // Typed mode constants use the same value semantics.
            Stmt::AnnAssign(assign) => identity(&assign.target).map(|name| Binding {
                name,
                value: assign
                    .value
                    .as_deref()
                    .and_then(|value| self.literal(value))
                    .map(str::to_owned),
            }),
            // Other statements leave direct literal bindings unchanged.
            _ => None,
        };
        self.generic_visit_stmt(node);
        // Delay the update until nested operations in the initializer have been checked.
        if let Some(binding) = binding {
            // Rebinding invalidates a previously proven file context.
            if self
                .aliases
                .get(&binding.name)
                .is_some_and(|source| source == OPEN_STREAM)
            {
                // Further writes must consider that this value can now be None.
                self.aliases.remove(&binding.name);
            }
            // Separate a new literal from loss of a previously known mode.
            if let Some(value) = binding.value {
                // Preserve the exact spelling of the mode for subsequent calls.
                self.strings.insert(binding.name, value);
            // A nonliteral assignment invalidates the old mode.
            } else {
                // Do not report a stale truncation after rebinding.
                self.strings.remove(&binding.name);
            }
        }
    }

    fn visit_keyword(&mut self, item: ast::Keyword) {
        // RustPython's default visitor omits keyword values, including nested callbacks.
        self.visit_expr(item.value);
    }

    fn visit_stmt_import(&mut self, node: ast::StmtImport) {
        // A single import can bind multiple aliases.
        for item in node.names {
            // boring:reason[25] Unrenamed modules already carry their original names.
            if let Some(alias) = item.asname {
                // Keep the canonical module for subsequent calls.
                self.aliases
                    .insert(alias.to_string(), item.name.to_string());
            }
        }
    }
    fn visit_stmt_import_from(&mut self, node: ast::StmtImportFrom) {
        // Relative imports without a module have no standard namespace.
        if let Some(module) = node.module {
            // Each imported member can have its own alias.
            for item in node.names {
                // Record the fully qualified imported member.
                self.aliases.insert(
                    item.asname.as_ref().unwrap_or(&item.name).to_string(),
                    format!("{module}.{}", item.name),
                );
            }
        }
    }
    fn visit_stmt_function_def(&mut self, node: ast::StmtFunctionDef) {
        self.nested(node.body);
    }
    fn visit_stmt_async_function_def(&mut self, node: ast::StmtAsyncFunctionDef) {
        self.nested(node.body);
    }
    fn visit_stmt_class_def(&mut self, node: ast::StmtClassDef) {
        self.nested(node.body);
    }
    fn visit_match_case(&mut self, node: ast::MatchCase) {
        // A rejected match guard may still execute calls.
        if let Some(test) = node.guard {
            // Inspect the condition before entering its body.
            self.visit_expr(*test);
        }
        self.body(node.body);
    }
    fn visit_stmt_if(&mut self, node: ast::StmtIf) {
        let count = self.checked.len();
        self.guard(&node.test);
        self.visit_expr(*node.test);
        self.body(node.body);
        self.body(node.orelse);
        self.checked.truncate(count);
    }
    fn visit_stmt_try(&mut self, node: ast::StmtTry) {
        let outer = self.silent;
        self.silent |= node.handlers.iter().any(|handler| {
            // Inspect the handler independently of the guarded body.
            let ast::ExceptHandler::ExceptHandler(handler) = handler;
            matches!(handler.body.as_slice(), [Stmt::Pass(_)])
                && handler
                    .type_
                    .as_ref()
                    .is_none_or(|kind| self.catches_io(kind))
        });
        self.body(node.body);
        self.silent = outer;
        // Handlers run outside the try body they protect.
        for handler in node.handlers {
            // An enclosing handler may still suppress their errors.
            self.visit_excepthandler(handler);
        }
        self.body(node.orelse);
        self.body(node.finalbody);
    }
    fn visit_stmt_with(&mut self, node: ast::StmtWith) {
        let outer = self.silent;
        // boring:reason[24] Restore aliases after leaving this suite, bounded by visible imports.
        let aliases = self.aliases.clone();
        // Context managers enter from left to right.
        for item in node.items {
            // boring:reason[25] Only an active suppressor for filesystem errors changes the failure policy.
            if let Expr::Call(call) = &item.context_expr
                && self.name(&call.func) == CONTEXTLIB_SUPPRESS
                && call.args.iter().any(|kind| self.catches_io(kind))
            {
                // Preserve suppression for subsequent managers and the body.
                self.silent = true;
            }
            // A context binding is established only after its opener has been checked.
            let stream = matches!(&item.context_expr, Expr::Call(factory) if matches!(self.name(&factory.func).as_str(), OPEN | IO_OPEN | BUILTINS_OPEN | MEMORY_BUFFER));
            self.visit_expr(item.context_expr);
            // Only a simple binding proves the origin for subsequent archive calls.
            // boring:reason[25] Only verified standard library factories qualify as stream sources.
            if let Some(binding) = item.optional_vars.as_deref().and_then(identity) {
                // A different context manager can shadow an earlier stream.
                self.aliases.remove(&binding);
                // boring:reason[25] Only known file contexts establish stream identity.
                if stream {
                    // Limit this evidence to the active suite.
                    self.aliases.insert(binding, OPEN_STREAM.into());
                }
            }
        }
        self.body(node.body);
        self.aliases = aliases;
        self.silent = outer;
    }
    fn visit_expr_bool_op(&mut self, node: ast::ExprBoolOp) {
        let current=node.values.iter().skip(FALLBACK_INDEX).any(|value|{
            // Only explicit directory calls count outside a path argument.
            matches!(value,Expr::Call(call) if matches!(self.name(&call.func).as_str(),PATHLIB_PATH_CWD|PATH_CWD|OS_GETCWD))
        });
        // Boolean or may substitute a working directory for a missing path.
        if node.op == ast::BoolOp::Or && current {
            // Report the expression where the substitution occurs.
            self.report
                .record(self.lines.line(node.start().to_usize()), DEFAULT);
        }
        self.generic_visit_expr_bool_op(node);
    }
    fn visit_expr_call(&mut self, node: ast::ExprCall) {
        self.operation(&node);
        self.generic_visit_expr_call(node);
    }
}
#[cfg(test)]
mod test_support_for_scan;
#[cfg(test)]
mod tests_for_arg;
#[cfg(test)]
mod tests_for_body;
#[cfg(test)]
mod tests_for_catches_io;
#[cfg(test)]
mod tests_for_fallback;
#[cfg(test)]
mod tests_for_guard;
#[cfg(test)]
mod tests_for_has_flag;
#[cfg(test)]
mod tests_for_identity;
#[cfg(test)]
mod tests_for_literal;
#[cfg(test)]
mod tests_for_name;
#[cfg(test)]
mod tests_for_nested;
#[cfg(test)]
mod tests_for_operation;
#[cfg(test)]
mod tests_for_receiver;
#[cfg(test)]
mod tests_for_scan;
#[cfg(test)]
mod tests_for_text;
#[cfg(test)]
mod tests_for_visit_expr_bool_op;
#[cfg(test)]
mod tests_for_visit_expr_call;
#[cfg(test)]
mod tests_for_visit_keyword;
#[cfg(test)]
mod tests_for_visit_match_case;
#[cfg(test)]
mod tests_for_visit_stmt;
#[cfg(test)]
mod tests_for_visit_stmt_async_function_def;
#[cfg(test)]
mod tests_for_visit_stmt_class_def;
#[cfg(test)]
mod tests_for_visit_stmt_function_def;
#[cfg(test)]
mod tests_for_visit_stmt_if;
#[cfg(test)]
mod tests_for_visit_stmt_import;
#[cfg(test)]
mod tests_for_visit_stmt_import_from;
#[cfg(test)]
mod tests_for_visit_stmt_try;
#[cfg(test)]
mod tests_for_visit_stmt_with;
