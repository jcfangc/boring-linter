//! Test bodies and production functions have different ownership.
use super::{Functions, Visit};
#[test]
fn a_test_body_does_not_generate_recursive_obligations() {
    let mut scan = Functions::default();
    scan.visit_item_fn(&syn::parse_quote!(
        #[test]
        fn case() {
            fn setup() {}
        }
    ));
    assert!(scan.declarations.is_empty());
    // boring:reason[51] The post-visit list must exclude both the test and its nested function.
}
proptest::proptest! {
    #[test]
    fn production_locals_are_visited_once(count in 0..8usize) {
        let children=(0..count).map(|i|format!("fn part_{i}() {{}}")).collect::<String>();
        let mut scan=Functions::default();
        scan.visit_item_fn(&syn::parse_str(&format!("fn parent() {{ {children} }}")).unwrap());
        assert_eq!(scan.declarations.len(),count+1);
    }
}
