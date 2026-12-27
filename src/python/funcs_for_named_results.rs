//! theme: named_results
//! Check fixed tuple returns on module functions and direct methods, including nested classes.

use super::source_lines::{SourceLines, normalize};
use std::path::Path;

use rustpython_parser::ast::{Constant, Expr, Ranged, Stmt, Suite};
use rustpython_parser::{Parse, ParseError};

use crate::{Diagnostic, Severity};

const INPUT: &str = "<python source>";
const MODULE: &str = "";
const CODE: &str = "PYTHON_RESULT_TUPLE";
const REMEDY: &str = "Use a named type if the returned items form one business result.";
const BUILTIN: &str = "tuple";
const TYPING: &str = "typing";
const TUPLE: &str = "Tuple";
const UNPACK: &str = "Unpack";
const MINIMUM: usize = 2;

pub fn check_result_tuples<'a>(
    path: &'a Path,
    source: &str,
) -> Result<Vec<Diagnostic<'a>>, ParseError> {
    let source = normalize(source);
    let suite = Suite::parse(&source, INPUT)?;
    let mut scan = Scan {
        path,
        line_starts: SourceLines::new(&source),
        // boring:reason[24] Accumulate at most one finding per declared signature for the CLI report.
        findings: Vec::new(),
    };
    scan.suite(&suite, MODULE);
    Ok(scan.findings)
    // boring:reason[51] The traversal gathers all module and class findings before transferring the buffer.
}

// Each signature shares the normalized file’s line index.
struct Scan<'a> {
    path: &'a Path,
    line_starts: SourceLines,
    findings: Vec<Diagnostic<'a>>,
}

impl Scan<'_> {
    fn suite(&mut self, suite: &[Stmt], prefix: &str) {
        // Inspect declarations directly owned by this namespace.
        for statement in suite {
            // boring:reason[25] Only class declarations open another API namespace.
            match statement {
                // Module functions and methods use the same annotation syntax.
                Stmt::FunctionDef(function) => {
                    // Stop before entering the function body.
                    self.signature(prefix, function.name.as_str(), function.returns.as_deref());
                }
                // An async return annotation describes the awaited value.
                Stmt::AsyncFunctionDef(function) => {
                    // Use the declared return type without inferring a coroutine wrapper.
                    self.signature(prefix, function.name.as_str(), function.returns.as_deref());
                }
                // Inner classes retain their fully qualified owner.
                Stmt::ClassDef(class) => {
                    // Only descendants receive the extra class prefix.
                    self.suite(&class.body, &format!("{prefix}{}.", class.name));
                }
                // Conditional declarations are outside the direct API surface.
                _ => {}
            }
        }
    }

    // boring:reason[50] The optional annotation is a Copy view of the parsed signature.
    fn signature(&mut self, prefix: &str, name: &str, annotation: Option<&Expr>) {
        // A missing annotation provides no tuple evidence.
        let Some(annotation) = annotation else {
            // Annotation coverage has its own rule.
            return;
        };
        // Match only explicitly declared fixed positional results.
        let Some(arity) = fixed_tuple_arity(annotation) else {
            // Named and variable-length results require no finding.
            return;
        };
        let offset = annotation.range().start().to_usize();
        self.findings.push(Diagnostic {
            rule: CODE,
            path: self.path,
            line: self.line_starts.line(offset),
            severity: Severity::Review,
            cause: format!(
                "Function {prefix}{name} declares a return tuple with {arity} positional items."
            ),
            remedy: REMEDY,
            exemption_reason: None,
        });
    }
}

fn fixed_tuple_arity(annotation: &Expr) -> Option<usize> {
    // Inspect type arguments without resolving aliases or string annotations.
    let Expr::Subscript(annotation) = annotation else {
        // Bare names provide no positional arity.
        return None;
    };
    // Reject a single type argument even if it is itself a tuple type.
    let Expr::Tuple(items) = annotation.slice.as_ref() else {
        // The outer result has no list of positions.
        return None;
    };
    // Match only the documented builtin and qualified forms.
    let is_tuple = match annotation.value.as_ref() {
        // Builtin generic syntax.
        Expr::Name(name) => name.id.as_str() == BUILTIN,
        // The capitalized name must come from the literal typing path.
        Expr::Attribute(attribute) => {
            // A different module may define an unrelated Tuple type.
            attribute.attr.as_str() == TUPLE
                && matches!(attribute.value.as_ref(), Expr::Name(name) if name.id.as_str() == TYPING)
        }
        // More complex type expressions are unresolved.
        _ => false,
    };
    let count = items.elts.len();
    (is_tuple && count >= MINIMUM && !items.elts.iter().any(is_variable_slot)).then_some(count)
}

fn is_variable_slot(item: &Expr) -> bool {
    // Only unpacking at the outer result level changes its arity.
    match item {
        // Homogeneous variable-length tuple.
        Expr::Constant(value) => value.value == Constant::Ellipsis,
        // Modern type-variable tuple expansion.
        Expr::Starred(_) => true,
        // Older annotations may use an explicit Unpack wrapper.
        Expr::Subscript(value) => {
            // An imported or qualified Unpack leaves the number of positions unknown.
            match value.value.as_ref() {
                // Direct import.
                Expr::Name(name) => name.id.as_str() == UNPACK,
                // Qualified import.
                Expr::Attribute(attribute) => attribute.attr.as_str() == UNPACK,
                // Other subscriptions are one slot.
                _ => false,
            }
        }
        // An ordinary annotation contributes exactly one position.
        _ => false,
    }
}
#[cfg(test)]
mod test_support_for_check_result_tuples;
#[cfg(test)]
mod tests_for_check_result_tuples;
#[cfg(test)]
mod tests_for_fixed_tuple_arity;
#[cfg(test)]
mod tests_for_is_variable_slot;
#[cfg(test)]
mod tests_for_signature;
#[cfg(test)]
mod tests_for_suite;
