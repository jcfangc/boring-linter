#[cfg_attr(test, should_panic(expected = "invalid account ID"))]
#[test]
fn rejects_an_invalid_account_id() {
    custom_tests::databases::query::accounts::find::lookup_id("not-an-id");
}
