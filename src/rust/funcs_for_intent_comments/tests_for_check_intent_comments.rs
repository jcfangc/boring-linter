//! Preserve physical source coordinates after removing file prefixes.
use super::test_support_for_check_intent_comments::*;
const TYPES: &[&str] = &["struct"];
const SOURCE: &str = "\u{feff}#!/usr/bin/env rust-script\r\nstruct 名称;";
const LINES: &[usize] = &[2];
#[test]
fn bom_and_shebang_retain_original_lines() {
    check(SOURCE, &boundaries(TYPES), LINES);
}
proptest::proptest! {
    #[test]
    fn shebang_adds_exactly_one_line(n in 0..16usize,bom in proptest::bool::ANY){
        let prefix=if bom{"\u{feff}"}else{""};
        let source=format!("{prefix}#!/bin/example\n{}struct Item;","\n".repeat(n));
        check(&source,&boundaries(TYPES),&[n+2]);
    }
}
