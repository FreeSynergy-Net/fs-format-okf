//! Pattern: Specification (may the generator write this page? the answer comes from the page CARD, never from the page itself; no card, no write: fail closed).

use sha2::{Digest, Sha256};
use std::fmt::Write as _;

use crate::card::{PageCard, GENERATED, HAND};

/// What the generator may do with one page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    /// Generated card, decided, page unchanged since the last write (or not there yet): may be written.
    Overwrite,
    /// RED: generated card, but the page body differs from `last_hash`.
    HandEdited,
    /// No card: refused (fail closed), not red.
    NoCard,
    /// Hand page: never written, not red.
    Hand,
    /// The card has no `decided_by` or `decided_at` (or an unknown tracking): refused, not red.
    Undecided,
}

impl Verdict {
    /// Only a hand-edited derived page is red.
    #[must_use]
    pub fn is_red(self) -> bool {
        self == Verdict::HandEdited
    }
}

/// The text below the front matter (after the closing `---` line); the whole text when there is none.
#[must_use]
pub fn page_body(page: &str) -> &str {
    page.strip_prefix("---\n")
        .and_then(|r| r.find("\n---\n").map(|e| &r[e + 5..]))
        .unwrap_or(page)
}

/// SHA-256 (hex) of the page body, line endings normalised to LF first (a Windows checkout hashes the same).
#[must_use]
pub fn body_hash(page: &str) -> String {
    let lf = page.replace("\r\n", "\n");
    Sha256::digest(page_body(&lf).as_bytes())
        .iter()
        .fold(String::new(), |mut s, b| {
            let _ = write!(s, "{b:02x}");
            s
        })
}

/// The card of a path.
#[must_use]
pub fn card_of<'a>(cards: &'a [PageCard], path: &str) -> Option<&'a PageCard> {
    cards.iter().find(|c| c.path == path)
}

/// Decides what may happen to the page at `path`; `existing` is its text, `None` when it is not there yet.
#[must_use]
pub fn decide(cards: &[PageCard], path: &str, existing: Option<&str>) -> Verdict {
    let Some(card) = card_of(cards, path) else {
        return Verdict::NoCard;
    };
    if card.tracking == HAND {
        return Verdict::Hand;
    }
    if card.tracking != GENERATED || !card.is_decided() {
        return Verdict::Undecided;
    }
    match existing {
        None => Verdict::Overwrite,
        Some(text) if body_hash(text) == card.last_hash => Verdict::Overwrite,
        Some(_) => Verdict::HandEdited,
    }
}
