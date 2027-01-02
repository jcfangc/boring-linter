//! Query dispatch must preserve scope validation before opening Git.
use super::{ExemptionCommand, run_exemption};
use clap::Parser;
// boring:reason[69] Clap requires a Parser root to exercise the exact flattened production argument group in isolation.
#[derive(Parser)]
struct Request {
    #[command(flatten)]
    action: ExemptionCommand,
}
const PROG: &str = "exempt";
const SELECT: &str = "explain";
const RULE: &str = "6";
const FILE: &str = "--file";
const UP: &str = "../outside.rs";
#[test]
fn traversal_cannot_enter_the_writer() {
    let args = Request::try_parse_from([PROG, SELECT, RULE, FILE, UP]).unwrap();
    assert!(run_exemption(args.action).is_err());
}
proptest::proptest! {
 #[test]
 fn missing_reason_never_enters_the_writer(n in 1..110u16){
  let args=Request::try_parse_from([PROG,&n.to_string(),FILE,UP]).unwrap();
  proptest::prop_assert!(run_exemption(args.action).is_err());
 }
}
