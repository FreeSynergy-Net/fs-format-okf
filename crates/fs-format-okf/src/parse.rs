//! Pattern: Interpreter (reads a Repo page back into [`RepoFacts`]; a hand-written page is read as far as it follows the shape).

use crate::conventions::conventions;
use crate::facts::RepoFacts;
use crate::page::{section, title_of};

fn quoted(line: &str) -> Option<&str> {
    let a = line.find('`')? + 1;
    let b = a + line[a..].find('`')?;
    Some(&line[a..b])
}

/// (version, key, file) of the `Version:` line of the State section.
fn version(page: &str) -> (String, String, String) {
    let w = &conventions().words;
    let state = section(page, &w.state);
    let Some(line) = state
        .lines()
        .find_map(|l| l.strip_prefix(w.version_label.as_str()))
    else {
        return Default::default();
    };
    let value = line
        .split(" (`")
        .next()
        .unwrap_or_default()
        .trim_end_matches('.')
        .trim();
    if value == w.no_version {
        return Default::default();
    }
    let parts: Vec<&str> = line.split('`').collect();
    let at = |i: usize| parts.get(i).unwrap_or(&"").to_string();
    (value.to_string(), at(1), at(3))
}

fn head(page: &str) -> String {
    let w = &conventions().words;
    section(page, &w.state)
        .lines()
        .find_map(|l| l.split_once(w.head_label.as_str()).map(|(_, h)| h))
        .map_or_else(String::new, |h| h.trim_end_matches('.').trim().to_string())
}

/// Reads a Repo page into facts; `None` when the page has no `# name` title.
#[must_use]
pub fn page_to_facts(page: &str) -> Option<RepoFacts> {
    let c = conventions();
    let w = &c.words;
    let what = section(page, &w.what);
    let (version, version_key, version_file) = version(page);
    Some(RepoFacts {
        name: title_of(page)?.to_string(),
        paragraph: if what == w.no_readme {
            String::new()
        } else {
            what.to_string()
        },
        has_checklist: page.contains("/CHECKLIST.md\n"),
        version,
        version_key,
        version_file,
        head: head(page),
        entries: section(page, &w.contents)
            .lines()
            .filter(|l| l.starts_with("- `"))
            .filter_map(|l| quoted(l).map(ToString::to_string))
            .collect(),
        licences: section(page, &w.licence)
            .split('`')
            .skip(1)
            .step_by(2)
            .filter(|n| c.licence_prefixes.iter().any(|p| n.starts_with(p.as_str())))
            .map(ToString::to_string)
            .collect(),
        open: section(page, &w.open)
            .lines()
            .filter(|l| l.trim_start().starts_with(&w.open_mark))
            .map(ToString::to_string)
            .collect(),
    })
}
