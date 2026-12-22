//! Pattern: Builder (throwaway reader: the files of an already cloned tree to [`RepoFacts`]; the clone and the run are not here, the reader is swapped for catalog data later).

use std::fs;
use std::path::Path;

use crate::conventions::conventions;
use crate::facts::RepoFacts;

/// The first paragraph of a README: after title and badge lines, up to the first blank line, lines joined by a space.
#[must_use]
pub fn first_paragraph(readme: &str) -> String {
    let mut out: Vec<&str> = vec![];
    for line in readme.lines() {
        let t = line.trim();
        let skip = t.starts_with('#') || t.starts_with("[![") || t.starts_with("<!--");
        if t.is_empty() || skip {
            if !out.is_empty() {
                break;
            }
            continue;
        }
        out.push(t);
    }
    out.join(" ")
}

fn table_version(text: &str, path: &[&str]) -> Option<String> {
    let table: toml::Table = toml::from_str(text).ok()?;
    let mut v = table.get(*path.first()?)?;
    let path = &path[1..];
    for key in path {
        v = v.get(key)?;
    }
    v.as_str().map(ToString::to_string)
}

/// (version, key, file) of the first source that has one.
fn version_of(dir: &Path) -> (String, String, String) {
    let read = |f: &str| fs::read_to_string(dir.join(f)).unwrap_or_default();
    let (cargo, scaffold) = (read("Cargo.toml"), read("scaffold.toml"));
    let tries: [(&str, &str, &[&str]); 3] = [
        ("Cargo.toml", &cargo, &["workspace", "package", "version"]),
        ("Cargo.toml", &cargo, &["package", "version"]),
        ("scaffold.toml", &scaffold, &["program", "version"]),
    ];
    let found = tries
        .into_iter()
        .find_map(|(file, text, path)| {
            table_version(text, path).map(|v| {
                let key = format!("[{}] version", path[..path.len() - 1].join("."));
                (v, key, file.to_string())
            })
        })
        .unwrap_or_default();
    found
}

fn entries_of(dir: &Path) -> Vec<String> {
    let mut entries: Vec<String> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            let is_dir = e.file_type().is_ok_and(|t| t.is_dir());
            (name != ".git").then(|| if is_dir { format!("{name}/") } else { name })
        })
        .collect();
    entries.sort();
    entries
}

/// Reads the facts of the tree in `dir`; `name` and `head` come from the caller.
#[must_use]
pub fn facts_from_tree(dir: &Path, name: &str, head: &str) -> RepoFacts {
    let c = conventions();
    let checklist = fs::read_to_string(dir.join("CHECKLIST.md"));
    let entries = entries_of(dir);
    let licences = entries
        .iter()
        .filter(|n| c.licence_prefixes.iter().any(|p| n.starts_with(p.as_str())))
        .cloned()
        .collect();
    let (version, version_key, version_file) = version_of(dir);
    RepoFacts {
        name: name.to_string(),
        paragraph: fs::read_to_string(dir.join("README.md"))
            .map_or_else(|_| String::new(), |r| first_paragraph(&r)),
        has_checklist: checklist.is_ok(),
        version,
        version_key,
        version_file,
        head: head.trim().to_string(),
        open: checklist
            .iter()
            .flat_map(|t| t.lines())
            .filter(|l| l.trim_start().starts_with(&c.words.open_mark))
            .map(|l| l.trim_end().to_string())
            .collect(),
        entries,
        licences,
    }
}
