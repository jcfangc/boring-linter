//! Local items do not consume the first executable position.
use super::test_support_for_check_intent_comments::*;
const SOURCE: &str = "fn f(){\n{\nconst N: usize=1;\nwork(N);\n}\n}";
const EXPECTED: &[usize] = &[4];
const DEPTH: usize = 2;
#[test]
fn local_items_do_not_consume_the_first_executable_position() {
    check(SOURCE, &braces(DEPTH), EXPECTED);
}
proptest::proptest! {
    #[test]
    fn overlapping_brace_and_keyword_signals_report_one_line(depth in 1..9usize){
        let config=super::IntentBoundaries{keywords:vec!["let".into()],..braces(depth+1)};
        let source=format!("fn f(){{\n{}let x = 2;\n{} }}","{\n".repeat(depth),"}".repeat(depth));
        let expected=depth+2;
        check(&source,&config,&[expected]);
    }
}
