//! A rule selector alone does not imply an SQLx dependency.
use super::*;
#[test]
fn implicit_checks_follow_the_dependency() {
    assert!(enabled(true, &[]));
    assert!(!enabled(false, &[97]));
}
proptest::proptest! {
    #[test]
    fn unrelated_selectors_cannot_start_the_runner(number in 1..97u16,sqlx in proptest::bool::ANY){
        assert!(!enabled(sqlx,&[number]));
        assert_eq!(enabled(sqlx,&[number,97]),sqlx);
    }
}
