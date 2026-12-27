//! Trailing text does not describe the next declaration.
use super::test_support_for_check_intent_comments::*;
const SOURCE: &str = "struct A; // ending\nstruct B;";
const EXPECTED: &[usize] = &[1, 2];
const TYPES: &[&str] = &["struct"];
#[test]
fn trailing_text_does_not_describe_the_next_declaration() {
    check(SOURCE, &boundaries(TYPES), EXPECTED);
}
proptest::proptest! {
    #[test]
    fn separate_line_can_explain_the_next_item(documented in proptest::bool::ANY){
        let gap=if documented{"\n// next declaration\n"}else{" // previous declaration\n"};
        let source=format!("struct A;{gap}struct B;");
        let expected:&[usize]=if documented{&[1]}else{&[1,2]};
        check(&source,&boundaries(TYPES),expected);
    }
}
