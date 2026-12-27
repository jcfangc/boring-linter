//! Function body is the first level.
use super::test_support_for_check_intent_comments::*;
const SOURCE: &str = "fn f(){\n    start();\n    { work(); }\n}";
const EXPECTED: &[usize] = &[3];
const DEPTH: usize = 2;
#[test]
fn function_body_is_the_first_level() {
    check(SOURCE, &braces(DEPTH), EXPECTED);
}
proptest::proptest! {
    #[test]
    fn only_body_threshold_one_covers_flat_functions(n in 1..6usize){
        let expected:&[usize]=if n==1{&[2]}else{&[]};
        check("async fn run(){\nwork();\n}",&braces(n),expected);
    }
}
