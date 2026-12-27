//! Append-only migration history.

pub(super) const RULE: super::Rule = rule! {
    number: 80,
    code: "MIGRATION_HISTORY_IMMUTABILITY",
    title: "Preserve frozen migration files",
    requirements: "Keep every frozen migration SQL file at its original tracked path with identical bytes. Append new migrations for subsequent changes. Use the local origin/main or main commit as the default freeze baseline, or select the exact main/PR base commit with --migration-base. Explain an intentional history transition with a scoped exemption.",
    policy: SourceScoped,
    sources: [
        "@snapshot",
        "src/git_worktree/migration_history.rs",
    ],
    source_check: None,
};
