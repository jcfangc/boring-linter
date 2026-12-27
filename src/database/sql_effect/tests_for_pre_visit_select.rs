use super::{test_support_for_effect::parse, *};
#[test]
fn into_writes_a_new_destination() {
    assert!(matches!(
        effect(&parse("SELECT 1 INTO backup")),
        Effect::Write("SELECT INTO")
    ));
}
proptest::proptest! {
    #[test]
    fn into_inside_a_string_has_no_effect(value in "[a-z]{1,12}") {
        let sql = format!("SELECT 'INTO {value}'");
        assert!(matches!(effect(&parse(&sql)), Effect::Read));
    }
}
