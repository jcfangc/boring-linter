//! Nested bodies inherit the enclosing route without modifying later siblings.
use super::{Functions, declared};
#[test]
fn omitted_function_hides_local_helpers() {
    let mut scan = Functions::default();
    scan.body(
        None,
        &syn::parse_quote!({
            fn helper() {}
        }),
    );
    assert!(scan.declarations.is_empty());
    // boring:reason[51] Observe the visitor after the skipped body has been offered to it.
}
proptest::proptest! {
    #[test]
    fn route_is_restored_after_nested_functions(parent_unwired in proptest::bool::ANY, wired in proptest::bool::ANY) {
        let mut scan=Functions {unwired:parent_unwired,..Default::default()};
        let f=declared(&syn::parse_quote!(fn outer()),&[],1,"",wired);
        scan.body(f,&syn::parse_quote!({fn inner(){fn leaf(){}}}));
        assert_eq!(scan.declarations.len(),3);
        assert!(scan.declarations.iter().all(|d| d.wired==(!parent_unwired && wired)));
        assert_eq!(scan.unwired,parent_unwired);
    }
}
