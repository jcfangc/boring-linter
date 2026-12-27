//! Inline modules inherit their document while keeping separate owner IDs.
use super::test_support_for_crate_modules::*;
use super::*;

const ROOT: &str = "/workspace";
const PATH: &str = "/workspace/lib.rs";
const NESTED: &str = "mod a {mod b {struct User;}}";

fn index(text: &str) -> CrateModules {
    let syntax = syn::parse_file(text).unwrap();
    let body = Body {
        source: text,
        items: &syntax.items,
        attrs: &syntax.attrs,
    };
    let mut graph = CrateModules::default();
    graph
        .add_module(
            Path::new(ROOT),
            &mut analyzer([]),
            Module {
                path: PATH.into(),
                ..Module::default()
            },
            &body,
        )
        .unwrap();
    graph
    // boring:reason[51] Recursively append the complete inline syntax tree before exposing the graph.
}

#[test]
fn nested_body_keeps_its_own_range() {
    let graph = index(NESTED);
    assert_eq!(graph.modules.len(), 3);
    assert_eq!(graph.modules[2].parent, Some(1));
    assert!(graph.modules[2].inline_body.is_some());
    assert!(graph.modules[2].types.contains("user"));
}

proptest::proptest! {
    #[test]
    fn siblings_never_inherit_the_previous_child(n in 1usize..16) {
        let doc: String = (0..n)
            .map(|i| format!("mod m{i}{{mod inner{{}}}}"))
            .collect();
        let graph = index(&doc);
        assert_eq!(graph.modules.len(), 2 * n + 1);
        for i in 0..n {
            assert_eq!(graph.modules[2 * i + 1].parent, Some(0));
            assert_eq!(graph.modules[2 * i + 2].parent, Some(2 * i + 1));
        }
    }
}
