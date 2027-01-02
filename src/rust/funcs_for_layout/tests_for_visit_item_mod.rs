//! Placement follows Rust module syntax, not occurrences of mod in blobs.
use super::*;
const HOST: &str = "funcs_for_ruff.rs";
const EXAMPLE: &str =
    r#"mod parent { #[cfg(test)] mod tests_for_child {} } #[cfg(test)] mod tests_for_sibling {}"#;
const NESTED: usize = 2;
#[test]
fn nested_and_sibling_modules_are_both_visited() {
    let rows = check_type_layout(Path::new(HOST), EXAMPLE).unwrap();
    assert_eq!(rows.len(), NESTED);
    assert!(rows.iter().all(|row| row.rule == "RUST_TEST_MODULE"));
}
proptest::proptest! {
    #[test]
    fn an_external_body_stays_external_at_any_depth(depth in 0..6usize){
        let start="mod wrapper {".repeat(depth);
        let end="}".repeat(depth);
        let src=format!("{start} #[cfg(test)] mod tests_for_read; {end}");
        proptest::prop_assert!(check_type_layout(Path::new(HOST),&src).unwrap().is_empty());
        let src=src.replace("tests_for_read;","tests_for_read {}");
        proptest::prop_assert_eq!(check_type_layout(Path::new(HOST),&src).unwrap().len(),1);
    }
}
