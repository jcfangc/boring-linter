//! Traversal resumes the surrounding module and keeps physical line numbers.
use super::{LineReasons, collect};
use std::path::Path;
const PATH: &str = "tests/databases.rs";
const EXTERNAL: &str = "mod external; fn helper() {}";
#[test]
fn external_modules_are_not_read_from_disk() {
    let file = syn::parse_file(EXTERNAL).unwrap();
    let reasons = LineReasons::new(EXTERNAL, std::iter::empty());
    let mut findings = Default::default();
    collect(&file.items, Path::new(PATH), &reasons, &mut findings);
    assert!(findings.is_empty());
    // boring:reason[51] The visitor borrows the result until all declarations have been checked.
}
proptest::proptest! {
    #[test]
    fn each_sibling_and_nested_test_is_seen_once(depth in 0..12usize) {
        let source=format!("{}#[test] fn inner() {{}}\n{}","#[test] fn before() {} mod nested {\n".repeat(depth),"} #[test] fn after() {}\n".repeat(depth));
        let file=syn::parse_file(&source).unwrap();
        let reasons=LineReasons::new(&source,std::iter::empty());
        let mut findings=Vec::new();
        collect(&file.items,Path::new(PATH),&reasons,&mut findings);
        assert!(findings.iter().map(|d|d.line).eq((1..=depth*2+1).rev()));
    }
}
