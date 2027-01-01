//! Resolve user paths against the original command directory without reading working files.
use super::{staged_selectors, test_support_for_staged_files::repository};
const CHILD: &str = "nested";
const OUTSIDE: &str = "../../elsewhere.rs";
#[test]
fn parent_traversal_cannot_select_an_external_source() {
    let temp = repository();
    let child = temp.path().join(CHILD);
    std::fs::create_dir(&child).unwrap();
    assert!(
        staged_selectors(&child, &[OUTSIDE.into()])
            .unwrap()
            .is_empty()
    );
}
proptest::proptest! {
    #![proptest_config(proptest::test_runner::Config::with_cases(6))]
    #[test]
    fn relative_and_absolute_paths_share_one_identity(name in "[a-z]{1,12}"){
        let temp=repository();
        let root=temp.path().canonicalize().unwrap();
        let child=root.join(CHILD);
        std::fs::create_dir(&child).unwrap();
        let file=format!("{name}.py");
        let relative=format!("../{file}");
        let result=staged_selectors(&child,&[relative.into(),root.join(&file)]).unwrap();
        proptest::prop_assert_eq!(result.len(),1);
        proptest::prop_assert!(result.contains(std::path::Path::new(&file)));
    }
}
