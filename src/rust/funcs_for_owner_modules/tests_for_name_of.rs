//! Repair hints identify the full path from the crate root.
use super::test_support_for_crate_modules::*;
const ROOT: usize = 0;

#[test]
fn root_has_no_extra_separator() {
    assert_eq!(tree().name_of(ROOT), "crate");
}

proptest::proptest! {
    #[test]
    fn reports_outermost_names_first(names in proptest::collection::vec("[a-z]{1,8}", 1..16)) {
        let mut graph = tree();
        let leaf = names
            .iter()
            .fold(ROOT, |parent, name| append(&mut graph, parent, name));
        assert_eq!(graph.name_of(leaf), format!("crate::{}", names.join("::")));
    }
}
