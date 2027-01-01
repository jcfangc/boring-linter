//! Invalid combinations must fail before spawning project tools.
use super::*;
const SOURCE: &str = "one.rs";
const PYTEST_WITH_CONCURRENCY: &[u16] = &[29, 92];
const WORKTREE: bool = false;

#[test]
fn reject_concurrency_with_file_selectors_even_if_pytest_was_first() {
    let error = run_check(
        [PathBuf::from(SOURCE)].into(),
        None,
        Format::Json,
        WORKTREE,
        false,
        PYTEST_WITH_CONCURRENCY,
        None,
        None,
    )
    .unwrap_err();
    assert!(error.to_string().contains("Rule 92"));
}

proptest::proptest! {
    #[test]
    fn staged_test_obligations_fail_before_project_commands(number in 94u16..=95, first in proptest::bool::ANY){
        let requested=if first{[number,6]}else{[6,number]};
        let error=run_check(Vec::new(),None,Format::Json,true,false,&requested,None,None).unwrap_err();
        assert!(error.to_string().contains(&format!("Rule {number} needs the complete Cargo worktree")));
    }
}
