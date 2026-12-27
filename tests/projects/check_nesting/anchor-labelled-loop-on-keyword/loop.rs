fn process(ready: bool) {
    if ready {
        while ready {
            'retry:
            loop {
                break 'retry;
            }
        }
    }
}
