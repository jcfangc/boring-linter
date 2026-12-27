use super::test_support_for_review_source::count;
use super::*;
#[test]
fn explicit_receiver_and_borrow() {
    assert_eq!(
        count(
            "impl Item {fn take(self: Box<Self>, arg:&String){}}",
            BORROW_PARAMETER
        ),
        1
    );
}
proptest::proptest! {
    #[test]
    fn independent_arguments(n in 0..8usize){
        let args=(0..n).map(|i|format!("p{i}:String,")).collect::<String>();
        assert_eq!(count(&format!("fn take({args} end:&str){{}}"),BORROW_PARAMETER),n);
    }
}
