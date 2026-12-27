//! Findings preserve positions before local and lock approvals are evaluated.
use super::*;
const RULE: &str = "RUST_BORROW_PARAMETER";
const FILE: &str = "take.rs";
const LINE: usize = 7;
#[test]
fn by_value_message_calls_out_copy() {
    let row = finding(Path::new(FILE), LINE, RULE);
    assert!(row.remedy.contains("Copy"));
    assert!(matches!(row.severity, Severity::Review));
}
proptest::proptest! {
    #[test]
    fn location_round_trips(name in "[a-z]+", line in 1..10000usize){
        let row=finding(Path::new(&name),line,RULE);
        assert_eq!(row.path,Path::new(&name));
        assert_eq!(row.line,line);
        assert_eq!(row.rule,RULE);
    }
}
