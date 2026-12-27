//! Relative imports do not prove typing identity.
use super::test_support_for_review_literals::check;

#[test]
fn relative_imports_do_not_prove_typing_identity() {
    const SOURCE: &str = "from .typing import Final\nx: Final = 1";
    const EXPECTED: &[usize] = &[2];
    check(SOURCE, EXPECTED);
}

proptest::proptest! {
    #[test]
    fn wildcards_invalidate_visible_aliases(name in "Alias[a-z]{0,8}") {
        check(&format!("from typing import Final as {name}\nfrom other import *\nx: {name} = 2"), &[3]);
    }
}
