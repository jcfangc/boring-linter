//! Owner mode controls Unix script execution.
use super::*;
#[test]
fn default_temporary_file_is_not_an_executable_on_unix() {
    let file = tempfile::NamedTempFile::new().unwrap();
    assert_eq!(runnable(&file.as_file().metadata().unwrap()), !cfg!(unix));
}
proptest::proptest! {
    #[test]
    fn owner_execute_is_independent_of_other_bits(mode in 0u32..=0o777){
        let file=tempfile::NamedTempFile::new().unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(file.path(),fs::Permissions::from_mode(mode)).unwrap();
        }
        assert_eq!(runnable(&file.as_file().metadata().unwrap()),!cfg!(unix) || mode & 0o100 != 0);
    }
}
