//! Language availability and rule selection must both permit the check.
use super::*;
#[test]
fn sql_alone_does_not_enable_language_visitors() {
    assert!(
        applicable_rules(&[Path::new("test.sql")], &[6, 22, 23], &Default::default()).is_empty()
    );
}
proptest::proptest! {
    #[test]
    fn repeated_files_do_not_duplicate_rule_numbers(size in 1..30usize,python in proptest::bool::ANY){
        let path=if python{Path::new("a.py")}else{Path::new("a.rs")};
        let paths=vec![path;size];
        let ids=applicable_rules(&paths,&[23,22,6,6],&Default::default());
        assert_eq!(ids,if python{[6,23]}else{[6,22]});
    }
}
