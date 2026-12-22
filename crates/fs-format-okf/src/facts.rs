//! Pattern: Value Object (typed values in the shape of the kind sheets `data/sheets/*.toml`; one struct per kind, field for field).

use serde::Serialize;

/// Kind Repo. An empty `version` is "none".
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
pub struct RepoFacts {
    pub name: String,
    /// The first README paragraph, lines joined by one space; empty without README.
    pub paragraph: String,
    pub has_checklist: bool,
    pub version: String,
    /// The key the version was read at, e.g. `[workspace.package] version`.
    pub version_key: String,
    pub version_file: String,
    pub head: String,
    /// Top-level entries, byte order, folders with a trailing slash.
    pub entries: Vec<String>,
    pub licences: Vec<String>,
    /// Unchecked `- [ ]` lines of CHECKLIST.md, verbatim.
    pub open: Vec<String>,
}

/// Kind Module.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
pub struct ModuleFacts {
    pub name: String,
    pub summary: String,
    pub version: String,
    pub commands: Vec<String>,
}

/// Kind Workflow.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
pub struct WorkflowFacts {
    pub name: String,
    pub summary: String,
    pub steps: Vec<String>,
}
