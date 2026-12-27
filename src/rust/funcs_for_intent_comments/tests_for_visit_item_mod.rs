//! Module documentation does not cover its first item.
use super::test_support_for_check_intent_comments::*;
const SOURCE: &str = "/// external boundary\nmod m {\n    struct Undocumented;\n}";
const EXPECTED: &[usize] = &[3];
const TYPES: &[&str] = &["struct"];
#[test]
fn module_documentation_does_not_cover_its_first_item() {
    check(SOURCE, &boundaries(TYPES), EXPECTED);
}
proptest::proptest! {
    #[test]
    fn nested_inline_modules_retain_physical_lines(depth in 1..10usize){
        let source="mod nested {\n".repeat(depth)+"struct Inner;\n"+&"}".repeat(depth);
        check(&source,&boundaries(TYPES),&[depth+1]);
    }
}
