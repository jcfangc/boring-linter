//! Declaration prefixes can contain qualifiers and ABI strings.
use super::starts_with_keyword;
const FN: &str = "fn";
#[test]
fn raw_identifier_is_not_a_keyword() {
    assert!(!starts_with_keyword("r#fn".parse().unwrap(), &[FN.into()]));
    assert!(starts_with_keyword(
        "unsafe extern \"C\" fn work() {}".parse().unwrap(),
        &[FN.into()]
    ));
}
proptest::proptest! {
    #[test]
    fn a_later_keyword_in_a_macro_body_cannot_trigger(name in "m[a-z]{1,8}"){
        let text=format!("{name}!(fn run());");
        proptest::prop_assert!(!starts_with_keyword(text.parse().unwrap(),&[FN.into()]));
    }
}
