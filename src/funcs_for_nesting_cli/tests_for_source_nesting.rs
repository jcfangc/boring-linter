//! Explicit limits apply to control flow rather than function bodies.
use super::{Path, source_nesting};
const FILE: &str = "src.rs";
const ONE: &str = "fn f(){ if true {} }";
const LIMIT: usize = 1;
#[test]
fn function_body_does_not_consume_a_level() {
    assert!(
        source_nesting(Path::new(FILE), ONE, LIMIT)
            .unwrap()
            .is_empty()
    );
}
proptest::proptest! {
    #[test]
    fn additional_depth_cannot_remove_a_violation(depth in 1..10usize,limit in 1..8usize){
        let input=format!("fn f() {{\n{}{} }}","if true {\n".repeat(depth),"}".repeat(depth));
        let rows=source_nesting(Path::new(FILE),&input,limit).unwrap();
        assert_eq!(!rows.is_empty(),depth>limit);
    }
}
