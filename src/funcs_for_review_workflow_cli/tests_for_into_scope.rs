//! No explicit choice is distinct from repository scope.
use super::{ExemptionScope, ScopeArgs};
#[test]
fn absence_is_not_a_repository_approval() {
    let options = ScopeArgs {
        repository: false,
        directory: None,
        file: None,
    };
    assert_eq!(options.into_scope(), None);
}
proptest::proptest! {
    #[test]
    fn preserve_scope_kind_and_exact_path(path in "src/[a-z]{1,15}",file in proptest::bool::ANY){
        let options=ScopeArgs{repository:false,directory:(!file).then(||path.clone().into()),file:file.then(||path.clone().into())};
        let expected=if file{ExemptionScope::File(path.into())}else{ExemptionScope::Directory(path.into())};
        proptest::prop_assert_eq!(options.into_scope(),Some(expected));
    }
}
