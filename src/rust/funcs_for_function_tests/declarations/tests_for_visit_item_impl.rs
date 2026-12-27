//! Applied type names and implementation gates belong to each method.
use super::{Functions, Visit};
#[test]
fn test_only_impl_is_outside_production() {
    let mut scan = Functions::default();
    scan.visit_item_impl(&syn::parse_quote!(
        #[cfg(test)]
        impl Buffer {
            fn push() {}
        }
    ));
    assert!(scan.declarations.is_empty());
    // boring:reason[51] The visitor must leave its declaration list empty after processing the gated implementation.
}
proptest::proptest! {
    #[test]
    fn test_build_gate_is_inherited_by_the_method_and_locals(enabled in proptest::bool::ANY) {
        let mut scan=Functions::default();
        scan.visit_item_impl(&syn::parse_quote!(#[cfg_attr(test,cfg(#enabled))] impl Batch { fn run(){fn step(){}} }));
        assert_eq!(scan.declarations[0].module,"tests_for_batch_run");
        assert_eq!(scan.declarations.len(),2);
        assert!(scan.declarations.iter().all(|f| f.wired==enabled));
    }
}
