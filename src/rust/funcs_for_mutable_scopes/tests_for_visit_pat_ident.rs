const SOURCE: &str = "fn f(){let x=&mut y;}";
const EXPECTED_LINES: &[usize] = &[];
use super::test_support_for_review_mutable_scopes::verify;
#[test]
fn borrow_is_not_mutable_binding() {
    verify(SOURCE, EXPECTED_LINES);
}
proptest::proptest! {
    #[test]
    fn visit_pat_ident_tracks_generated_names(name in "item_[a-z]{1,8}") {
        let source = format!("fn f() {{let (mut {name},y)=pair;}}");
        verify(&source, &[1]);
    }
}
