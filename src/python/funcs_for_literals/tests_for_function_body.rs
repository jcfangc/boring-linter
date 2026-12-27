//! Method does not inherit class imports.
use super::test_support_for_review_literals::check;

#[test]
fn method_does_not_inherit_class_imports() {
    const SOURCE: &str =
        "class C:\n    from typing import Final\n    def f(self):\n        local: Final = 1";
    const EXPECTED: &[usize] = &[4];
    check(SOURCE, EXPECTED);
}

proptest::proptest! {
    #[test]
    fn parameters_do_not_shadow_the_defining_scope(name in "Alias[a-z]{0,8}") {
        check(&format!("from typing import Final as {name}\ndef f({name}):\n    x: {name} = 1\ny: {name} = 2"), &[3]);
    }
}
