use super::*;
const FILE: &str = "type_cart.rs";
const INPUT: &str = "struct Cart;\nmod impls_for_cart {}\n#[cfg(test)] mod tests_for_cart {}";
#[test]
fn report_both_children_in_source_order() {
    let rows = check_type_layout(Path::new(FILE), INPUT).unwrap();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].rule, "RUST_IMPL_MODULE");
    assert_eq!(rows[0].line, 2);
    assert_eq!(rows[1].rule, "RUST_TEST_MODULE");
    assert_eq!(rows[1].line, 3);
}
proptest::proptest! {
    #[test]
    fn unrelated_file_does_not_require_valid_rust(name in "other_[a-z]{1,8}") {
        let path = format!("{name}.rs");
        assert!(check_type_layout(Path::new(&path), "fn (").unwrap().is_empty());
    }
}

#[test]
fn type_prefixed_non_rust_file_needs_no_parser() {
    const NOTE: &str = "type_cart.md";
    const TEXT: &str = "# Cart ownership";
    assert!(check_type_layout(Path::new(NOTE), TEXT).unwrap().is_empty());
}
