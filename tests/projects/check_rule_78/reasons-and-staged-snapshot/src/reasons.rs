struct Child {
    count: i32,
}

struct Outer {
    child: Child,
}

fn inspect(value: &Outer) {
    // boring:reason[78] This transparent data transfer intentionally exposes the nested value.
    let _ = value.child.count;
    // boring:reason[68] This reason belongs to a different rule.
    let _ = value.child.count;
    // boring:reason[78]
    let _ = value.child.count;
    let _ = value
        .child
        // boring:reason[78] Read the count directly for the compatibility format.
        .count;
    let _ = value
        .child
        .count;
    // boring:reason[78] The whole multiline access is part of the compatibility format.
    let _ = value
        .child
        .count;
    let _ = "// boring:reason[78] A string is not a reason.";
    let _ = value.child.count;
}
