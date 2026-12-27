use super::test_support_for_check_control_comments::verify;
const SOURCE: &str = "fn f(){for x in xs {}}";
const EXPECTED: &[usize] = &[1];
#[test]
fn for_requires_comment() {
    verify(SOURCE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn explained_for(name in "item_[a-z]{1,8}") {
        let source = format!("fn f(){{\n// Process pending jobs.\nfor {name} in jobs {{}}}}");
        verify(&source, &[]);
    }
}
