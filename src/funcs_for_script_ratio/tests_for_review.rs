//! Rounding must never decide whether a share exceeds its limit.
use super::*;
#[test]
fn tiny_excess_and_empty_totals() {
    assert!(review(50001, 49999, 50).finding.is_some());
    assert!(!review(0, 0, 0).applicable);
    assert!(review(u64::MAX, u64::MAX, 50).finding.is_none());
}
proptest::proptest! {
    #[test]
    fn exact_boundary_is_inclusive(limit in 0..=100u8,scale in 1..10000u64){
        let shell=u64::from(limit)*scale;
        let python=u64::from(100-limit)*scale;
        assert!(review(shell,python,limit).finding.is_none());
        if python>0{
            assert!(review(shell+1,python-1,limit).finding.is_some());
        }
    }
}
