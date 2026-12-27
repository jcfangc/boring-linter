//! Trait ownership is restricted to executable defaults.
use super::{Functions, Visit};
#[test]
fn required_methods_are_owned_by_the_implementation() {
    let mut scan = Functions::default();
    scan.visit_item_trait(&syn::parse_quote!(
        trait Run {
            fn run(&self);
        }
    ));
    assert!(scan.declarations.is_empty());
    // boring:reason[51] The visitor's final list distinguishes signatures from default bodies.
}
proptest::proptest! {
    #[test]
    fn disabled_trait_excludes_defaults(enabled in proptest::bool::ANY) {
        let mut scan=Functions::default();
        scan.visit_item_trait(&syn::parse_quote!(#[cfg(#enabled)] trait Run {fn run(&self){} fn other(&self);}));
        assert_eq!(scan.declarations.len(),usize::from(enabled));
        assert!(scan.declarations.iter().all(|f| f.module=="tests_for_run_run"));
    }
}
