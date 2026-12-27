//! Only a verified historical input map can justify per-file advice.
use super::test_support_for_stale::historical;
use super::*;
const NESTING: u16 = 6;
const SOURCE: &str = "src/rust.rs";
const OLD: &str = "old";

#[test]
fn changed_shared_detector_triggers_structural_advice() {
    let prior = {
        // Simulate an older release with the same policy and a different shared detector.
        let mut evidence = snapshot(NESTING);
        *evidence.get_mut(SOURCE).unwrap() = OLD.into();
        evidence
    }; // boring:reason[51] Freeze the historical input map immediately after replacing the detector digest.
    let verified = historical(NESTING, &prior);
    let diff = changes(&verified);
    assert!(diff.shared);
    assert!(diff.entries.unwrap().first().unwrap().contains("changed"));
    let edited = Exemption {
        inputs: snapshot(NESTING),
        ..verified
    };
    assert!(changes(&edited).entries.is_none());
}

proptest::proptest! {
    #[test]
    fn added_and_removed_inputs_are_reported_once(index in 0..RULES.len(), retired in "retired/[a-z]{1,15}") {
        let number = RULES[index].number;
        let mut evidence = snapshot(number);
        assert!(evidence.remove("Cargo.toml + Cargo.lock").is_some());
        evidence.insert(retired.clone(), OLD.into());
        let diff = changes(&historical(number, &evidence)).entries.unwrap();
        assert_eq!(diff.len(), 2);
        assert!(diff[0].contains("added"));
        assert!(diff[1].contains(&retired) && diff[1].contains("removed"));
    }
}
