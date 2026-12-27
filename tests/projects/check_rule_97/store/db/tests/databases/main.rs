#[test]
fn routed() {
    let url = std::env::var("DATABASE_URL").unwrap();
    assert!(url.ends_with("@127.0.0.1:24321/postgres") || url == "isolated-ci");
    assert!(std::env::var_os("FORCE_FAILURE").is_none());
}
