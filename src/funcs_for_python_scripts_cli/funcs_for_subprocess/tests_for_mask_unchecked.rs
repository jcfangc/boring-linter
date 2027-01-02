use super::*;
const PATH: &str = "run.py";
const OUTER: &str = "if ok:\n    p = run(cmd, check=False)\np.check_returncode()";
const SIBLING: &str = "if ok:\n    p = run(cmd, check=False)\nelse:\n    p.check_returncode()";
const SEMICOLON: &str = "p = run(cmd, check=False); p.check_returncode()";
const ARGUMENT: &str = "p = run(cmd, check=False)\np.check_returncode(other)";
const REASSIGNED: &str = "p = run(cmd, check=False)\np = another\np.check_returncode()";
const CALL: &str = "p = run(cmd, check=False)";
#[test]
fn an_outer_suite_or_semicolon_cannot_validate_a_prior_assignment() {
    // Each form can appear adjacent in AST order while failing the statement contract.
    for source in [OUTER, SIBLING, SEMICOLON, ARGUMENT, REASSIGNED] {
        // Unverified calls must remain visible to Ruff.
        assert!(mask_unchecked(source, Path::new(PATH)).unwrap().is_some());
    }
}
proptest::proptest! {
    #[test]
    fn only_the_bound_name_restores_the_original_token(suffix in "[a-z]{0,10}",comment in "[a-z ]{0,20}") {
        let source = format!("{CALL}\r\n# {comment}\r\np{suffix}.check_returncode()");
        let result=mask_unchecked(&source,Path::new(PATH)).unwrap();
        assert_eq!(result.as_deref().unwrap_or(&source).len(),source.len());
        assert_eq!(result.is_none(),suffix.is_empty());
    }
}
