//! Pattern: Template Method (the WRITER for kind Repo, the future export function: [`RepoFacts`] to page text; same facts and `at` give the same bytes).

use std::fmt::Write as _;

use crate::conventions::conventions;
use crate::facts::RepoFacts;
use crate::page::{assemble, first_sentence, quote};

fn tags(name: &str) -> String {
    let c = conventions();
    let (prefix, kind) = c
        .kinds
        .iter()
        .find(|[p, _]| name.starts_with(p.as_str()))
        .map_or(("fs-", c.default_kind.as_str()), |[p, k]| {
            (p.as_str(), k.as_str())
        });
    format!("{}, {kind}", name.trim_start_matches(prefix))
}

fn sources(f: &RepoFacts, short: &str) -> String {
    let base = format!("{}/{}", conventions().org_url, f.name);
    let mut files: Vec<&str> = vec![];
    if !f.paragraph.is_empty() {
        files.push("README.md");
    }
    if f.has_checklist {
        files.push("CHECKLIST.md");
    }
    if !f.version_file.is_empty() {
        files.push(&f.version_file);
    }
    let mut out = String::from("sources:\n");
    for p in files {
        let _ = writeln!(out, "  - resource: {base}/blob/{short}/{p}");
    }
    let _ = writeln!(out, "  - resource: {base}/tree/{short}");
    out
}

fn licence(f: &RepoFacts) -> String {
    let names: Vec<String> = f.licences.iter().map(|l| format!("`{l}`")).collect();
    match names.split_last() {
        None => conventions().words.no_licence.clone(),
        Some((last, [])) => format!("{last} exists at the top level."),
        Some((last, rest)) => format!("{} and {last} exist at the top level.", rest.join(", ")),
    }
}

fn version_line(f: &RepoFacts) -> String {
    let w = &conventions().words;
    if f.version.is_empty() {
        format!("{}{}.", w.version_label, w.no_version)
    } else {
        format!(
            "{}{} (`{}` in `{}`).",
            w.version_label, f.version, f.version_key, f.version_file
        )
    }
}

fn body(f: &RepoFacts, short: &str) -> String {
    let c = conventions();
    let w = &c.words;
    let what = if f.paragraph.is_empty() {
        &w.no_readme
    } else {
        &f.paragraph
    };
    let contents = f.entries.iter().fold(String::new(), |mut s, e| {
        let _ = writeln!(s, "- `{e}`");
        s
    });
    let open = if f.open.is_empty() {
        w.no_items.clone()
    } else {
        format!("{}\n\n{}", w.open_lead, f.open.join("\n"))
    };
    format!(
        "# {n}\n\n## {}\n\n{what}\n\n## {}\n\n{contents}\n## {}\n\n{lic}\n\n## {}\n\n{ver}\n{}{}`, {}{short}.\n\n## {}\n\n{open}\n\n{}\n",
        w.what, w.contents, w.licence, w.state, w.branch_label, c.branch, w.head_label, w.open, w.signature,
        n = f.name,
        lic = licence(f),
        ver = version_line(f),
    )
}

/// The whole page of a repo.
#[must_use]
pub fn facts_to_page(f: &RepoFacts, at: &str) -> String {
    let c = conventions();
    let short: String = f.head.chars().take(c.short_sha).collect();
    let desc = if f.paragraph.is_empty() {
        c.words.no_readme.clone()
    } else {
        first_sentence(&f.paragraph)
    };
    let front = format!(
        "type: Repo\ntitle: {}\ndescription: {}\nstatus: draft\nresource: {}/{}\ntags: [{}]\n{}",
        quote(&f.name),
        quote(&desc),
        c.org_url,
        f.name,
        tags(&f.name),
        sources(f, &short),
    );
    assemble(&front, &body(f, &short), at)
}
