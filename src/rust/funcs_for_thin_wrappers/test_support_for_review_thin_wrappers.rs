//! Assert both rule identity and exact source position in wrapper examples.
use super::review_thin_wrappers;
use std::path::Path;
const FILE: &str = "api.rs";

const FUNCTION: &str = "RUST_FORWARDING_FUNCTION";
const STRUCT: &str = "RUST_SINGLE_FIELD_STRUCT";

// Each example identifies the reviewed construct and its exact source line.
pub(in crate::rust) enum Site {
    Forward(usize),
    Field(usize),
}

pub(in crate::rust) fn verify(source: &str, expected: &[Site]) {
    let path = Path::new(FILE);
    let rows = review_thin_wrappers(path, source).unwrap();
    assert_eq!(rows.len(), expected.len(), "{source}");
    // Verify order as well as the rules selected at each site.
    for entry in rows.iter().zip(expected) {
        // Each row belongs to the original source file.
        let row = entry.0;
        // boring:reason[25] Both rules share one traversal and may appear in either order.
        let line = match entry.1 {
            // A function wrapper must not be confused with a struct.
            Site::Forward(at) => {
                // Check the public rule code independently of the implementation.
                assert_eq!(row.rule, FUNCTION, "{source}");
                at
            }
            // A newtype has its own review obligation.
            Site::Field(at) => {
                // The struct diagnostic may follow a function on the same line.
                assert_eq!(row.rule, STRUCT, "{source}");
                at
            }
        };
        assert_eq!(row.line, *line, "{source}");
        assert_eq!(row.path, path);
    }
}
