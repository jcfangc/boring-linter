//! Custom keywords ignore raw identifier calls.
use super::test_support_for_check_intent_comments::*;
const SOURCE: &str = "fn f(){ r#return();\n    return;\n}";
const EXPECTED: &[usize] = &[2];
const KEYS: &[&str] = &["return"];
#[test]
fn custom_keywords_ignore_raw_identifier_calls() {
    check(SOURCE, &boundaries(KEYS), EXPECTED);
}
proptest::proptest! {
    #[test]
    fn configured_subset_only_reports_requested_categories(include in proptest::bool::ANY){
        let config=if include{boundaries(&["enum","trait"])}else{boundaries(&["trait"])};
        let expected:&[usize]=if include{&[2,3]}else{&[3]};
        check("struct S;\nenum E {}\nunsafe trait T {}",&config,expected);
    }
}
