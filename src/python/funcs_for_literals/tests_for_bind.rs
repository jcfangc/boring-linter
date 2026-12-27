//! Reimport restores an invalidated binding.
use super::test_support_for_review_literals::check;

#[test]
fn reimport_restores_an_invalidated_binding() {
    const SOURCE: &str = "from typing import Final\nFinal = object\nx: Final = 1\nfrom typing import Final\ny: Final = 2";
    const EXPECTED: &[usize] = &[3];
    check(SOURCE, EXPECTED);
}

proptest::proptest! {
    #[test]
    fn only_rebound_names_lose_their_identity(name in "Alias[a-z]{0,8}") {
        check(&format!("from typing import Final, Final as {name}\n{name} = other\nx: Final = 1\ny: {name} = 2"), &[4]);
    }
}
