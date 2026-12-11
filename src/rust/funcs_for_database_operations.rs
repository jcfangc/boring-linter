use std::collections::BTreeSet;
use std::io;
use std::path::{Component, Path, PathBuf};

use serde::Deserialize;

use crate::git_worktree::is_worktree_file;
use crate::{Diagnostic, Severity};

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Kind {
    Query,
    Mutation,
}

impl Kind {
    fn directory(self) -> &'static str {
        match self {
            Self::Query => "query",
            Self::Mutation => "mutation",
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Operation {
    path: PathBuf,
    kind: Kind,
    relations: Vec<String>,
    static_sql: Option<PathBuf>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DatabaseConfig {
    #[serde(default = "default_source_root")]
    source_root: PathBuf,
    #[serde(default = "default_test_root")]
    test_root: PathBuf,
    operations: Vec<Operation>,
}

fn default_source_root() -> PathBuf {
    PathBuf::from("src")
}
fn default_test_root() -> PathBuf {
    PathBuf::from("tests")
}

pub struct OperationLayout {
    pub source: PathBuf,
    expected: PathBuf,
    test: PathBuf,
    static_sql: Option<PathBuf>,
}

impl OperationLayout {
    pub fn test_candidate(&self) -> Option<&Path> {
        // Do not touch a mirror for an already-invalid source layout.
        (self.source == self.expected).then_some(self.test.as_path())
    }
}

fn normalize_relative(path: &Path) -> Option<PathBuf> {
    if path.as_os_str().is_empty() {
        return None;
    }
    let mut normalized = PathBuf::new();
    for component in path.components() {
        match component {
            Component::Normal(part) => normalized.push(part),
            Component::CurDir => {}
            _ => return None,
        }
    }
    Some(normalized)
}

fn relation_name_is_component(name: &str) -> bool {
    !name.contains(['/', '\\'])
        && !name.chars().any(char::is_control)
        && matches!(
            Path::new(name).components().collect::<Vec<_>>().as_slice(),
            [Component::Normal(_)]
        )
}

impl DatabaseConfig {
    pub fn layouts(self) -> io::Result<Vec<OperationLayout>> {
        let invalid_root = || {
            io::Error::other(
                "database source and test roots must be distinct and worktree-relative",
            )
        };
        let source_root = normalize_relative(&self.source_root).ok_or_else(invalid_root)?;
        let test_root = normalize_relative(&self.test_root).ok_or_else(invalid_root)?;
        if source_root == test_root {
            return Err(invalid_root());
        }
        let mut seen = BTreeSet::new();
        let mut layouts = Vec::new();
        for operation in self.operations {
            let layout = operation.layout(&source_root, &test_root)?;
            if !seen.insert(layout.source.clone()) {
                return Err(io::Error::other(format!(
                    "duplicate database operation {:?}",
                    layout.source
                )));
            }
            layouts.push(layout);
        }
        layouts.sort_by(|left, right| left.source.cmp(&right.source));
        Ok(layouts)
    }
}

impl Operation {
    fn layout(self, source_root: &Path, test_root: &Path) -> io::Result<OperationLayout> {
        let invalid_path = || {
            io::Error::other(format!(
                "expected a worktree-relative Rust operation file: {:?}",
                self.path
            ))
        };
        let source = normalize_relative(&self.path).ok_or_else(invalid_path)?;
        let file = source
            .file_name()
            .filter(|file| *file != "mod.rs")
            .ok_or_else(invalid_path)?;
        if source.extension().is_none_or(|suffix| suffix != "rs") {
            return Err(invalid_path());
        }
        if self.relations.is_empty()
            || !self
                .relations
                .iter()
                .all(|name| relation_name_is_component(name))
        {
            return Err(io::Error::other(format!(
                "expected nonempty relation names representable as path components: {:?}",
                source
            )));
        }
        let names: BTreeSet<_> = self.relations.iter().map(String::as_str).collect();
        let signature = names.into_iter().collect::<Vec<_>>().join("__");
        let suffix = PathBuf::from("databases")
            .join(self.kind.directory())
            .join(signature)
            .join(file);
        let static_sql = self
            .static_sql
            .as_deref()
            .map(|path| {
                normalize_relative(path)
                    .filter(|result| !result.as_os_str().is_empty())
                    .ok_or_else(|| {
                        io::Error::other(format!(
                            "expected a worktree-relative static SQL file: {path:?}"
                        ))
                    })
            })
            .transpose()?;
        Ok(OperationLayout {
            source,
            expected: source_root.join(&suffix),
            test: test_root.join(&suffix),
            static_sql,
        })
    }
}

pub fn check_operation<'a>(
    operation: &'a OperationLayout,
    eligible_sources: &BTreeSet<PathBuf>,
    root: &Path,
) -> io::Result<Vec<Diagnostic<'a>>> {
    if !eligible_sources.contains(&operation.source) {
        return Err(io::Error::other(format!(
            "database operation not in Git source scope: {:?}",
            operation.source
        )));
    }
    let diagnostic = |rule, cause, remedy| Diagnostic {
        rule,
        path: &operation.source,
        line: 1,
        severity: Severity::Review,
        cause,
        remedy,
        exemption_reason: None,
    };
    if operation.source != operation.expected {
        return Ok(vec![diagnostic(
            "DB_PATH",
            format!("Expected operation at {:?}.", operation.expected),
            "Place the operation under its declared kind and sorted relation signature.",
        )]);
    }
    let mut diagnostics = Vec::new();
    if !eligible_sources.contains(&operation.test) {
        diagnostics.push(diagnostic(
            "DB_TEST",
            format!("Missing mirrored test source {:?}.", operation.test),
            "Add a test source at the mirrored path within the Git source scope.",
        ));
    }
    if let Some(sql) = &operation.static_sql {
        let expected = operation.source.with_extension("sql");
        if *sql != expected {
            diagnostics.push(diagnostic(
                "DB_SQL",
                format!("Expected paired SQL at {expected:?}, not {sql:?}."),
                "Place the declared static SQL beside its Rust implementation with the same filename stem.",
            ));
        } else if !is_worktree_file(root, sql)? {
            diagnostics.push(diagnostic(
                "DB_SQL",
                format!("Missing paired SQL regular file {expected:?}."),
                "Add the declared SQL file next to the Rust implementation.",
            ));
        }
    }
    Ok(diagnostics)
}
