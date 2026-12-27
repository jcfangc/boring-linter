use super::*;
const FILE: &str = "query.sql";
const INPUT: &str = "\u{feff}SELECT 1\r\n";
#[test]
fn record_keeps_bom_and_crlf() {
    let file = Path::new(FILE);
    let mut cache = OfflineCache::new(Path::new(FILE));
    cache.record(file, INPUT);
    assert_eq!(cache.hashes[file], digest(INPUT));
    assert_ne!(cache.hashes[file], digest("SELECT 1\n"));
    // boring:reason[51] Inspect the original recorded digest before dropping the per-scan cache.
}
proptest::proptest! {
    #[test]
    fn paths_remain_independent(left in 1u16..100, right in 101u16..200) {
        let a = Path::new("a.sql");
        let b = Path::new("b.sql");
        let mut cache = OfflineCache::new(Path::new("."));
        cache.record(a,&format!("SELECT {left}"));
        cache.record(b,&format!("SELECT {right}"));
        assert_ne!(cache.hashes[a],cache.hashes[b]);
        assert_eq!(cache.hashes.len(),2);
    }
}
