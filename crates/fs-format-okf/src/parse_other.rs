//! Pattern: Interpreter (the reader rows for kinds Module and Workflow).

use crate::conventions::conventions;
use crate::facts::{ModuleFacts, WorkflowFacts};
use crate::page::{section, title_of};

fn items(text: &str) -> Vec<String> {
    text.lines()
        .filter_map(|l| l.strip_prefix("- `").and_then(|r| r.strip_suffix('`')))
        .map(ToString::to_string)
        .collect()
}

/// Reads a module page.
#[must_use]
pub fn page_to_module(page: &str) -> Option<ModuleFacts> {
    let w = &conventions().words;
    Some(ModuleFacts {
        name: title_of(page)?.to_string(),
        summary: section(page, &w.what).to_string(),
        version: section(page, &w.version).to_string(),
        commands: items(section(page, &w.commands)),
    })
}

/// Reads a workflow page.
#[must_use]
pub fn page_to_workflow(page: &str) -> Option<WorkflowFacts> {
    let w = &conventions().words;
    Some(WorkflowFacts {
        name: title_of(page)?.to_string(),
        summary: section(page, &w.what).to_string(),
        steps: items(section(page, &w.steps)),
    })
}
