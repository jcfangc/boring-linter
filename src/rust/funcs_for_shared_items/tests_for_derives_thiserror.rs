//! Derive resolution supports direct Cargo aliases and genuine local re-exports.
use super::test_support_for_check_shared_items::*;
use super::*;
const ALIAS: &str = "failures";
const DOC: &str = "use failures::Error as Fail; #[derive(Fail)] struct Broken;";

#[test]
fn renamed_import_needs_no_round_trip() {
    let file = source(DOC);
    let items = &file.items;
    let declaration = items.types.first().unwrap();
    let package = Thiserror::discover(&[package(ALIAS)]);
    assert!(derives_thiserror(&file, &declaration.derives, &package, &mut scripted([])).unwrap());
}

proptest::proptest! {
    #[test]
    fn local_dependency_does_not_include_sibling_paths(suffix in "[a-z]{0,6}") {
        let dep = CargoDependency {
            path: Some("/repo/lib".into()),
            ..package(ALIAS)
        };
        let package = Thiserror::discover(&[dep]);
        let uri = format!("file:///repo/lib{suffix}/src/lib.rs");
        let result = derives_thiserror(
            &source(""),
            &[syn::parse_quote!(other::Error)],
            &package,
            &mut scripted([target(&uri, 1, 2)]),
        )
        .unwrap();
        assert_eq!(result, suffix.is_empty());
    }
}
