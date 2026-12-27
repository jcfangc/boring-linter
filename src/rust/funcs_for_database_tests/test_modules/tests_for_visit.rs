//! Finding a local test must not short-circuit discovery of sibling files.
use super::{Evidence, visit};
use std::path::Path;
const SOURCE: &str = "#[test] fn local() {} mod child;";
const CHILD: &str = "tests/child.rs";
const DIRECTORY: &str = "tests";
#[test]
fn later_external_modules_are_queued_even_after_a_direct_test() {
    let syntax = syn::parse_file(SOURCE).unwrap();
    let mut pending = Default::default();
    let result = visit(
        &syntax.items,
        Path::new(DIRECTORY),
        Evidence::Direct,
        &[CHILD.into()].into(),
        &mut pending,
    );
    assert_eq!(result, Evidence::Direct);
    assert_eq!(pending.len(), 1);
    // boring:reason[51] The pending list is an output of the same visit whose route is checked above.
}
proptest::proptest! {
    #[test]
    fn local_test_cannot_outweigh_its_route(state in 0..3usize, ignored in proptest::bool::ANY) {
        let route=[Evidence::Absent,Evidence::Unverified,Evidence::Direct][state];
        let syntax=syn::parse_file(&format!("#[cfg_attr({ignored},ignore)] #[test] fn local() {{}}")).unwrap();
        let result=visit(&syntax.items,Path::new(DIRECTORY),route,&Default::default(),&mut Vec::new());
        assert_eq!(result,if ignored {Evidence::Absent} else {route});
    }
}
