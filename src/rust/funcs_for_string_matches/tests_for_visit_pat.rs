use super::test_support_for_review_string_matches::verify;
const SOURCE: &str = "fn f(){match s {v @ (\"a\"|\"b\")=>(),_=>()}}";
const LIMIT: usize = 2;
const EXPECTED: &[usize] = &[1];

#[test]
fn explicit_binding_and_parentheses() {
    verify(SOURCE, LIMIT, EXPECTED);
}

proptest::proptest! {
    #[test]
    fn byte_strings_do_not_count(name in "[a-z]{1,9}") {
        let source = format!("fn f(){{match s {{b\"{name}\"|b\"x_{name}\"=>(),_=>()}}}}");
        verify(&source, 2, &[]);
    }
}
