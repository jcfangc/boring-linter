use super::test_support_for_review_string_matches::verify;
const SOURCE: &str =
    "fn f(){match s {\"a\"|\"b\" if flag=>\nmatch t {\"x\"|\"y\"=>(),_=>()},_=>()}}";
const LIMIT: usize = 2;
const EXPECTED: &[usize] = &[2];

#[test]
fn guarded_outer_arm_is_not_counted() {
    verify(SOURCE, LIMIT, EXPECTED);
}

proptest::proptest! {
    #[test]
    fn inner_match_cannot_complete_outer_set(name in "[a-z]{1,9}") {
        let source = format!("fn f(){{match s {{\"{name}\"=>match t {{\"x_{name}\"=>(),_=>()}},_=>()}}}}");
        verify(&source, 2, &[]);
    }
}
