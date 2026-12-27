use super::test_support_for_review_source::count;
use super::*;
#[test]
fn include_variadics_and_positional_only_annotations() {
    assert_eq!(
        count(
            "def f(a:tuple[int],/,*x:tuple[int],y:tuple[int],**kw:tuple[int]): pass",
            TUPLE
        ),
        4
    );
}
proptest::proptest! {
    #[test]
    fn each_keyword_only_default_is_visited(n in 1..8usize){
        let args=(0..n).map(|i|format!("k{i}=set(),")).collect::<String>();
        assert_eq!(count(&format!("def f(*,{args}):pass"),MATERIALIZATION),n);
    }
}
