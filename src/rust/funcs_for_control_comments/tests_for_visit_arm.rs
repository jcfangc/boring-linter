use super::test_support_for_check_control_comments::verify;
const SOURCE: &str = "fn f(){match x {\n// Accept valid values.\nx if valid=>()}}";
const EXPECTED: &[usize] = &[1, 3];
#[test]
fn guard_is_independent() {
    verify(SOURCE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn guard_location_is_preserved(name in "item_[a-z]{1,8}") {
        let source = format!("fn f(){{match x {{\n{name}\nif ready => ()}}}}");
        verify(&source, &[1, 2, 3]);
    }
}
