use super::test_support_for_check_control_comments::verify;
const SOURCE: &str = "fn f(){let x=1;}";
const EXPECTED: &[usize] = &[];
#[test]
fn ordinary_let_has_no_alternative() {
    verify(SOURCE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn refutable_let_needs_reason(name in "item_[a-z]{1,8}") {
        let source = format!("fn f(){{\nlet Some({name})=next() else {{return;}};}}");
        verify(&source, &[2]);
    }
}
