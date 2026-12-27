//! Sibling inline modules can assign the same import name to distinct types.
use super::test_support_for_check_shared_items::*;
use super::*;
const CHILD: usize = 1;
const IMPORTS: &str = "use one::Error; use two::Error;";

#[test]
fn two_imports_in_the_same_file_can_have_distinct_owners() {
    let mut file = source(IMPORTS);
    let items = &file.items;
    let first = items.imports.first().unwrap();
    let second = items.imports.last().unwrap();
    file.modules.push(ModuleRange {
        body: Some(first.span()),
        depth: CHILD,
        ..range(file.path, CHILD)
    });
    assert_eq!(
        file.imports_at(&syn::Ident::new("Error", second.span()))
            .count(),
        1
    );
    // boring:reason[51] Install the nested scope before resolving visibility at the second import.
}

proptest::proptest! {
    #[test]
    fn retains_all_imports_of_the_same_owner(n in 0usize..15) {
        let file = source(&format!("{}struct Last;", "use one::Error;".repeat(n)));
        assert_eq!(file.imports_at(&file.items.types[0].ident).count(), n);
    }
}
