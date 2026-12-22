//! Pattern: Specification (the read-back check of the format: export, import, compare, for the pages the cards say are generated; the docs check calls [`roundtrip`]).

use std::fs;
use std::path::Path;

use crate::card::PageCard;
use crate::conventions::missing_front_matter;
use crate::guard::{decide, Verdict};
use crate::page::kind_of;
use crate::parse::page_to_facts;
use crate::parse_other::{page_to_module, page_to_workflow};
use crate::render::facts_to_page;
use crate::render_other::{module_to_page, workflow_to_page};

/// The result of a read-back over a bundle.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct RoundTrip {
    /// Generated pages that were read back.
    pub checked: usize,
    /// Cards that were left alone: hand, undecided, no page yet, unreadable kind.
    pub skipped: usize,
    /// Tracked pages somebody wrote: they would be overwritten again (and logged), not red.
    pub restored: Vec<String>,
    /// (path, reason) of every red finding.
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
fn again(page: &str) -> Option<String> {
    match kind_of(page)? {
        "Repo" => page_to_facts(page).map(|f| facts_to_page(&f)),
        "Module" => page_to_module(page).map(|m| module_to_page(&m)),
        "Workflow" => page_to_workflow(page).map(|w| workflow_to_page(&w)),
        _ => None,
    }
}

/// For every card: a hand page, an undecided card and a page without a card are skipped; a tracked page somebody wrote is listed in `restored` (not red); a generated page must come back byte for byte (LF).
#[must_use]
pub fn roundtrip(bundle: &Path, cards: &[PageCard]) -> RoundTrip {
    let mut out = RoundTrip::default();
    for card in cards {
        let Ok(text) = fs::read_to_string(bundle.join(&card.path)) else {
            out.skipped += 1;
            continue;
        };
        match decide(cards, &card.path, Some(&text)) {
            Verdict::Restore => out.restored.push(card.path.clone()),
            Verdict::Overwrite => {
                out.checked += 1;
                let missing = missing_front_matter(&text);
                let lf = text.replace("\r\n", "\n");
                if !missing.is_empty() {
                    out.red.push((
                        card.path.clone(),
                        format!("front matter lacks {}", missing.join(", ")),
                    ));
                } else if again(&lf).as_deref() != Some(lf.as_str()) {
                    out.red
                        .push((card.path.clone(), "does not come back byte for byte".into()));
                }
            }
            _ => out.skipped += 1,
        }
    }
    out
}
