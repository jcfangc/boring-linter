//! Methods start at their own depth.
use super::test_support_for_check_intent_comments::*;
const SOURCE: &str = "impl Service {\n fn run(){\n start();\n { more(); }\n }\n}";
const EXPECTED: &[usize] = &[4];
const DEPTH: usize = 2;
#[test]
fn methods_start_at_their_own_depth() {
    check(SOURCE, &braces(DEPTH), EXPECTED);
}
proptest::proptest! {
    #[test]
    fn method_documentation_does_not_cover_inner_logic(documented in proptest::bool::ANY){
        let note=if documented{"// validate\n"}else{""};
        let code=format!("impl S {{\n/// method\nfn run(){{\n{{\n{note}validate();\n}}\n}}\n}}");
        let expected:&[usize]=if documented{&[]}else{&[5]};
        check(&code,&braces(2),expected);
    }
}
