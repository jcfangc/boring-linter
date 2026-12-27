//! Only the Unix target may choose a runner.
use super::*;
#[test]
fn one_element_arrays_and_strings_are_equivalent() {
    assert!(configured(
        b"[target.'cfg(unix)']\nrunner=['scripts/cargo_runner.py']"
    ));
    assert!(configured(
        b"[target.'cfg(unix)']\nrunner='scripts/cargo_runner.py'"
    ));
    assert!(!configured(
        b"[target.'cfg(unix)']\nrunner=['scripts/cargo_runner.py','-v']"
    ));
    assert!(!configured(b"[target.'cfg(unix)']\nrunner=[]"));
}
proptest::proptest! {
    #[test]
    fn unrelated_settings_are_safe_but_runner_overrides_are_not(key in "[a-z]{1,12}", jobs in 1..128usize){
        let base=format!("[build]\njobs={jobs}\n[target.'cfg(unix)']\nrunner='scripts/cargo_runner.py'\n[target.{key}]\nlinker='cc'\n");
        assert!(configured(base.as_bytes()));
        assert!(!configured(format!("{base}runner='custom'").as_bytes()));
    }
}
