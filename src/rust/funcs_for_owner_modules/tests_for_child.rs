//! Unknown optional modules may be inactive. Concrete owner modules must be reported.
use super::test_support_for_crate_modules::*;
use super::*;
use serde_json::Value;

const SOURCE: &str = "mod tests_for_fetch;";
const ROOT: &str = "/workspace";
const URI: &str = "file:///workspace/lib.rs";
const PARENT: usize = 0;

#[test]
fn missing_external_module_retains_the_declaration_site() {
    let mut graph = tree();
    graph
        .child(
            Path::new(ROOT),
            &mut analyzer([Value::Null]),
            PARENT,
            SOURCE,
            URI,
            &syn::parse_str(SOURCE).unwrap(),
        )
        .unwrap();
    assert_eq!(graph.unresolved.len(), 1);
    assert_eq!(graph.unresolved[0].line, 1);
    // boring:reason[51] The unresolved child is recorded on the existing graph during the single resolution attempt.
}

proptest::proptest! {
    #[test]
    fn conditional_children_do_not_claim_resolution_errors(
        name in "fetch[a-z]{0,9}",
        conditional in proptest::bool::ANY,
    ) {
        let gate = if conditional { "#[cfg(test)]" } else { "" };
        let text = format!("{gate}\nmod tests_for_{name};");
        let mut graph = tree();
        graph
            .child(
                Path::new(ROOT),
                &mut analyzer([Value::Null]),
                PARENT,
                &text,
                URI,
                &syn::parse_str(&text).unwrap(),
            )
            .unwrap();
        assert_eq!(graph.unresolved.len(), usize::from(!conditional));
    }
}
