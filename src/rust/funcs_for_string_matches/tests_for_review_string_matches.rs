use super::test_support_for_review_string_matches::verify;
const SOURCE: &str = "fn f(){match s {\"a\"|\"\\x61\"=>(),_=>()}}";
const LIMIT: usize = 2;
const EXPECTED: &[usize] = &[];

#[test]
fn decode_before_deduplication() {
    verify(SOURCE, LIMIT, EXPECTED);
}

proptest::proptest! {
    #[test]
    fn distinct_values_meet_minimum(name in "[a-z]{1,9}") {
        let source = format!("fn f(){{match s {{\"{name}\"|\"other_{name}\"=>(),_=>()}}}}");
        verify(&source, 2, &[1]);
    }
}
