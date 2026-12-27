//! Only a direct package import can bypass analyzer resolution.
use super::test_support_for_check_shared_items::*;
use super::*;
const CRATE: &str = "errors";
const NESTED: &str = "use errors::other::Error;";

#[test]
fn nested_module_is_not_the_package_export() {
    assert!(!imports_thiserror(
        &import(NESTED),
        &syn::parse_quote!(Error),
        &BTreeSet::from([CRATE.into()]),
        false
    ));
}

proptest::proptest! {
    #[test]
    fn grouped_imports_require_the_declared_alias(
        name in "Fail[a-z]{1,8}",
        declared in proptest::bool::ANY,
    ) {
        let tree = import(&format!("use errors::{{Error as {name}, Other}};"));
        let packages = BTreeSet::from([if declared {
            CRATE.into()
        } else {
            "unrelated".into()
        }]);
        assert_eq!(
            imports_thiserror(&tree, &syn::parse_str(&name).unwrap(), &packages, false),
            declared
        );
        assert!(!imports_thiserror(
            &tree,
            &syn::parse_quote!(Other),
            &packages,
            false
        ));
    }
}
