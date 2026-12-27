//! Spawn failures must identify the tool. A real framed handshake precedes availability.
use super::test_support_for_analyzer::server;
use super::*;

const FIRST_NOTICE: usize = 1;

#[test]
fn waits_for_handshake_before_returning() {
    let process = server(FIRST_NOTICE);
    assert_eq!(process.session.receive().unwrap()["method"], "log");
}

proptest::proptest! {
    #[test]
    fn missing_server_is_never_a_successful_empty_workspace(name in "[a-z]{1,16}") {
        let root = tempfile::tempdir().unwrap();
        let error = Process::start(root.path(), &mut Command::new(root.path().join(name)))
            .err()
            .unwrap();
        assert!(error.to_string().contains("could not start rust-analyzer"));
    }
}
