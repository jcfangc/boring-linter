//! Notifications and replies must not trigger a new response.
use super::test_support_for_analyzer::{exchange, sent};
use super::*;

#[test]
fn ignores_notifications_and_responses() {
    let mut peer = exchange([]);
    peer.client
        .answer_request(&json!({"method":"log"}))
        .unwrap();
    peer.client
        .answer_request(&json!({"id":1,"result":null}))
        .unwrap();
    assert_eq!(peer.wire.metadata().unwrap().len(), 0);
    // boring:reason[51] Both messages share a single output stream so unexpected writes from either call are visible.
}

proptest::proptest! {
    #[test]
    fn replies_echo_string_identifiers(id in ".{0,32}") {
        let mut peer = exchange([]);
        peer.client
            .answer_request(&json!({"method":"workspace/configuration","id":id}))
            .unwrap();
        assert_eq!(
            sent(&mut peer.wire),
            json!({"jsonrpc":"2.0","id":id,"result":null})
        );
    }
}
