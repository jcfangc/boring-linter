use super::test_support_for_check_control_comments::verify;
const SOURCE: &str = "fn f(){\n// Require both flags.\nif x { if y {} }}";
const EXPECTED: &[usize] = &[3];
#[test]
fn one_comment_per_condition() {
    verify(SOURCE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn nested_conditions_remain_visible(name in "item_[a-z]{1,8}") {
        let source = format!("fn f(){{if {name} {{\nif ready {{}} }}}}");
        verify(&source, &[1, 2]);
    }
}
