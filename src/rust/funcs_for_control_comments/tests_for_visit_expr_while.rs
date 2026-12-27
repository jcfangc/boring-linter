use super::test_support_for_check_control_comments::verify;
const SOURCE: &str = "fn f(){while {if active {} true} {}}";
const EXPECTED: &[usize] = &[1, 1];
#[test]
fn condition_is_visited() {
    verify(SOURCE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn while_let_counts_once(name in "item_[a-z]{1,8}") {
        let source = format!("fn f(){{\nwhile let Some({name})=next() {{}}}}");
        verify(&source, &[2]);
    }
}
