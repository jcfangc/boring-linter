//! Python booleans are distinct AST literals even though bool subclasses int.
use super::{Constant, is_number};
#[test]
fn boolean_and_none_are_not_numeric() {
    assert!(!is_number(&Constant::Bool(true)));
    assert!(!is_number(&Constant::None));
}
proptest::proptest! {
    #[test]
    fn all_numeric_kinds_are_recognized(n in proptest::num::i32::ANY){
        let real=f64::from(n);
        let complex=Constant::Complex{real,imag:real};
        proptest::prop_assert!(is_number(&Constant::Int(n.into())));
        proptest::prop_assert!(is_number(&Constant::Float(real)));
        proptest::prop_assert!(is_number(&complex));
    }
}
