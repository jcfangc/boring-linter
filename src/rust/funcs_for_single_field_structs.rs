//! Check a struct declaration with one visible field.

use std::path::Path;

use crate::{Diagnostic, Severity, general::LineReasons};
use syn::spanned::Spanned;

pub const WRAPPER_REQUIREMENT: &str = crate::rule_requirements::requirements(69);

pub(super) fn review<'a>(
    path: &'a Path,
    reasons: &LineReasons,
    item: &syn::ItemStruct,
) -> Option<Diagnostic<'a>> {
    let line = item.span().start().line;
    let declaration = item.struct_token.span.start().line;
    if item.fields.len() == 1 && !reasons.contains(line, 69) && !reasons.contains(declaration, 69) {
        return Some(Diagnostic {
            rule: "RUST_SINGLE_FIELD_STRUCT",
            path,
            line,
            severity: Severity::Review,
            cause: format!("Struct {} declares exactly one field.", item.ident),
            remedy: WRAPPER_REQUIREMENT,
            exemption_reason: None,
        });
    }
    None
}
