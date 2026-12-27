//! An unselected item separates a comment from the candidate.
use super::test_support_for_check_intent_comments::*;
const SOURCE: &str = "// explains function\nfn f() {}\nstruct Next;";
const EXPECTED: &[usize] = &[3];
const TYPES: &[&str] = &["struct"];
#[test]
fn an_unselected_item_separates_a_comment_from_the_candidate() {
    check(SOURCE, &boundaries(TYPES), EXPECTED);
}
proptest::proptest! {
    #[test]
    fn preceding_documentation_is_not_inherited(count in 1..8usize){
        let code="/// Owned by the previous item.\nstruct A;\n".repeat(count)+"struct Undocumented;";
        check(&code,&boundaries(TYPES),&[2*count+1]);
    }
}
