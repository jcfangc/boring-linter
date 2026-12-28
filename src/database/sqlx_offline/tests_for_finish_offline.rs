use std::path::Path;
const MANIFEST: &str = "Cargo.toml";
const TOML: &str = "[package]\nname='snapshot'\nversion='0.1.0'";
const HOST: &str = "src/api.rs";
const FILE: &str = "src/find.sql";
const QUERY: &str = "SELECT 7";
const CALL: &str =
    "fn f(){\nsqlx::query_file!(\"src/find.sql\");\nsqlx::query_file!(\"src/find.sql\");\n}";
const RULE: u16 = 75;
const GIT: &str = "git";
const INIT: &str = "init";
const QUIET: &str = "-q";
#[test]
fn external_query_uses_selected_snapshot_without_reopening_file() {
    let root = tempfile::tempdir().unwrap();
    let status = std::process::Command::new(GIT)
        .args([INIT, QUIET])
        .current_dir(root.path())
        .status()
        .unwrap();
    assert!(status.success());
    std::io::Write::write_all(
        &mut std::fs::File::create_new(root.path().join(MANIFEST)).unwrap(),
        TOML.as_bytes(),
    )
    .unwrap();
    let paths = [Path::new(HOST), Path::new(FILE)];
    let sources = [CALL, QUERY];
    let result = crate::database::scan(&paths, &[RULE], Some(root.path()), |index| {
        // No selected source exists on disk.
        Ok(sources[index].to_owned())
    })
    .unwrap();
    assert!(result.diagnostics.iter().map(|row| row.line).eq([2, 3]));
    assert!(
        result
            .diagnostics
            .iter()
            .all(|row| row.path == paths[0] && row.cause.contains("query-"))
    );
}

proptest::proptest! {
    #![proptest_config(proptest::test_runner::Config::with_cases(8))]
    #[test]
    fn reference_order_preserves_one_local_reason(before in proptest::bool::ANY, id in 1u16..500) {
        let root = tempfile::tempdir().unwrap();
        let status = std::process::Command::new(GIT).args([INIT, QUIET]).current_dir(root.path()).status().unwrap();
        assert!(status.success());
        std::fs::write(root.path().join(MANIFEST), TOML).unwrap();
        let paths = if before { [Path::new(FILE), Path::new(HOST)] } else { [Path::new(HOST), Path::new(FILE)] };
        let host = CALL.replacen("sqlx::", "// boring:reason[75] Prepared only by a separate feature build.\nsqlx::", 1);
        let sql = format!("SELECT {id}");
        let result = crate::database::scan(&paths, &[RULE], Some(root.path()), |index| {
            Ok(if paths[index] == Path::new(HOST) {host.clone()} else {sql.clone()})
        }).unwrap();
        let rows = result.diagnostics;
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].line, 4);
        assert!(rows[0].cause.contains(&super::digest(&sql)));
    }
}
