use super::test_support_for_check_control_comments::verify;
const SOURCE: &str = "﻿// Exit on failure.\nfn f(){if fail {}}";
const EXPECTED: &[usize] = &[];
#[test]
fn bom_does_not_hide_explanation() {
    verify(SOURCE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn raw_strings_cannot_explain(name in "item_[a-z]{1,8}") {
        let source = format!("fn f(){{let s=r#\"\n// {name}\n\"#;\nif ready {{}}}}");
        verify(&source, &[4]);
    }
}
