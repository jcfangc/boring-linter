use super::test_support_for_check_control_comments::verify;
const SOURCE: &str = "fn f(){if x {} else {\n    // Stop processing.\n    if done {} }}";
const EXPECTED: &[usize] = &[1, 3];
#[test]
fn fallback_comment_is_consumed() {
    verify(SOURCE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn chain_is_visited_once(name in "item_[a-z]{1,8}") {
        let source = format!("fn f(){{if {name} {{}}\nelse if ready {{}}\nelse {{}}}}");
        verify(&source, &[1, 2, 3]);
    }
}
