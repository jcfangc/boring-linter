//! theme: subprocess
//! Preserve Python statement evidence for rule 20 while Ruff owns name resolution.
use rustpython_ast::Visitor;
use rustpython_parser::{
    Parse,
    ast::{self, Constant, Expr, Ranged, Stmt},
};
use std::{io, path::Path};

const CHECK: &str = "check";
const RETURN_CODE: &str = "check_returncode";
const HIDDEN: &str = "_heck";
const NEWLINE: char = '\n';
const BOM: char = '\u{feff}';
const SINGLE: usize = 1;
const HASH: char = '#';

// An annotation and a plain assignment expose the same pair of expressions.
struct Binding<'a> {
    target: &'a Expr,
    value: &'a Expr,
}

// A pending assignment can be discharged only by the following statement in its suite.
struct Pending {
    result: ast::Identifier,
    keyword: usize,
    end: usize,
    column: usize,
}

// Each edit preserves byte offsets, so nested calls can be visited in any expression order.
struct Probe {
    source: String,
    pending: Option<Pending>,
    masked: usize,
}

pub(super) fn mask_unchecked(source: &str, file: &Path) -> io::Result<Option<String>> {
    // Missing keywords are already visible to PLW1510.
    if !source.contains(CHECK) {
        // Keep scripts without candidate keywords in the native batch.
        return Ok(None);
    }
    let clean = source.strip_prefix(BOM).unwrap_or(source);
    let suite = ast::Suite::parse(clean, &file.to_string_lossy())
        .map_err(|error| io::Error::other(format!("{}: {error}", file.display())))?;
    let mut probe = Probe {
        source: clean.to_owned(),
        pending: None,
        masked: usize::default(),
    };
    // Statement visits inside compound suites use the same pending assignment.
    for statement in suite {
        // Visit in source order so the next statement can confirm a deferred check.
        probe.visit_stmt(statement);
    }
    Ok((probe.masked != usize::default()).then_some(probe.source))
    // boring:reason[51] The final statement may still mask an unchecked result.
}

impl Visitor for Probe {
    // boring:reason[50] RustPython transfers ownership of each statement to its visitor.
    fn visit_stmt(&mut self, node: Stmt) {
        // A new statement consumes the previous candidate even when it does not verify it.
        if let Some(previous) = self.pending.take()
            && let Stmt::Expr(statement) = &node
            && let Expr::Call(call) = statement.value.as_ref()
            && let Expr::Attribute(method) = call.func.as_ref()
            && method.attr.as_str() == RETURN_CODE
            && matches!(method.value.as_ref(), Expr::Name(name) if name.id == previous.result)
            && call.args.is_empty()
            && call.keywords.is_empty()
        {
            // An intervening else, except or finally header ends the original suite.
            let gap = &self.source[previous.end..node.start().to_usize()];
            let indent = self.source[..node.start().to_usize()]
                .rsplit(NEWLINE)
                .next()
                .unwrap_or_default();
            // Accept only line breaks, blank lines and comments between the two statements.
            if indent.len() == previous.column
                && gap.contains(NEWLINE)
                && gap
                    .lines()
                    .map(str::trim)
                    .all(|line| line.is_empty() || line.starts_with(HASH))
            {
                // Restore only the matching assignment, leaving nested calls independent.
                self.masked -= SINGLE;
                self.source
                    .replace_range(previous.keyword..previous.keyword + CHECK.len(), CHECK);
            }
        }
        // Extract a single binding and the complete right-hand expression together.
        let assignment = match &node {
            // A single name identifies exactly the result to be validated.
            Stmt::Assign(stmt) => stmt
                .targets
                .first()
                .filter(|_| stmt.targets.len() == SINGLE)
                .map(|target| Binding {
                    target,
                    value: stmt.value.as_ref(),
                }),
            // An annotation does not change the identity of the assigned result.
            Stmt::AnnAssign(stmt) => stmt.value.as_deref().map(|value| Binding {
                target: stmt.target.as_ref(),
                value,
            }),
            // Expressions and unpacking cannot establish an independent result name.
            _ => None,
        };
        // Only a direct assignment with literal False permits deferred failure propagation.
        if let Some(Binding {
            target: Expr::Name(name),
            value: Expr::Call(call),
        }) = assignment
            && let Some(keyword) = call
                .keywords
                .iter()
                .find(|kw| kw.arg.as_deref() == Some(CHECK))
            && matches!(&keyword.value,Expr::Constant(c) if c.value==Constant::Bool(false))
        {
            // The next statement must name this exact binding.
            self.pending = Some(Pending {
                result: name.id.clone(),
                keyword: keyword.start().to_usize(),
                end: node.end().to_usize(),
                column: self.source[..node.start().to_usize()]
                    .rsplit(NEWLINE)
                    .next()
                    .unwrap_or_default()
                    .len(),
            });
        }
        self.generic_visit_stmt(node);
    }

    // boring:reason[50] The owned keyword is passed down by the consuming RustPython visitor.
    fn visit_keyword(&mut self, node: ast::Keyword) {
        // Hide only the keyword token, preserving line numbers and every import binding.
        if node.arg.as_deref() == Some(CHECK)
            && !matches!(&node.value, Expr::Constant(c) if c.value==Constant::Bool(true))
        {
            // Ruff then reports only calls it resolves to the standard library.
            let start = node.start().to_usize();
            self.source
                .replace_range(start..start + CHECK.len(), HIDDEN);
            self.masked += SINGLE;
        }
        self.visit_expr(node.value);
    }
}

#[cfg(test)]
mod tests_for_mask_unchecked;

#[cfg(test)]
mod tests_for_visit_stmt;

#[cfg(test)]
mod tests_for_visit_keyword;
