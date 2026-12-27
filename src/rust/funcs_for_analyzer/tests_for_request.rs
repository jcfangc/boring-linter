//! Server-initiated requests have their own ID namespace.
use super::test_support_for_analyzer::exchange;
use super::*;

const LOOKUP: &str = "textDocument/definition";

#[test]
fn matching_error_carries_method_name() {
    let error = exchange([json!({"id":1,"error":{"message":"index unavailable"}})])
        .client
        .request(LOOKUP, &Value::Null)
        .unwrap_err();
    assert!(error.to_string().contains(LOOKUP));
    assert!(error.to_string().contains("index unavailable"));
}

proptest::proptest! {
    #[test]
    fn skips_simultaneous_server_requests_and_wrong_replies(
        other in 2u64..50000,
        result in ".{0,32}",
    ) {
        let mut peer = exchange([
            json!({"id":1,"method":"window/workDoneProgress/create"}),
            json!({"id":other,"result":false}),
            json!({"id":1,"result":result}),
            json!({"id":2,"result":true}),
        ]);
        assert_eq!(peer.client.request(LOOKUP, &Value::Null).unwrap(), result);
        assert_eq!(peer.client.request(LOOKUP, &Value::Null).unwrap(), true);
    }
}

#[test]
fn a_new_query_gets_time_after_a_previous_deadline() {
    let mut client = Analyzer {
        deadline: Instant::now(),
        ..exchange([json!({"id":1,"result":true})]).client
    };
    assert_eq!(client.request(LOOKUP, &Value::Null).unwrap(), true);
    assert!(client.deadline <= client.session_end);
    // boring:reason[51] Inspect the deadline installed by the request after it consumes the matching reply.
}

#[test]
fn queued_replies_do_not_extend_a_finished_session() {
    let mut client = Analyzer {
        session_end: Instant::now(),
        ..exchange([json!({"method":"log"}), json!({"id":1,"result":true})]).client
    };
    assert_eq!(
        client.request(LOOKUP, &Value::Null).unwrap_err().kind(),
        io::ErrorKind::TimedOut
    );
    // boring:reason[51] The request must enforce the session cap before consuming queued messages.
}
