//! Same line does not imply changed indentation.
use super::test_support_for_check_intent_comments::*;
const SOURCE: &str = "fn f(){ a(); b(); }";
const EXPECTED: &[usize] = &[];
use super::IntentBoundaries;
#[test]
fn same_line_does_not_imply_changed_indentation() {
    check(
        SOURCE,
        &IntentBoundaries {
            indentation: true,
            ..boundaries(&[])
        },
        EXPECTED,
    );
}
proptest::proptest! {
    #[test]
    fn only_changed_levels_at_threshold_are_selected(left in 0..5usize,right in 0..5usize){
        let config=IntentBoundaries{indentation:true,..boundaries(&[])};
        let source=format!("fn f(){{\n{}a();\n{}b();\n}}","    ".repeat(left),"    ".repeat(right));
        let expected:&[usize]=if left!=right && right>=2{&[3]}else{&[]};
        check(&source,&config,expected);
    }
}
