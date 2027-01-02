//! Stable rule selectors shared by the source visitors and their dispatchers.

/// Rule for repeated project calls within a single declaration task.
pub const SINGLE_ENTRY: u16 = 108;
pub(crate) const MATERIALIZATION: &str = "MATERIALIZATION_REVIEW";
pub(crate) const LOOP_BRANCH: &str = "LOOP_BRANCH_REVIEW";
pub(crate) const BORROW_PARAMETER: &str = "RUST_BORROW_PARAMETER";
pub(crate) const TUPLE: &str = "ANONYMOUS_TUPLE";

pub(crate) const DATABASE_OPERATION_TEST: u16 = 61;
pub(crate) const DATABASE_MIGRATION_TEST: u16 = 62;
pub(crate) const DATABASE_MIGRATION_SUITE: u16 = 63;

pub const RUNNER_NUMBER: u16 = 97;
pub const RUNNER_SCRIPT: &str = "scripts/cargo_runner.py";

// Associate each native Ruff diagnostic with its independently configurable rule.
pub struct RuffProbe {
    pub number: u16,
    pub code: &'static str,
}
pub const RUFF_PROBES: &[RuffProbe] = &[
    RuffProbe {
        number: 34,
        code: "ANN001",
    },
    RuffProbe {
        number: 35,
        code: "ANN002",
    },
    RuffProbe {
        number: 36,
        code: "ANN003",
    },
    RuffProbe {
        number: 37,
        code: "ANN201",
    },
    RuffProbe {
        number: 38,
        code: "ANN202",
    },
    RuffProbe {
        number: 39,
        code: "ANN204",
    },
    RuffProbe {
        number: 40,
        code: "ANN205",
    },
    RuffProbe {
        number: 41,
        code: "ANN206",
    },
    RuffProbe {
        number: 42,
        code: "ANN401",
    },
    RuffProbe {
        number: 43,
        code: "SIM115",
    },
];

pub const OPERATION_KIND_RULE: u16 = 70;
pub const RELATION_SIGNATURE_RULE: u16 = 71;
pub const SQL_PAIRING_RULE: u16 = 73;
pub const SQLX_OFFLINE_RULE: u16 = 75;
pub const MIGRATION_STRUCTURE_RULE: u16 = 77;
pub const UPSERT_OVERWRITE_RULE: u16 = 82;
pub const WRITE_CLAUSES_FILTER_RULE: u16 = 83;
pub const WRITE_CLAUSES_RETURNING_RULE: u16 = 84;
pub const WRITE_CLAUSES_MUTATION_RULE: u16 = 85;
pub const QUERY_MATERIALIZATION_RULE: u16 = 86;
pub const IMPLICIT_ACTIONS_RULE: u16 = 87;
pub const UPDATE_EVIDENCE_OVERWRITE_RULE: u16 = 88;
pub const UPDATE_EVIDENCE_UNGUARDED_RULE: u16 = 89;
pub const LOCK_SCOPE_RULE: u16 = 90;
pub const SHARED_WRITES_SHARED_RULE: u16 = 91;
pub const SHARED_WRITES_TEST_RULE: u16 = 92;
pub const UPSERT_TARGET_RULE: u16 = 93;

pub const DATABASE_RULES: &[u16] = &[
    53,
    54,
    55,
    56,
    57,
    58,
    59,
    60,
    OPERATION_KIND_RULE,
    RELATION_SIGNATURE_RULE,
    SQL_PAIRING_RULE,
    SQLX_OFFLINE_RULE,
    MIGRATION_STRUCTURE_RULE,
    UPSERT_OVERWRITE_RULE,
    WRITE_CLAUSES_FILTER_RULE,
    WRITE_CLAUSES_RETURNING_RULE,
    WRITE_CLAUSES_MUTATION_RULE,
    QUERY_MATERIALIZATION_RULE,
    IMPLICIT_ACTIONS_RULE,
    UPDATE_EVIDENCE_OVERWRITE_RULE,
    UPDATE_EVIDENCE_UNGUARDED_RULE,
    LOCK_SCOPE_RULE,
    SHARED_WRITES_SHARED_RULE,
    SHARED_WRITES_TEST_RULE,
    UPSERT_TARGET_RULE,
];

// Bind each finding to the public numeric rule used by the catalog.
#[derive(Clone, Copy)]
pub(crate) struct Risk {
    pub(crate) number: u16,
    pub(crate) code: &'static str,
    pub(crate) cause: &'static str,
}

pub(crate) const DEFAULT: Risk = Risk {
    number: 98,
    code: "IMPLICIT_CURRENT_DIRECTORY",
    cause: "Missing state can select an empty path or the working directory.",
};
pub(crate) const TREE: Risk = Risk {
    number: 99,
    code: "RECURSIVE_DELETION",
    cause: "This call can recursively remove a directory tree.",
};
pub(crate) const DELETE_ERROR: Risk = Risk {
    number: 100,
    code: "IGNORED_DELETION_FAILURE",
    cause: "This deletion can fail silently.",
};
pub(crate) const MIXED_CREATE: Risk = Risk {
    number: 101,
    code: "NONEXCLUSIVE_CREATION",
    cause: "This operation can both create a file and open an existing one.",
};
pub(crate) const OVERWRITE: Risk = Risk {
    number: 102,
    code: "FILE_OVERWRITE",
    cause: "This operation can truncate or replace an existing asset.",
};
pub(crate) const WRITE_ERROR: Risk = Risk {
    number: 104,
    code: "IGNORED_WRITE_FAILURE",
    cause: "This operation discards a write or synchronization failure.",
};
pub(crate) const REOPEN: Risk = Risk {
    number: 105,
    code: "PATH_CHECK_THEN_USE",
    cause: "A prior path check does not pin the object used by this mutation.",
};

// Shared file review limits and comment vocabulary for the language visitors.
pub(crate) const FILE_REVIEW_LIMIT: usize = 400;
pub(crate) const FILE_SPLIT_LIMIT: usize = 500;
pub(crate) const ONE_LINE: usize = 1;
pub(crate) const FILE_SPLIT_ACTION: &str = "Consider splitting the file by responsibility. Explain why keeping it together helps in its header with boring:reason[110].";
pub(crate) const PYRIGHT_DIRECTIVE: &str = "pyright: ignore";

// The module owner and its physical header consume the same opt-in field.
pub(crate) const MODULE_THEME: &str = "theme:";
