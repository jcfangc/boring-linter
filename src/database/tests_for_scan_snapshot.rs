//! Rejected layout evidence must never be borrowed from the worktree.
use super::{Path, scan_snapshot};
use std::io;
const FILE: &str = "crates/tests/migrations/initial.sql";
const MANIFEST: &str = "crates/tests/Cargo.toml";
const DDL: &str = "CREATE TABLE item(id INT);";
const FAILURE: &str = "cannot read manifest";
const RULE: &[u16] = &[77];

#[test]
fn manifest_failures_stop_before_reading_the_statement() {
    let result = scan_snapshot(
        &[Path::new(FILE)],
        RULE,
        None,
        |manifest| {
            // Only the immediate manifest provides layout evidence.
            assert_eq!(manifest, Path::new(MANIFEST));
            Err(io::Error::other(FAILURE))
        },
        |_| unreachable!(),
    );
    assert_eq!(result.err().unwrap().to_string(), FAILURE);
}

proptest::proptest! {
    #[test]
    fn evidence_controls_only_the_ambiguous_owner(name in "[a-z]{1,8}",present in proptest::bool::ANY) {
        let file=format!("crates/{name}/tests/migrations/initial.sql");
        let manifest=format!("crates/{name}/tests/Cargo.toml");
        let report=scan_snapshot(&[Path::new(&file)],RULE,None,|selected|Ok(present && selected==Path::new(&manifest)), |_|Ok(DDL.to_owned())).unwrap();
        proptest::prop_assert_eq!(report.diagnostics.is_empty(),present);
    }
}
