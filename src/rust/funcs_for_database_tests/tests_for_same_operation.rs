//! Operation identity includes the parent directory and the full stem.
use super::same_operation;
use std::path::Path;
const LEFT: &str = "one/find.rs";
const RIGHT: &str = "two/find.sql";
#[test]
fn different_tables_are_distinct() {
    assert!(!same_operation(Path::new(LEFT), Path::new(RIGHT)));
}
proptest::proptest! {
    #[test]
    fn only_final_extensions_can_differ(a in 0..12u8,b in 0..12u8) {
        assert_eq!(same_operation(Path::new(&format!("find.{a}.rs")),Path::new(&format!("find.{b}.sql"))), a==b);
    }
}
