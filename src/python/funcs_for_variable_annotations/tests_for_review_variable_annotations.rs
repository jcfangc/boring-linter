use super::test_support_for_review_variable_annotations::verify;
const SOURCE: &str = "﻿# header\r\nx=1\r\n";
const EXPECTED: &[usize] = &[2];
#[test]
fn bom_and_crlf_preserve_lines() {
    verify(SOURCE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn first_use_is_reported_once(name in "item_[a-z]{1,8}") {
        let source = format!("{name}=0\n{name}=1\n");
        verify(&source, &[1]);
    }
}
