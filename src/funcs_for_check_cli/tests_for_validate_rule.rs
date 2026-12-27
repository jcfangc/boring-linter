//! A full index is sufficient for migration history but not the Cargo test graph.
use super::*;
#[test]
fn distinguish_index_history_from_worktree_only_checks() {
    assert!(validate_rule(80, true, false).is_ok());
    assert!(validate_rule(80, true, true).is_err());
    assert!(validate_rule(92, true, false).is_err());
    assert!(validate_rule(92, false, false).is_ok());
    assert!(validate_rule(u16::MAX, false, false).is_err());
}
proptest::proptest! {
    #[test]
    fn syntax_rules_accept_both_snapshots(staged in proptest::bool::ANY, partial in proptest::bool::ANY,number in 22..=26u16){
        assert!(validate_rule(number,staged,partial).is_ok());
    }
}
