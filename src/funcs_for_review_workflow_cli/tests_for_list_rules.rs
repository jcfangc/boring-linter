//! Never print pins for traversal or ambiguous path components.
use super::{Format, ListRulesArgs, ScopeArgs, list_rules};
const UP: &str = "../outside";
#[test]
fn traversal_is_not_catalogued() {
    let args = ListRulesArgs {
        scope: ScopeArgs {
            repository: false,
            directory: Some(UP.into()),
            file: None,
        },
        format: Format::Human,
    };
    assert!(list_rules(args).is_err());
}
proptest::proptest! {
    #[test]
    fn redundant_components_do_not_get_a_file_pin(name in "[a-z]{1,16}"){
        let path=format!("src/./{name}.rs");
        let args=ListRulesArgs{scope:ScopeArgs{repository:false,directory:None,file:Some(path.into())},format:Format::Json};
        proptest::prop_assert!(list_rules(args).is_err());
    }
}
