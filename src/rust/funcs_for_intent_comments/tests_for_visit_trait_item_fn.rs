//! Required methods have no body to check.
use super::test_support_for_check_intent_comments::*;
const SOURCE: &str = "trait T { fn required();\nfn provided(){\n{ work(); }\n} }";
const EXPECTED: &[usize] = &[3];
const DEPTH: usize = 2;
#[test]
fn required_methods_have_no_body_to_check() {
    check(SOURCE, &braces(DEPTH), EXPECTED);
}
proptest::proptest! {
    #[test]
    fn only_default_bodies_supply_executable_statements(count in 0..8usize){
        let code="trait T {\n".to_owned()+&"fn required();\n".repeat(count)+"fn provided(){ work(); }\n}";
        check(&code,&braces(1),&[count+2]);
    }
}
