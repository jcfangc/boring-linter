//! Only a quiescent workspace can answer ownership queries.
use super::test_support_for_analyzer::exchange;
use super::*;

const ROOT: &str = "/project";

#[test]
fn propagates_workspace_failure() {
    let mut peer = exchange([
        json!({"id":1,"result":{}}),
        json!({"method":"experimental/serverStatus","params":{"health":"error","quiescent":true}}),
    ]);
    assert!(peer.client.initialize(Path::new(ROOT)).is_err());
    // boring:reason[51] The scripted client consumes replies until the workspace failure.
}

proptest::proptest! {
    #[test]
    fn only_final_status_decides(n in 0usize..20, healthy in proptest::bool::ANY) {
        let messages = std::iter::once(json!({"id":1,"result":{}}))
                .chain(std::iter::repeat_n(json!({"method":"experimental/serverStatus","params":{"health":"error","quiescent":false}}),n))
                .chain([json!({"method":"experimental/serverStatus","params":{"health":if healthy {"ok"} else {"error"},"quiescent":true}})]);
        assert_eq!(
            exchange(messages)
                .client
                .initialize(Path::new(ROOT))
                .is_ok(),
            healthy
        );
    }
}
