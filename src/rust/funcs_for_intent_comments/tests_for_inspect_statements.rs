//! A local item ends the preceding gap without consuming the first executable boundary.
use super::test_support_for_check_intent_comments::*;
const DEPTH: usize = 1;
const SOURCE: &str = "fn run(){\n// declares a type\nstruct Local;\nwork();\n}";
const EXPECTED: &[usize] = &[4];
#[test]
fn comments_before_local_items_do_not_explain_work() {
    check(SOURCE, &braces(DEPTH), EXPECTED);
}
proptest::proptest! {
    #[test]
    fn only_first_executable_statement_uses_brace_signal(items in 0..8usize,statements in 1..8usize){
        let body="const _: () = ();\n".repeat(items)+&"work();\n".repeat(statements);
        let source=format!("fn run(){{\n{body}}}");
        check(&source,&braces(1),&[items+2]);
    }
}
