//! Check the call shape that selects SQLx automatic database management.
use std::path::Path;

use syn::{Item, ItemFn, ext::IdentExt, spanned::Spanned};

use super::{DatabaseTestReview, test_modules::test_attribute};
use crate::{Diagnostic, Severity, general::LineReasons, rust::line_comments};

const RULE: u16 = 96;

fn database_test(path: &Path) -> bool {
    // Match complete path components in root and workspace member test suites.
    path.ancestors()
        .any(|base| base.ends_with("tests/databases") || base.ends_with("tests/migrations"))
        || path.ends_with("tests/databases.rs")
        || path.ends_with("tests/migrations.rs")
}

fn requests_database(f: &ItemFn) -> bool {
    // SQLx dispatches by arity. The compiler resolves aliases and checks the TestFn types.
    f.sig.asyncness.is_some()
        && !f.sig.inputs.is_empty()
        && f.sig
            .inputs
            .iter()
            .all(|arg| matches!(arg, syn::FnArg::Typed(_)))
        && f.attrs.iter().any(|attr| {
            test_attribute(attr)
                && attr.path().segments.len() == 2
                && attr.path().segments[0].ident.unraw() == "sqlx"
        })
}

impl DatabaseTestReview {
    /// Review declared database tests in either a working-tree or a staged source.
    pub fn isolation<'a>(path: &'a Path, source: &str) -> syn::Result<Vec<Diagnostic<'a>>> {
        let mut findings = Vec::new();
        // Unit tests and unrelated integration suites do not need a database.
        if !database_test(path) {
            return Ok(findings);
        }
        let file = syn::parse_file(source)?;
        let reasons = LineReasons::new(source, line_comments(source).map(|(line, _)| line));
        collect(&file.items, path, &reasons, &mut findings);
        Ok(findings)
    }
}

fn collect<'a>(
    items: &[Item],
    path: &'a Path,
    reasons: &LineReasons,
    findings: &mut Vec<Diagnostic<'a>>,
) {
    let mut pending = items.iter().collect::<Vec<_>>();
    // Inline test modules share the file's line numbers and reasons.
    while let Some(item) = pending.pop() {
        // External modules are checked separately in their own snapshots.
        if let Item::Mod(module) = item
            && let Some((_, children)) = &module.content
        {
            pending.extend(children);
        }
        // Helpers do not claim to be tests.
        let Item::Fn(f) = item else { continue };
        let line = f.sig.fn_token.span.start().line;
        // A local exception covers this declaration only.
        if !f.attrs.iter().any(test_attribute)
            || requests_database(f)
            || reasons.contains(f.span().start().line, RULE)
            || reasons.contains(line, RULE)
        {
            continue;
        }
        findings.push(Diagnostic {
            rule: "SQLX_TEST_DATABASE",
            path,
            line,
            severity: Severity::Review,
            cause: format!(
                "Test {} has no explicit parameterized #[sqlx::test] database request.",
                f.sig.ident
            ),
            remedy: crate::rule_requirements::requirements(RULE),
            exemption_reason: None,
        });
    }
}
