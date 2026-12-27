//! Class keywords and bases execute outside the body.
use super::test_support_for_review_literals::check;

#[test]
fn class_keywords_and_bases_execute_outside_the_body() {
    const SOURCE: &str = "class C(factory(2), flag=3):\n    LIMIT = 4";
    const EXPECTED: &[usize] = &[1, 1];
    check(SOURCE, EXPECTED);
}

proptest::proptest! {
    #[test]
    fn class_local_shadowing_ends_at_the_class_boundary(name in "Alias[a-z]{0,8}") {
        check(&format!("from typing import Final as {name}\nclass C:\n    {name} = other\n    x: {name} = 3\ny: {name} = 5"), &[4]);
    }
}
