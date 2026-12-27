//! Recover the module introducing a direct or renamed Error binding.
use super::test_support_for_check_shared_items::*;
use super::*;
const GROUP: &str = "use std::{fmt::Display, error::{Error as Fail}};";

#[test]
fn grouped_alias_retains_the_module_token() {
    let tree = import(GROUP);
    assert_eq!(
        error_import(&tree, &syn::parse_quote!(Fail), None).unwrap(),
        "error"
    );
    assert!(error_import(&tree, &syn::parse_quote!(Error), None).is_none());
}

proptest::proptest! {
    #[test]
    fn grouped_renames_match_exactly(name in "Fault[a-z]{1,8}") {
        let tree = import(&format!(
            "use local::outer::{{Error as {name}, Something}};"
        ));
        let alias = syn::parse_str(&name).unwrap();
        assert_eq!(error_import(&tree, &alias, None).unwrap(), "outer");
        assert!(error_import(&tree, &syn::parse_quote!(Something), None).is_none());
    }
}
