//! Exception filter and handler body both execute.
use super::test_support_for_review_literals::check;

#[test]
fn exception_filter_and_handler_body_both_execute() {
    const SOURCE: &str = "try: pass\nexcept factory(1):\n    handle(2)";
    const EXPECTED: &[usize] = &[2, 3];
    check(SOURCE, EXPECTED);
}

proptest::proptest! {
    #[test]
    fn exception_names_replace_imports(name in "Alias[a-z]{0,8}") {
        check(&format!("from typing import Final as {name}\ntry: pass\nexcept Exception as {name}:\n    x: {name} = 1"), &[4]);
    }
}
