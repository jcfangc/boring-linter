//! Construct a mutation site with an optional Rust call location.
use super::*;
pub(super) fn source(
    // boring:reason[50] The Copy line number is stored in the returned site.
    inline: Option<usize>,
    reasons: &boring_linter::general::LineReasons,
) -> Site<'static, '_> {
    const SQL: &str = "src/databases/mutation/apples/save.sql";
    const RUST: &str = "src/databases/mutation/apples/save.rs";
    // Both sources share an operation stem.
    let path = if inline.is_some() {
        // An inline location points to the Rust call.
        Path::new(RUST)
    // Standalone statements keep their SQL line numbers.
    } else {
        // Keep the same stem as the Rust companion.
        Path::new(SQL)
    };
    Site {
        path,
        inline,
        reasons,
    }
}
