//! Crate documentation does not cover a declaration.
use super::test_support_for_check_intent_comments::*;
const SOURCE: &str = "//! crate explanation\nstruct A;";
const EXPECTED: &[usize] = &[2];
const TYPES: &[&str] = &["struct"];
#[test]
fn crate_documentation_does_not_cover_a_declaration() {
    check(SOURCE, &boundaries(TYPES), EXPECTED);
}
proptest::proptest! {
    #[test]
    fn inner_attributes_shift_the_candidate_line(n in 0..8usize){
        let source="#![allow(dead_code)]\n".repeat(n)+"struct Owner;";
        check(&source,&boundaries(TYPES),&[n+1]);
    }
}
