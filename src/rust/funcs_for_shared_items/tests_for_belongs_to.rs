//! Canonical ownership requires a direct file module under the target entry.
use super::test_support_for_check_shared_items::*;
use super::*;
const ENTRY: &str = "src/lib.rs";
const NAME: &str = "consts";
const WRONG: &str = "src/child/consts.rs";
const LINE: usize = 1;
const USERS: usize = 2;

#[test]
fn nested_namesake_cannot_own_a_crate_constant() {
    let owner = ModuleRange {
        root_child: true,
        name: NAME,
        ..range(Path::new(WRONG), LINE)
    };
    let sharing = Sharing {
        owner: &owner,
        line: LINE,
        count: USERS,
    };
    assert!(!sharing.belongs_to(Path::new(ENTRY), NAME));
}

proptest::proptest! {
    #[test]
    fn name_and_depth_must_match(
        root_child in proptest::bool::ANY,
        correct in proptest::bool::ANY,
    ) {
        let name = if correct { NAME } else { "other" };
        let owner = ModuleRange {
            root_child,
            name,
            ..range(Path::new("src/consts.rs"), LINE)
        };
        let sharing = Sharing {
            owner: &owner,
            line: LINE,
            count: USERS,
        };
        assert_eq!(
            sharing.belongs_to(Path::new(ENTRY), NAME),
            root_child && correct
        );
    }
}
