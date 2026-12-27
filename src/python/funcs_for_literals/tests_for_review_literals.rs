//! Check physical lines across parser normalization and declaration scope changes.
use super::{Path, review_literals};
const FILE: &str = "example.py";
const SOURCE: &str = "\u{feff}from typing import Final\r\ndef read(value=12, /, *Final, limit=13):\r    local: Final = 14\r\nouter: Final = 15";
#[test]
fn defaults_and_shadowed_final_are_reviewed_in_their_own_scope() {
    let rows = review_literals(Path::new(FILE), SOURCE).unwrap();
    assert_eq!(
        rows.iter().map(|row| row.line).collect::<Vec<_>>(),
        [2, 2, 3]
    );
}
proptest::proptest! {
    #[test]
    fn all_parameter_groups_shadow_the_import(kind in 0..5usize, alias in "T[a-z]{1,8}"){
        let params=[format!("{alias}, /"),alias.clone(),format!("*, {alias}"),format!("*{alias}"),format!("**{alias}")];
        let code=format!("from typing import Final as {alias}\ndef read({}):\n    local: {alias} = 42\nouter: {alias} = 17",params[kind]);
        let rows=review_literals(Path::new(FILE),&code).unwrap();
        proptest::prop_assert_eq!(rows.len(),1);
        proptest::prop_assert_eq!(rows[0].line,3);
    }
}
