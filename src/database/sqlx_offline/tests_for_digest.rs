use super::digest;
#[test]
fn matches_sqlx_query_filename() {
    assert_eq!(
        digest("SELECT 1"),
        "e004ebd5b5532a4b85984a62f8ad48a81aa3460c1ca07701f386135d72cdecf5"
    );
}
proptest::proptest! {
    #[test]
    fn line_endings_are_query_data(value in 0usize..9999) {
        let prefix = format!("SELECT {value}");
        assert_ne!(digest(&format!("{prefix}\n")), digest(&format!("{prefix}\r\n")));
    }
}
