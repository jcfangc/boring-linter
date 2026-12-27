use super::*;
#[test]
fn empty_sets_do_not_report_any_default_script_checks() {
    let calls = Calls::default();
    // boring:reason[24] The checker appends rule numbers here. Expect no entries for empty input.
    let mut numbers = Vec::new();
    // boring:reason[24] The output vector must stay empty when no calls exist.
    let mut diagnostics = Vec::new();
    assert!(
        check(
            Path::new("."),
            &[],
            false,
            &[],
            Some(&calls),
            &mut numbers,
            &mut diagnostics
        )
        .is_ok()
    );
    assert!(numbers.is_empty() && diagnostics.is_empty());
    // boring:reason[51] Both output buffers are passed directly to the check and inspected together.
}
proptest::proptest! {
    #[test]
    fn directional_selection_excludes_shared_and_opposite_paths(name in "[a-z]+",selected in 32u16..=33){
        let mut calls=Calls::default();
        calls.ci.insert("ci.py".into());
        calls.hook.insert("hook.py".into());
        let common=format!("shared-{name}.py");
        calls.ci.insert(common.clone().into());
        calls.hook.insert(common.into());
        let mut numbers=Vec::new();
        let mut rows=Vec::new();
        check(Path::new("."),&[],false,&[selected],Some(&calls),&mut numbers,&mut rows).unwrap();
        assert_eq!(numbers,[selected]);
        assert_eq!(rows.len(),1);
        assert_eq!(rows[0].path,Path::new(if selected==32 {"ci.py"}else{"hook.py"}));
    }
}
