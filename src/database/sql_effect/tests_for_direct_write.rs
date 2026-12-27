use super::{test_support_for_effect::parse, *};
#[test]
fn copy_direction_controls_data_flow() {
    assert_eq!(
        direct_write(&parse("COPY apples FROM STDIN;\n\\.\n")),
        Some("COPY FROM")
    );
    assert_eq!(direct_write(&parse("COPY apples TO STDOUT")), None);
}
proptest::proptest! {
    #[test]
    fn outer_write_takes_precedence(table in "t[a-z]{1,9}") {
        let sql = format!("INSERT INTO {table} SELECT * FROM source_rows");
        assert_eq!(direct_write(&parse(&sql)), Some("INSERT"));
    }
}
