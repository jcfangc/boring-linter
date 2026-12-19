fn dispatch(connected: bool, ready: bool, pending: Option<fn()>) {
    if connected {
        if ready {
            if let Some(send) = pending {
                send();
            }
        }
    }
}
