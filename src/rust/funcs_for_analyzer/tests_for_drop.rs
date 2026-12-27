//! Keep stdin open to prove that dropping the process terminates a waiting server.
use super::test_support_for_analyzer::server;
use super::*;

const NO_NOTICES: usize = 0;
const SHUTDOWN: Duration = Duration::from_secs(3);

fn assert_shutdown(pending: usize) {
    let mut process = server(pending);
    let session = &mut process.session;
    let input = std::mem::replace(&mut session.input, Box::new(io::sink()));
    let replies = std::mem::replace(&mut session.replies, mpsc::channel().1);
    drop(process);
    // Drain any buffered notifications and the final pipe error before expecting disconnection.
    assert!(matches!(
        std::iter::repeat_with(|| replies.recv_timeout(SHUTDOWN)).find(Result::is_err),
        Some(Err(mpsc::RecvTimeoutError::Disconnected))
    ));
    drop(input);
    // boring:reason[51] Detach both endpoints before dropping the process so neither endpoint can cause shutdown.
}

#[test]
fn terminates_an_idle_child() {
    assert_shutdown(NO_NOTICES);
}

proptest::proptest! {
    #![proptest_config(proptest::test_runner::Config::with_cases(6))]
    #[test]
    fn queued_notifications_do_not_hold_the_process_alive(count in 1usize..70) {
        assert_shutdown(count);
    }
}
