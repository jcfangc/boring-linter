//! Multiple syntax visitors must see one immutable source per input.
use super::*;
use std::sync::atomic::{AtomicUsize, Ordering};
const PRODUCTION: &str = "fn amount() -> i32 { 42 }";
const FILE: &str = "amount.rs";
const OTHER_PY: &str = "ignored.py";
const OTHER_SQL: &str = "ignored.sql";
const RUST_ONLY: &[u16] = &[22];
const INCREMENT: usize = 1;
const START: usize = 0;
const RULES: &[u16] = &[6, 22, 24, 25];
#[test]
fn read_once_for_multiple_rule_groups() {
    let reads = AtomicUsize::new(START);
    scan_sources(
        &[Path::new(FILE)],
        RULES,
        None,
        |_| Ok(false),
        |_| {
            // A second invocation would also permit mixed snapshots.
            reads.fetch_add(INCREMENT, Ordering::Relaxed);
            Ok(PRODUCTION.to_owned())
        },
    )
    .unwrap();
    assert_eq!(reads.load(Ordering::Relaxed), 1);
}

#[test]
fn unselected_languages_do_not_open_inputs() {
    let paths = [Path::new(OTHER_PY), Path::new(OTHER_SQL)];
    let result = scan_sources(
        &paths,
        RUST_ONLY,
        None,
        |_| Ok(false),
        |_| {
            // Reaching the reader would prove dispatch opened a skipped language.
            panic!("unrelated input opened")
        },
    )
    .unwrap();
    assert!(result.diagnostics.is_empty());
}
proptest::proptest! {
    #![proptest_config(proptest::test_runner::Config::with_cases(32))]
    #[test]
    fn mixed_sources_read_once_and_sort_by_path(size in 1..30usize, reverse in proptest::bool::ANY){
        let names:Vec<_>=(0..size).rev().map(|i| format!("{i:02}.{}",if i%2==0{"rs"}else{"py"})).collect();
        let paths:Vec<_>=names.iter().map(Path::new).collect();
        let counts:Vec<_>=(0..size).map(|_|AtomicUsize::new(0)).collect();
        let rules=if reverse{[23,22,6]}else{[6,22,23]};
        let report=scan_sources(&paths,&rules,None,|_|Ok(false),|i|{
            counts[i].fetch_add(1,Ordering::Relaxed);
            Ok(if names[i].ends_with(".rs"){PRODUCTION}else{"n = 42"}.to_owned())
        }).unwrap();
        assert!(counts.iter().all(|n|n.load(Ordering::Relaxed)==1));
        assert_eq!(report.diagnostics.len(),size);
        assert!(report.diagnostics.iter().map(|row|row.path).eq(paths.into_iter().rev()));
    }
}
