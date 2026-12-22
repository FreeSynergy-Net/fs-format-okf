//! Pattern: Registry of data (`data/conventions.toml` is read once; every word and rule of a page comes from it).

use std::sync::OnceLock;

use serde::Deserialize;

/// The words of a page.
#[derive(Debug, Deserialize)]
pub struct Words {
    pub what: String,
    pub contents: String,
    pub contents_link: String,
    pub licence: String,
    pub state: String,
    pub open: String,
    pub version: String,
    pub commands: String,
    pub steps: String,
    pub signature: String,
    pub no_readme: String,
    pub no_items: String,
    pub open_lead: String,
    pub no_licence: String,
    pub no_version: String,
    pub version_label: String,
    pub branch_label: String,
    pub head_label: String,
    pub open_mark: String,
}

/// The conventions of an OKF page.
#[derive(Debug, Deserialize)]
pub struct Conventions {
    pub marker: String,
    pub org_url: String,
    pub branch: String,
    pub short_sha: usize,
    pub default_kind: String,
    pub required: Vec<String>,
    pub kinds: Vec<[String; 2]>,
    pub licence_prefixes: Vec<String>,
    pub words: Words,
}

/// The conventions of this build.
///
/// # Panics
/// Never at run time: the file is embedded and a test parses it.
#[must_use]
pub fn conventions() -> &'static Conventions {
    static C: OnceLock<Conventions> = OnceLock::new();
    C.get_or_init(|| {
        toml::from_str(include_str!("../../../data/conventions.toml"))
            .expect("data/conventions.toml is valid (test conventions_parse)")
    })
}

/// The front matter keys a page lacks.
#[must_use]
pub fn missing_front_matter(page: &str) -> Vec<String> {
    let front = page
        .strip_prefix("---\n")
        .and_then(|r| r.find("\n---\n").map(|e| &r[..e]))
        .unwrap_or_default();
    conventions()
        .required
        .iter()
        .filter(|k| !front.lines().any(|l| l.starts_with(&format!("{k}:"))))
        .cloned()
        .collect()
}
