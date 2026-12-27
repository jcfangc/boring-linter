//! Check the call shape that selects SQLx automatic database management.
use std::path::Path;

use syn::{Item, ItemFn, ext::IdentExt, spanned::Spanned};

use super::{DatabaseTestReview, test_modules::test_attribute};
use crate::{Diagnostic, Severity, general::LineReasons, rust::line_comments};

const RULE: u16 = 96;
const CODE: &str = "SQLX_TEST_DATABASE";
const DATABASE_DIR: &str = "tests/databases";
const MIGRATION_DIR: &str = "tests/migrations";
const DATABASE_TARGET: &str = "tests/databases.rs";
const MIGRATION_TARGET: &str = "tests/migrations.rs";
const SQLX: &str = "sqlx";

fn database_test(path: &Path) -> bool {
    // Match complete path components in root and workspace member test suites.
    path.ancestors()
        .any(|base| base.ends_with(DATABASE_DIR) || base.ends_with(MIGRATION_DIR))
        || path.ends_with(DATABASE_TARGET)
        || path.ends_with(MIGRATION_TARGET)
}

fn requests_database(f: &ItemFn) -> bool {
    // SQLx dispatches by arity. The compiler resolves aliases and checks the TestFn types.
    let signature = &f.sig;
    signature.asyncness.is_some()
        && !signature.inputs.is_empty()
        && signature
            .inputs
            .iter()
            .all(|arg| matches!(arg, syn::FnArg::Typed(_)))
        && f.attrs.iter().any(|attr| {
            // test_attribute already requires a complete supported path ending in test.
            let segments = &attr.path().segments;
            test_attribute(attr)
                && segments
                    .first()
                    .is_some_and(|head| head.ident.unraw() == SQLX)
        })
}

impl DatabaseTestReview {
    /// Review declared database tests in either a working-tree or a staged source.
    pub fn isolation<'a>(path: &'a Path, source: &str) -> syn::Result<Vec<Diagnostic<'a>>> {
        // boring:reason[24] The source review API returns one owned entry per failing declaration.
        let mut findings = Vec::new();
        // Unit tests and unrelated integration suites do not need a database.
        if !database_test(path) {
            // Avoid parsing unrelated sources as database tests.
            return Ok(findings);
        }
        let file = syn::parse_file(source)?;
        // boring:reason[26] The comment scanner supplies line and text, while LineReasons reads text from the snapshot.
        let reasons = LineReasons::new(source, line_comments(source).map(|(line, _)| line));
        collect(&file.items, path, &reasons, &mut findings);
        Ok(findings)
        // boring:reason[51] The visitor appends all file diagnostics before the vector moves to the caller.
    }
}

fn collect<'a>(
    items: &[Item],
    path: &'a Path,
    reasons: &LineReasons,
    findings: &mut Vec<Diagnostic<'a>>,
) {
    // boring:reason[24] Retain one iterator per active module to avoid copying every sibling onto the traversal stack.
    let mut pending = vec![items.iter()];
    // Inline test modules share the file's line numbers and reasons.
    while let Some(current) = pending.last_mut() {
        // boring:reason[25] Resume the parent only after every declaration in this module has been inspected.
        let Some(item) = current.next_back() else {
            // The completed module cannot yield another test.
            pending.pop();
            continue;
        };
        // boring:reason[25] Inline modules extend the traversal, while external ones have separate snapshots.
        if let Item::Mod(module) = item {
            // boring:reason[26] syn represents inline bodies as the brace token and the contained declarations.
            pending.extend(module.content.as_ref().map(|(_, children)| children.iter()));
            continue;
        }
        // boring:reason[25] Only function declarations can request a SQLx database.
        let Item::Fn(f) = item else {
            // Types and imports carry no test signature.
            continue;
        };
        let signature = &f.sig;
        let line = signature.fn_token.span().start().line;
        // boring:reason[25] A local reason covers only the test starting at this attribute or signature.
        if !f.attrs.iter().any(test_attribute)
            || requests_database(f)
            || reasons.contains(f.span().start().line, RULE)
            || reasons.contains(line, RULE)
        {
            // Helpers, parameterized SQLx tests and explained exceptions need no diagnostic.
            continue;
        }
        findings.push(Diagnostic {
            rule: CODE,
            path,
            line,
            severity: Severity::Review,
            cause: format!(
                "Test {} has no explicit parameterized #[sqlx::test] database request.",
                signature.ident
            ),
            remedy: crate::rule_requirements::requirements(RULE),
            exemption_reason: None,
        });
    }
    // boring:reason[51] Each nested module must be popped before the suspended parent can resume.
}

#[cfg(test)]
mod tests_for_collect;
#[cfg(test)]
mod tests_for_database_test;
#[cfg(test)]
mod tests_for_isolation;
#[cfg(test)]
mod tests_for_requests_database;
