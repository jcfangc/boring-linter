//! Construct small Rust documents, module ranges and matching LSP responses.
use super::*;
use crate::rust::funcs_for_analyzer::test_support_for_analyzer::exchange;
use serde_json::{Value, json};

const INITIAL_LINE: u64 = 0;
const ROOT_ID: usize = 0;
const ROOT_DEPTH: usize = 0;
const ROOT_NAME: &str = "crate";
const FILE: &str = "/project/lib.rs";
const PACKAGE: &str = "thiserror";

pub(super) fn range(path: &Path, id: usize) -> ModuleRange<'_> {
    ModuleRange {
        path,
        id,
        body: None,
        depth: ROOT_DEPTH,
        root_child: false,
        name: ROOT_NAME,
    }
}

pub(super) fn source(contents: &str) -> SourceModules<'static> {
    let syntax = syn::parse_file(contents).unwrap();
    let path = Path::new(FILE);
    let items = {
        // Preserve real proc_macro2 spans for UTF-16 and ownership checks.
        let mut facts = SourceItems::default();
        facts.visit_file(&syntax);
        facts
    }; // boring:reason[51] Finish visiting the complete document before exposing the recorded syntax facts.
    SourceModules {
        path,
        contents: contents.into(),
        items,
        // boring:reason[24] Each fixture begins with one file range, extended only by explicitly tested inline modules.
        modules: vec![range(path, ROOT_ID)],
    }
}

pub(super) fn at(text: &str, token: &str) -> Position {
    let prefix = text.split_once(token).unwrap().0;
    Position {
        line: INITIAL_LINE,
        character: prefix.encode_utf16().count() as u64,
    }
}

pub(super) fn target(uri: &str, line: u64, character: u64) -> Value {
    json!({"uri":uri,"range":{"start":{"line":line,"character":character}}})
}

pub(super) fn scripted(
    // boring:reason[50] Move recorded results into their numbered response envelopes without cloning them.
    results: impl IntoIterator<Item = Value>,
) -> Analyzer {
    exchange(
        results
            .into_iter()
            .enumerate()
            .map(|entry| json!({"id":entry.0+1,"result":entry.1})),
    )
    .client
}

pub(super) fn package(alias: &str) -> CargoDependency {
    CargoDependency {
        name: PACKAGE.into(),
        rename: Some(alias.into()),
        path: None,
    }
}

pub(super) fn import(line: &str) -> syn::UseTree {
    syn::parse_str::<syn::ItemUse>(line).unwrap().tree
}

// Construct exactly one URI entry for a controlled reference response.
pub(super) fn document_index(uri: &str, contents: &str) -> Files<'static> {
    // boring:reason[24] This lookup fixture has one document and no transitive dependencies.
    // boring:reason[26] BTreeMap::from takes an array of key-value pairs.
    Files::from([(uri.to_owned(), source(contents))])
}
