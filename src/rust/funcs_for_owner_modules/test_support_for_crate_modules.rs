//! Build a tree with stable node IDs and a scripted language server.
use super::*;
use crate::rust::funcs_for_analyzer::{Position, test_support_for_analyzer::exchange};
use serde_json::{Value, json};

const ROOT: &str = "/workspace";
const FILE: &str = "lib.rs";
const NAME: &str = "crate";
const DEPTH_STEP: usize = 1;
const COLUMN: u64 = 0;

pub(super) fn analyzer(
    // boring:reason[50] Move each scripted JSON result into the session without copying its payload.
    responses: impl IntoIterator<Item = Value>,
) -> Analyzer {
    exchange(
        responses
            .into_iter()
            .enumerate()
            .map(|entry| json!({"id":entry.0+1,"result":entry.1})),
    )
    .client
}

pub(super) fn definition(line: u64) -> Definition {
    Definition {
        uri: file_uri(&Path::new(ROOT).join(FILE)),
        position: Position {
            line,
            character: COLUMN,
        },
    }
}

pub(super) fn tree() -> CrateModules {
    let root = Module {
        path: Path::new(ROOT).join(FILE),
        name: NAME.into(),
        ..Module::default()
    };
    CrateModules {
        // boring:reason[24] A fixture starts with one crate entry, then adds the modules required by the test.
        modules: vec![root],
        ..CrateModules::default()
    }
}

pub(super) fn append(graph: &mut CrateModules, parent: usize, name: &str) -> usize {
    let modules = &mut graph.modules;
    let id = modules.len();
    let enclosing = &modules[parent];
    modules.push(Module {
        path: enclosing.path.clone(),
        name: name.into(),
        parent: Some(parent),
        depth: enclosing.depth + DEPTH_STEP,
        ..Module::default()
    });
    id
}
