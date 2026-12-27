//! Nested function does not inherit enclosing depth.
use super::test_support_for_check_intent_comments::*;
const SOURCE: &str = "fn outer(){\n    fn inner(){ run(); }\n    { next(); }\n}";
const EXPECTED: &[usize] = &[3];
const DEPTH: usize = 2;
#[test]
fn nested_function_does_not_inherit_enclosing_depth() {
    check(SOURCE, &braces(DEPTH), EXPECTED);
}
proptest::proptest! {
    #[test]
    fn outer_depth_returns_after_a_local_function(n in 0..8usize){
        let inner="fn inner(){ run(); }";
        let source=format!("fn outer(){{\n{}{}{}\n{{ tail(); }}\n}}","{".repeat(n),inner,"}".repeat(n));
        let expected:&[usize]=if n>1{&[2,3]}else{&[3]};
        check(&source,&braces(2),expected);
    }
}
