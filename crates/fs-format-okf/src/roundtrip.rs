//! Pattern: Specification (the read-back check of the format: export, import, compare; the docs check calls [`roundtrip`]).

use std::fs;
use std::path::Path;

use crate::conventions::missing_front_matter;
use crate::guard::{generated_of, may_overwrite, Verdict};
use crate::page::kind_of;
use crate::parse::page_to_facts;
use crate::parse_other::{page_to_module, page_to_workflow};
use crate::render::facts_to_page;
use crate::render_other::{module_to_page, workflow_to_page};

/// The result of a read-back over a folder of pages.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct RoundTrip {
    /// Generated pages that were read back.
    pub checked: usize,
    /// Hand-written pages, left alone.
    pub hand_written: usize,
    /// (file, reason) of every red finding.
    pub red: Vec<(String, String)>,
}

impl RoundTrip {
    /// True when nothing is red.
    #[must_use]
    pub fn is_green(&self) -> bool {
        self.red.is_empty()
    }
}

/// Regenerates a page from itself; `None` when its kind is not known.
fn again(page: &str, at: &str) -> Option<String> {
    match kind_of(page)? {
        "Repo" => page_to_facts(page).map(|f| facts_to_page(&f, at)),
        "Module" => page_to_module(page).map(|m| module_to_page(&m, at)),
        "Workflow" => page_to_workflow(page).map(|w| workflow_to_page(&w, at)),
        _ => None,
    }
}

/// Reads every `*.md` page of `dir`: a hand-written page is skipped, a hand-edited derived page is red, a generated page must come back byte for byte.
#[must_use]
pub fn roundtrip(dir: &Path) -> RoundTrip {
    let mut out = RoundTrip::default();
    let mut files: Vec<_> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "md"))
        .collect();
    files.sort();
    for p in files {
        let name = p
            .file_name()
            .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
        let Ok(text) = fs::read_to_string(&p) else {
            out.red.push((name, "cannot be read".into()));
            continue;
        };
        let reason = match may_overwrite(&text) {
            Verdict::HandWritten => {
                out.hand_written += 1;
                continue;
            }
            Verdict::HandEdited => Some("hand-edited derived page".to_string()),
            Verdict::Overwrite => {
                let at = generated_of(&text).map_or_else(String::new, |g| g.at);
                let missing = missing_front_matter(&text);
                if !missing.is_empty() {
                    Some(format!("front matter lacks {}", missing.join(", ")))
                } else if again(&text, &at).as_deref() == Some(text.as_str()) {
                    None
                } else {
                    Some("does not come back byte for byte".to_string())
                }
            }
        };
        out.checked += 1;
        if let Some(r) = reason {
            out.red.push((name, r));
        }
    }
    out
}
