//! Macro indexes refer to the combined literal stream.
use super::sqlx_sources;
const ATTR: &str = "#[sqlx::test] async fn example() {}";
#[test]
fn attribute_alone_establishes_usage() {
    let sources = sqlx_sources(ATTR).unwrap();
    assert!(sources.used);
    assert!(sources.literals.is_empty());
    assert!(!sources.opaque);
}
proptest::proptest! {
    #[test]
    fn runtime_literals_cannot_shift_offline_metadata(mask in proptest::collection::vec(proptest::bool::ANY,1..12)) {
        let body=mask.iter().enumerate().map(|(i,is_macro)|format!("sqlx::query{}(\"{i}\");",if *is_macro {"!"}else{""})).collect::<String>();
        let sources=sqlx_sources(&format!("fn f(){{{body}}}")).unwrap();
        assert_eq!(sources.literals.len(),mask.len());
        assert!(sources.macro_literals.iter().copied().eq((0..mask.len()).filter(|i|mask[*i])));
    }
}
