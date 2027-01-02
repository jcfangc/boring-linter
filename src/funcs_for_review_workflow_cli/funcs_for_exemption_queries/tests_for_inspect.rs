//! Explain must never print pins for traversal or ambiguous components.
use super::super::ScopeArgs;
use super::{Format, inspect};
const EXAMPLE: u16 = 6;
const UP: &str = "../outside";
#[test]
fn traversal_is_not_catalogued() {
    assert!(
        inspect(
            Some(EXAMPLE),
            Some(super::ExemptionScope::Directory(UP.into())),
            Format::Human
        )
        .is_err()
    );
}
proptest::proptest! {
    #[test]
    fn redundant_components_do_not_get_a_file_pin(name in "[a-z]{1,16}"){
        let path=format!("src/./{name}.rs");
        let args=ScopeArgs{repository:false,directory:None,file:Some(path.into())};
        proptest::prop_assert!(inspect(Some(EXAMPLE),args.into_scope(),Format::Json).is_err());
    }
}
