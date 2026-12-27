//! Read the captured object even when the working file has gone.
use super::{
    StagedFiles, StagedSource,
    test_support_for_staged_files::{git, repository},
};
const FILE: &str = "test.py";
const INVALID: &str = "f00dbad";
#[test]
fn missing_object_is_not_an_empty_file() {
    let temp = repository();
    let reader = StagedFiles {
        working_directory: temp.path().into(),
        sources: Default::default(),
    };
    let source = StagedSource {
        path: FILE.into(),
        blob: INVALID.into(),
    };
    assert!(reader.read(&source).is_err());
}
proptest::proptest! {
    #![proptest_config(proptest::test_runner::Config::with_cases(8))]
    #[test]
    fn raw_object_bytes_are_preserved(bytes in proptest::collection::vec(proptest::num::u8::ANY,0..64)){
        let temp=repository();
        let root=temp.path();
        std::fs::write(root.join(FILE),&bytes).unwrap();
        let blob=git(root,&["hash-object","-w",FILE]);
        std::fs::remove_file(root.join(FILE)).unwrap();
        let reader=StagedFiles{working_directory:root.into(),sources:Default::default()};
        let source=StagedSource{path:FILE.into(),blob};
        proptest::prop_assert_eq!(reader.read(&source).unwrap(),bytes);
    }
}
