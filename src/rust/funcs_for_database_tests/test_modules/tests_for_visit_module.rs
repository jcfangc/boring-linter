//! Inline tests count locally and external files require an unambiguous path.
use super::{Evidence, visit_module};
use std::path::Path;
const DIRECTORY: &str = "tests";
#[test]
fn inline_tests_share_the_current_target() {
    let module = syn::parse_quote!(
        mod child {
            #[test]
            fn active() {}
        }
    );
    assert_eq!(
        visit_module(
            &module,
            Path::new(DIRECTORY),
            Evidence::Direct,
            &Default::default(),
            &mut Default::default()
        ),
        Evidence::Direct
    );
}
proptest::proptest! {
    #[test]
    fn only_the_unambiguous_flat_layout_is_scheduled(flat in proptest::bool::ANY, legacy in proptest::bool::ANY, enabled in proptest::bool::ANY) {
        let module=syn::parse_quote!(#[cfg(#enabled)] mod child;);
        let sources=[flat.then(||"tests/child.rs".into()),legacy.then(||"tests/child/mod.rs".into())].into_iter().flatten().collect();
        let mut pending=Vec::new();
        let local=visit_module(&module,Path::new(DIRECTORY),Evidence::Direct,&sources,&mut pending);
        assert_eq!(local,Evidence::Absent);
        assert_eq!(pending.len(),usize::from(flat && !legacy && enabled));
    }
}
