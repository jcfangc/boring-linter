//! Declaration-only references must not count toward module usage.
use super::test_support_for_check_shared_items::*;
const DOC: &str = "use lib::A; impl Trait for A {fn get()->A {A}}";

#[test]
fn separates_impl_header_from_method_body() {
    let file = source(DOC);
    assert!(file.module_at(at(DOC, "lib")).is_none());
    assert!(file.module_at(at(DOC, "A {fn")).is_none());
    assert!(file.module_at(at(DOC, "A {A")).is_some());
}

proptest::proptest! {
    #[test]
    fn renames_inside_imports_are_not_consumers(alias in "Alias[a-z]{0,12}") {
        let text = format!("use lib::Thing as {alias}; fn get(){{let _={alias};}}");
        let file = source(&text);
        assert!(file.module_at(at(&text, &alias)).is_none());
        assert!(file.module_at(at(&text, &format!("{alias};}}"))).is_some());
    }
}
