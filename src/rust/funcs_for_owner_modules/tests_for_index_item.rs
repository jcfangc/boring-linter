//! Associate local declaration sites with the actual token targeted by an impl.
use super::test_support_for_crate_modules::*;
use super::*;
use serde_json::{Value, json};
const FILE: &str = "/workspace/lib.rs";
const URI: &str = "file:///workspace/lib.rs";
const IMPL: &str = "impl (Alias) {}";
const ID: usize = 0;

#[test]
fn empty_type_resolution_falls_back_to_definition() {
    let mut module = Module {
        path: FILE.into(),
        ..Module::default()
    };
    let reply = json!({"uri":URI,"range":{"start":{"line":7,"character":0}}});
    tree()
        .index_item(
            ID,
            &mut module,
            IMPL,
            URI,
            &mut analyzer([Value::Null, reply]),
            &syn::parse_str(IMPL).unwrap(),
        )
        .unwrap();
    assert_eq!(module.implementations[0].resolved, [definition(7)]);
    // boring:reason[51] Capture the fallback response on the same module as the impl.
}

proptest::proptest! {
    #[test]
    fn type_and_function_owners_are_distinct(
        name in "Thing[a-z]{1,8}",
        structure in proptest::bool::ANY,
    ) {
        let text = if structure {
            format!("struct {name};")
        } else {
            format!("fn {name}(){{}}")
        };
        let mut graph = tree();
        let mut module = Module::default();
        graph
            .index_item(
                ID,
                &mut module,
                &text,
                URI,
                &mut analyzer([]),
                &syn::parse_str(&text).unwrap(),
            )
            .unwrap();
        assert!(module.names.contains(&name.to_snake_case()));
        assert_eq!(module.types.contains(&name.to_snake_case()), structure);
        assert_eq!(graph.definitions.len(), usize::from(structure));
    }
}
