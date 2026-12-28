use std::path::Path;
const RULE: u16 = 75;
const HOST: &str = "src/lib.rs";
const MANIFEST: &str = "Cargo.toml";
const CONTENT: &str = "[workspace]";
const RUNTIME: &str = r#"fn f(){sqlx::query(include_str!("api.sql"));}"#;
#[test]
fn runtime_include_needs_no_metadata() {
    let root = tempfile::tempdir().unwrap();
    std::io::Write::write_all(
        &mut std::fs::File::create_new(root.path().join(MANIFEST)).unwrap(),
        CONTENT.as_bytes(),
    )
    .unwrap();
    let result = crate::database::scan(&[Path::new(HOST)], &[RULE], Some(root.path()), |_| {
        // Supply only the runtime query so no metadata inventory is needed.
        Ok(RUNTIME.to_owned())
    })
    .unwrap();
    assert!(!result.database.sqlx_offline);
    assert!(result.diagnostics.is_empty());
}
proptest::proptest! {
    #![proptest_config(proptest::test_runner::Config::with_cases(10))]
    #[test]
    fn unresolved_macro_is_reported_at_host_argument(name in "[a-z]{1,9}") {
        let root = tempfile::tempdir().unwrap();
        std::fs::write(root.path().join(MANIFEST),CONTENT).unwrap();
        let host = format!("fn f(){{\nsqlx::query_file!(\"{name}.sql\");}}");
        let result = crate::database::scan(&[Path::new(HOST)],&[RULE],Some(root.path()),|_|Ok(host.clone())).unwrap();
        assert!(result.database.sqlx_offline);
        let rows = result.diagnostics;
        assert_eq!(rows.len(),1);
        assert_eq!(rows[0].line,2);
        assert!(rows[0].cause.contains(&format!("{name}.sql")));
    }
}
