use super::test_support_for_review_source::count;
use super::*;
#[test]
fn loop_match_is_one_branch() {
    assert_eq!(
        count(
            "fn f(){loop{match x{Some(_)=>break,None=>continue}}}",
            LOOP_BRANCH
        ),
        1
    );
}
proptest::proptest! {
    #[test]
    fn nested_loops_do_not_multiply_sites(n in 1..8usize){
        let body="loop{".repeat(n)+"if stop{break;}"+&"}".repeat(n);
        assert_eq!(count(&format!("fn f(){{{body}}}"),LOOP_BRANCH),1);
    }
}
