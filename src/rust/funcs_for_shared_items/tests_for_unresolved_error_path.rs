//! Offline resolution needs either an absolute standard path or a resolved parent.
use super::test_support_for_check_shared_items::*;
use super::*;

#[test]
fn bare_error_without_an_import_is_not_standard() {
    assert!(
        !unresolved_error_path(&source(""), &syn::parse_quote!(Error), &mut scripted([])).unwrap()
    );
}

proptest::proptest! {
    #[test]
    fn absolute_std_and_core_are_unambiguous(
        root in proptest::sample::select(&["std", "core", "other"]),
        standard in proptest::bool::ANY,
    ) {
        let path = syn::parse_str(&format!("::{root}::error::Error")).unwrap();
        let parent = if standard {
            "file:///library/core/src/error.rs"
        } else {
            "file:///local/error.rs"
        };
        let result =
            unresolved_error_path(&source(""), &path, &mut scripted([target(parent, 0, 0)]))
                .unwrap();
        assert_eq!(result, root != "other" || standard);
    }
}
