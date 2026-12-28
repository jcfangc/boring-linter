//! The report selector limits declaration sites without hiding other consumers.
pub mod cli;

use cli::Fixture;

const CASE: &str = "unselected-consumers";
const DECLARATION: &str = "src/lib.rs";
const CONSUMER: &str = "src/right.rs";
const ONE_USER: &str = "pub fn limit() -> usize { 0 }";
const SELECT: &[&str] = &[cli::RULE_FLAG, "46", DECLARATION];

#[test]
#[ignore = "requires rust-analyzer and rust-src"]
fn selected_owner_counts_unselected_consumers() {
    let project = Fixture::from_project(CASE);
    let rows = project.check_json(SELECT, cli::FINDINGS);
    assert_eq!(Fixture::sites(&rows), [cli::site(46, 1)]);
    assert_eq!(rows[0]["path"], DECLARATION);
    assert!(rows[0]["cause"].as_str().unwrap().contains("2 modules"));

    // Removing one use leaves the constant private to a single consumer.
    project.revise(CONSUMER, ONE_USER);
    assert!(project.check_json(SELECT, 0).is_empty());
}
