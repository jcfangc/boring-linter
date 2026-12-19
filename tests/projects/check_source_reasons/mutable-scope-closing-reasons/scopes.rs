fn process() {
    let mut outer = 0;
    let result = {
        let (mut first, mut second) = (1, 2);
        first += second;
        second += 1;
        first + second
        // boring:reason[51] The two updates require the same bindings until their sum is computed.
    };
    {
        let mut value = result;
        value += 1;
    } // boring:reason[51] The value must stay mutable through the in-place update.
    {
        let mut missing = 0;
        missing += 1;
        let message = "// boring:reason[51] Fake reason.";
    }
    {
        let mut blank = 0;
        // boring:reason[51]
    }
    {
        let mut wrong = 0;
        // boring:reason[50] This is for a different rule.
    }
    let _ = &mut outer;
}
fn nested() { let mut a = 0; { let mut b = 1; } } // boring:reason[51] Outer scope only.
fn borrow(value: &mut u32) { *value += 1; }
