use super::test_support_for_check_control_comments::verify;
const SOURCE: &str = "fn f(){match never {}}";
const EXPECTED: &[usize] = &[1];
#[test]
fn empty_match_is_decision() {
    verify(SOURCE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn arms_need_independent_reasons(name in "item_[a-z]{1,8}") {
        let source = format!("fn f(){{\n// Match every case.\nmatch {name} {{\n_=>()}}}}");
        verify(&source, &[4]);
    }
}
