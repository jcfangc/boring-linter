//! A grouped import can introduce multiple unrelated aliases.
use super::test_support_for_check_shared_items::*;
const IMPORTS: &str = "use lib::{Thing as Local,Other,outer::Key as K};";

#[test]
fn ignores_unrenamed_group_members() {
    let items = source(IMPORTS).items;
    assert_eq!(items.renames.len(), 2);
    assert_eq!(items.renames[0].alias, "Local");
    assert_eq!(items.renames[1].alias, "K");
}

proptest::proptest! {
    #[test]
    fn points_to_original_before_alias(old in "Old[a-z]{0,8}", new in "New[a-z]{0,8}") {
        let text = format!("use lib::{old} as {new};");
        let items = source(&text).items;
        let rename = &items.renames[0];
        assert_eq!(&text[rename.original.byte_range()], old);
        assert_eq!(rename.alias, new.as_str());
    }
}
