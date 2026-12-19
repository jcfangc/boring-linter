use orchard::databases::query::apples::find::FIND;

#[cfg(all(test, not(false)))]
#[cfg_attr(not(test), ignore)]
#[cfg_attr(test, cfg(true))]
#[test]
fn lookup_binds_the_id() {
    assert!(FIND.contains("WHERE id = $1"));
}
