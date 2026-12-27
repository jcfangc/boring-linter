//! File-local and enclosing configuration both restrict test evidence.
use super::{Review, Worktree, test_support_for_review::tree};
use std::path::Path;
const CHILD: &str = "tests_for_f";
#[test]
fn disabled_parent_rejects_even_inline_tests() {
    let module = syn::parse_quote!(
        mod tests_for_f {
            #[test]
            fn works() {}
        }
    );
    let evidence = Review::fixture(&tree())
        .evidence(&module, Path::new(CHILD), false)
        .unwrap();
    assert!(!evidence.unit);
}
proptest::proptest! {
    #[test]
    fn file_guard_and_parent_must_agree(enabled in proptest::bool::ANY,wired in proptest::bool::ANY) {
        let root=tempfile::tempdir().unwrap();
        let name="tests_for_f.rs";
        std::fs::write(root.path().join(name),format!("#![cfg({enabled})]\n#[test] fn works() {{}}")).unwrap();
        let snapshot=Worktree{root:root.path().into(),sources:[name.into()].into()};
        let module=syn::parse_quote!(mod tests_for_f;);
        let found=Review::fixture(&snapshot).evidence(&module,Path::new(CHILD),wired).unwrap();
        assert_eq!(found.unit,enabled && wired);
    }
}
