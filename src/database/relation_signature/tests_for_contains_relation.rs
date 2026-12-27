use super::{test_support_for_operation::*, *};
#[test]
fn bounded_schema_names_are_indivisible() {
    let example = Example::default();
    assert!(!contains_relation(
        "inventory.apples__orders",
        example.declared
    ));
    assert!(contains_relation("库存.苹果__orders", "库存.苹果"));
    assert!(contains_relation("a___b", "_b"));
}

proptest::proptest! {
    #[test]
    fn embedded_substrings_do_not_count(name in "[a-z]{1,10}") {
        assert!(!contains_relation(&format!("x{name}__z{name}y"), &name));
        assert!(contains_relation(&format!("x__{name}__z"), &name));
    }
}
