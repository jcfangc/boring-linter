//! Classify only the actual interpreter following env options.
use super::*;
#[test]
fn assignments_and_unset_operands_are_not_commands() {
    assert_eq!(
        interpreter(b"/usr/bin/env -u bash LANG=C /usr/bin/python3.12"),
        Some(Language::Python)
    );
    assert_eq!(interpreter(b"/usr/bin/env -u python"), None);
    assert_eq!(interpreter(b"/bin/shadow"), None);
}
proptest::proptest! {
    #[test]
    fn wrapper_does_not_change_shell_identity(name in proptest::sample::select(&["bash","sh","ksh","zsh","fish","dash"][..]),dir in "[a-z]{1,10}"){
        assert_eq!(interpreter(format!("/usr/bin/env --chdir={dir} /bin/{name} -e").as_bytes()),Some(Language::Shell));
    }
}
