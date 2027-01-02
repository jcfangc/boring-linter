//! Reject invalid scope requests before any lock write or repository discovery.
use super::*;
const INVALID_SCOPE: &[&str] = &[
    "boring",
    "exempt",
    "explain",
    "6",
    "--file",
    "../outside.rs",
];
#[test]
fn reject_out_of_tree_explanation() {
    let cli = Cli::try_parse_from(INVALID_SCOPE).unwrap();
    assert!(
        run(cli.command)
            .unwrap_err()
            .to_string()
            .contains("normalized")
    );
}
proptest::proptest! {
    #[test]
    fn nested_escape_is_not_normalized_into_an_approval_scope(name in "[a-z]{1,10}"){
        let scope=format!("src/../{name}.rs");
        let cli=Cli::try_parse_from(["boring","exempt","explain","6","--file",&scope]).unwrap();
        assert!(run(cli.command).unwrap_err().to_string().contains("normalized"));
    }
}
