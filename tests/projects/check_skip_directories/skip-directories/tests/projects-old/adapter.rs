fn run() {
    if ready() {
        if active() {
            if allowed() {
                execute();
            }
        }
    }
}
