//! Pattern: Template Method (the writer rows for kinds Module and Workflow: a summary, then one list; small fixtures, the same frame as Repo).

use std::fmt::Write as _;

use crate::conventions::conventions;
use crate::facts::{ModuleFacts, WorkflowFacts};
use crate::page::{assemble, first_sentence, quote};

fn front(kind: &str, name: &str, summary: &str) -> String {
    let c = conventions();
    format!(
        "type: {kind}\ntitle: {}\ndescription: {}\nstatus: draft\nresource: {}/{name}\ntags: [{}]\nsources:\n  - resource: {}/{name}\n",
        quote(name),
        quote(&first_sentence(summary)),
        c.org_url,
        kind.to_lowercase(),
        c.org_url,
    )
}

fn list(items: &[String]) -> String {
    items.iter().fold(String::new(), |mut s, i| {
        let _ = writeln!(s, "- `{i}`");
        s
    })
}

/// A module page: What it is, Version, Commands.
#[must_use]
pub fn module_to_page(m: &ModuleFacts, at: &str) -> String {
    let w = &conventions().words;
    let body = format!(
        "# {}\n\n## {}\n\n{}\n\n## {}\n\n{}\n\n## {}\n\n{}\n{}\n",
        m.name,
        w.what,
        m.summary,
        w.version,
        m.version,
        w.commands,
        list(&m.commands),
        w.signature
    );
    assemble(&front("Module", &m.name, &m.summary), &body, at)
}

/// A workflow page: What it is, Steps.
#[must_use]
pub fn workflow_to_page(wf: &WorkflowFacts, at: &str) -> String {
    let w = &conventions().words;
    let body = format!(
        "# {}\n\n## {}\n\n{}\n\n## {}\n\n{}\n{}\n",
        wf.name,
        w.what,
        wf.summary,
        w.steps,
        list(&wf.steps),
        w.signature
    );
    assemble(&front("Workflow", &wf.name, &wf.summary), &body, at)
}
