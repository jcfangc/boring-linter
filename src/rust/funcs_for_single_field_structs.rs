//! theme: single_field_structs
//! Check a struct declaration with one visible field.

use std::path::Path;

use crate::{Diagnostic, Severity, general::LineReasons};
use syn::spanned::Spanned;

const RULE: u16 = 69;
const SINGLE: usize = 1;
const CODE: &str = "RUST_SINGLE_FIELD_STRUCT";
pub const WRAPPER_REQUIREMENT: &str = crate::rule_requirements::requirements(RULE);

pub(super) fn review<'a>(
    path: &'a Path,
    reasons: &LineReasons,
    item: &syn::ItemStruct,
) -> Option<Diagnostic<'a>> {
    let line = item.span().start().line;
    let keyword = item.struct_token;
    let declaration = keyword.span.start().line;
    // A reason can precede the first attribute or the struct itself.
    if item.fields.len() == SINGLE
        && !reasons.contains(line, RULE)
        && !reasons.contains(declaration, RULE)
    {
        // Use the first attribute as the review location when present.
        return Some(Diagnostic {
            rule: CODE,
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
#[cfg(test)]
mod tests_for_review;
