// boring:reason[69] This type gives the external value a local trait implementation.
struct Local(u32);
#[repr(transparent)]
// boring:reason[69] Preserve the external ABI while separating identifier types.
struct Abi(u32);
// boring:reason[68] A stable entry point for the older public name.
fn legacy(value: u32) -> u32 { current(value) }
fn current(value: u32) -> u32 { value + 1 }
// boring:reason[69] This reason cannot waive a forwarding call.
fn unchecked(value: u32) -> u32 { current(value) }
// boring:reason[68] This reason cannot waive a single-field type.
struct Unchecked(u32);
// boring:reason[69]
struct EmptyReason(u32);
const SAMPLE: &str = r#"
// boring:reason[69] This is part of an example.
struct Fake(u32);
"#;
// boring:reason[68] The old API exposes this stable adapter.
#[inline]
fn retained(value: u32) -> u32 { current(value) }
fn adjacent(value: u32) -> u32 { current(value) }
    // boring:reason[69] Wrong indentation.
struct WrongIndent(u32);
