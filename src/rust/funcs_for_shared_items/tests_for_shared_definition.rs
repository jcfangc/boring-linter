//! Count local modules once regardless of use frequency or unrelated external references.
use super::test_support_for_check_shared_items::*;
use super::*;
use serde_json::Value;

const DECL: &str = "const N:u8=1;";
const SITE: &str = "fn use_n(){let _=N;}";
const LOCAL: &str = "file:///user.rs";
const EXTERNAL: &str = "file:///outside.rs";
const FIRST: u64 = 0;
const OFFSET: u64 = 17;

#[test]
fn external_files_cannot_create_a_second_consumer() {
    let file = source(DECL);
    let items = &file.items;
    let files = document_index(LOCAL, SITE);
    let references = serde_json::json!([
        target(LOCAL, FIRST, OFFSET),
        target(EXTERNAL, FIRST, OFFSET)
    ]);
    assert!(
        shared_definition(
            &files,
            &file,
            &items.constants[0],
            &mut scripted([references])
        )
        .unwrap()
        .is_none()
    );
}

proptest::proptest! {
    #[test]
    fn repeated_references_count_once(count in 0usize..12, repeats in 1usize..6) {
        let file = source(DECL);
        let files: Files = (0..count)
            .map(|id| {
                let mut document = source(SITE);
                document.modules[0].id = id;
                (format!("file:///{id}.rs"), document)
            })
            .collect();
        let references = Value::Array(
            files
                .keys()
                .flat_map(|uri| std::iter::repeat_n(target(uri, FIRST, OFFSET), repeats))
                .collect(),
        );
        let sharing = shared_definition(
            &files,
            &file,
            &file.items.constants[0],
            &mut scripted([references]),
        )
        .unwrap();
        assert_eq!(
            sharing.map(|shared| shared.count),
            (count >= 2).then_some(count)
        );
    }
}
