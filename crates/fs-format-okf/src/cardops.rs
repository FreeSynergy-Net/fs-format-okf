//! Pattern: Command (the only changes the generator makes to the card file: the three fields it owns; never `tracking`, `decided_by`, `decided_at`, never a new card).

use std::fs;
use std::path::Path;

use crate::card::{PageCard, GENERATED};
use crate::guard::body_hash;

/// `name@version` of this crate, for the `generator` field.
#[must_use]
pub fn generator_name() -> String {
    format!("fs-format-okf@{}", env!("CARGO_PKG_VERSION"))
}

/// The card of `path` after the generator wrote `page`: only `last_hash`, `last_at`, `generator` change.
#[must_use]
pub fn record_write(
    cards: &[PageCard],
    path: &str,
    page: &str,
    at: &str,
    generator: &str,
) -> Vec<PageCard> {
    cards
        .iter()
        .map(|c| {
            if c.path == path {
                PageCard {
                    last_hash: body_hash(page),
                    last_at: at.to_string(),
                    generator: generator.to_string(),
                    ..c.clone()
                }
            } else {
                c.clone()
            }
        })
        .collect()
}

/// One-time adoption: every generated card without `last_hash` whose page exists records the hash of the existing body.
#[must_use]
pub fn adopt(cards: &[PageCard], bundle: &Path, at: &str, generator: &str) -> Vec<PageCard> {
    cards
        .iter()
        .map(|c| match fs::read_to_string(bundle.join(&c.path)) {
            Ok(text) if c.tracking == GENERATED && c.last_hash.is_empty() => {
                record_write(std::slice::from_ref(c), &c.path, &text, at, generator).remove(0)
            }
            _ => c.clone(),
        })
        .collect()
}

/// Generated pages whose source is gone: a card has a source that is not in `existing_sources`. Only a list for a person; a hand page is never listed, nothing is deleted.
#[must_use]
pub fn stale(cards: &[PageCard], existing_sources: &[String]) -> Vec<String> {
    cards
        .iter()
        .filter(|c| c.tracking == GENERATED)
        .filter(|c| c.sources.iter().any(|s| !existing_sources.contains(s)))
        .map(|c| c.path.clone())
        .collect()
}
