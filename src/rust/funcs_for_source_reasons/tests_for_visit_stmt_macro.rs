use super::test_support_for_review_source::count;
use super::*;
#[test]
fn vec_statement_is_reported_once() {
    assert_eq!(
        count("fn f(){vec![0]; custom::vec![0];}", MATERIALIZATION),
        1
    );
}
proptest::proptest! {
    #[test]
    fn statement_macros_do_not_merge(n in 1..12usize){
        let body="std::vec![0];".repeat(n);
        assert_eq!(count(&format!("fn f(){{{body}}}"),MATERIALIZATION),n);
    }
}
