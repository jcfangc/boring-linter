const SOURCE: &str = "#! /* space */ [allow(dead_code)] fn f(){let mut x=1;}";
const EXPECTED_LINES: &[usize] = &[1];
use super::test_support_for_review_mutable_scopes::verify;
#[test]
fn inner_attribute_with_trivia() {
    verify(SOURCE, EXPECTED_LINES);
}
proptest::proptest! {
    #[test]
    fn review_mutable_scopes_tracks_generated_names(name in "item_[a-z]{1,8}") {
        let source = format!("﻿#!/usr/bin/rust-script\r\nfn {name}() {{ let mut 量=1;\r\n}}");
        verify(&source, &[3]);
    }
}
