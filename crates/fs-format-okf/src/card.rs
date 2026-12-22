//! Pattern: Value Object + Registry of data (one card per page of the bundle, in `data/page-cards.toml`; the card is the only truth about whether a page is generated or hand-written).

use std::fmt::Write as _;

use serde::{Deserialize, Serialize};

/// Tracking value of a page the generator may write.
pub const GENERATED: &str = "generated";
/// Tracking value of a page written by hand: never written by the generator, never deleted.
pub const HAND: &str = "hand";

/// The card of one page. A PERSON fills `tracking`, `decided_by`, `decided_at`; the generator writes only `last_hash`, `last_at`, `generator`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct PageCard {
    /// Relative to the bundle folder.
    pub path: String,
    /// `generated` or `hand`.
    pub tracking: String,
    /// References like `repo:fs-data@main`.
    pub sources: Vec<String>,
    pub decided_by: String,
    /// UTC time.
    pub decided_at: String,
    /// SHA-256 of the page body, line endings normalised to LF.
    pub last_hash: String,
    pub last_at: String,
    /// `name@version` of what wrote the page last.
    pub generator: String,
    /// Optional, for hand pages.
    pub reason: String,
}

impl PageCard {
    /// True when a person has put their name and the time on the decision.
    #[must_use]
    pub fn is_decided(&self) -> bool {
        !self.decided_by.trim().is_empty() && !self.decided_at.trim().is_empty()
    }
}

#[derive(Deserialize)]
struct File {
    #[serde(default)]
    page: Vec<PageCard>,
}

/// Reads the card file.
///
/// # Errors
/// When the text is not a card file.
pub fn parse_cards(text: &str) -> Result<Vec<PageCard>, String> {
    toml::from_str::<File>(text)
        .map(|f| f.page)
        .map_err(|e| format!("page cards: {e}"))
}

fn q(text: &str) -> String {
    toml::Value::String(text.to_string()).to_string()
}

/// The card file text, one fixed layout, so a changed card is a small diff.
#[must_use]
pub fn cards_to_text(cards: &[PageCard]) -> String {
    let mut out = String::from("# One row per page of the bundle. A person fills tracking, decided_by and decided_at; the generator writes only last_hash, last_at and generator.\n");
    for c in cards {
        let list: Vec<String> = c.sources.iter().map(|s| q(s)).collect();
        let _ = write!(
            out,
            "\n[[page]]\npath = {}\ntracking = {}\nsources = [{}]\ndecided_by = {}\ndecided_at = {}\nlast_hash = {}\nlast_at = {}\ngenerator = {}\nreason = {}\n",
            q(&c.path), q(&c.tracking), list.join(", "), q(&c.decided_by), q(&c.decided_at),
            q(&c.last_hash), q(&c.last_at), q(&c.generator), q(&c.reason),
        );
    }
    out
}
