//! Bound recursive loading before opening the next document.
use super::test_support_for_crate_modules::*;
use super::*;
const UNREADABLE: &str = "missing.rs";
const EXCESS: usize = 128;

#[test]
fn depth_guard_precedes_file_io() {
    let module = Module {
        path: UNREADABLE.into(),
        depth: EXCESS,
        ..Module::default()
    };
    assert_eq!(
        tree()
            .load(Path::new("."), &mut analyzer([]), module)
            .unwrap_err()
            .to_string(),
        "Rust module declarations exceed the traversal depth limit"
    );
}

proptest::proptest! {
    #![proptest_config(proptest::test_runner::Config::with_cases(24))]
    #[test]
    fn loaded_source_owns_the_declared_names(
        name in "Item[a-z]{1,12}",
        valid in proptest::bool::ANY,
    ) {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("lib.rs");
        let end = if valid { ";" } else { "{" };
        std::fs::write(&path, format!("struct {name}{end}")).unwrap();
        let mut graph = CrateModules::default();
        let loaded = graph.load(
            root.path(),
            &mut analyzer([]),
            Module {
                path,
                ..Module::default()
            },
        );
        assert_eq!(loaded.is_ok(), valid);
        if valid {
            assert!(graph.modules[0].types.contains(&name.to_snake_case()));
        } else {
            assert!(graph.modules.is_empty());
        }
    }
}
