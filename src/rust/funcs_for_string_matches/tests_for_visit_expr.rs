use super::test_support_for_review_string_matches::verify;
const SOURCE: &str =
    "fn f(){match s {Tag::<{\nmatch \"s\" {\"a\"|\"b\"=>1,_=>0}}>::Value=>(),_=>()}}";
const LIMIT: usize = 2;
const EXPECTED: &[usize] = &[2];

#[test]
fn generic_argument_match_stays_independent() {
    verify(SOURCE, LIMIT, EXPECTED);
}

proptest::proptest! {
    #[test]
    fn ignore_expression_literals(name in "[a-z]{1,9}") {
        let source = format!("fn f(){{match s {{Tag::<{{len(\"{name}\")}}>::Value=>(),_=>()}}}}");
        verify(&source, 2, &[]);
    }
}
