//! A silent peer must not extend the shared query deadline.
use super::test_support_for_analyzer::exchange;
use super::*;

#[test]
fn expired_budget_stops_a_connected_receiver() {
    // boring:reason[26] Keep the sender connected while the standard channel waits on an expired deadline.
    let (_sender, replies) = mpsc::channel();
    let client = Analyzer {
        replies,
        deadline: Instant::now(),
        ..exchange([]).client
    };
    assert!(
        client
            .receive()
            .unwrap_err()
            .to_string()
            .contains("timed out")
    );
}

proptest::proptest! {
    #[test]
    fn queued_frames_precede_disconnection(
        messages in proptest::collection::vec(".{0,12}", 0..10),
    ) {
        let peer = exchange(messages.iter().map(|s| json!(s)));
        for expected in messages {
            assert_eq!(peer.client.receive().unwrap(), expected);
        }
        assert!(peer.client.receive().is_err());
    }
}
