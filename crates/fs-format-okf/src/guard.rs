//! Pattern: Specification (is a page ours, and unchanged since we wrote it: the SHA-256 of the text below the front matter is recorded in `generated`, next to the marker; a page is generated OR hand-written, never mixed).

use std::fmt::Write as _;

use sha2::{Digest, Sha256};

use crate::conventions::conventions;

/// The generation record of a page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Generated {
    pub by: String,
    pub at: String,
    /// `None` for a page of an older process that recorded none.
    pub hash: Option<String>,
}

/// May a page be overwritten?
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    /// Generated and unchanged: may be rewritten.
    Overwrite,
    /// No `generated` record and no marker: written by hand, never touched.
    HandWritten,
    /// RED: generated, but the body differs from the recorded hash, the hash or the marker is missing, or the marker is there without a record (mixed).
    HandEdited,
}

/// Front matter text and the text below it (after the closing `---` line).
pub(crate) fn split(page: &str) -> Option<(&str, &str)> {
    let rest = page.strip_prefix("---\n")?;
    let end = rest.find("\n---\n")?;
    Some((&rest[..end], &rest[end + 5..]))
}

/// SHA-256 (hex) of the page text below the front matter.
#[must_use]
pub fn body_hash(body: &str) -> String {
    Sha256::digest(body.as_bytes())
        .iter()
        .fold(String::new(), |mut s, b| {
            let _ = write!(s, "{b:02x}");
            s
        })
}

fn field(record: &str, key: &str) -> Option<String> {
    let at = record.find(&format!("{key}: \""))? + key.len() + 3;
    let len = record[at..].find('"')?;
    Some(record[at..at + len].to_string())
}

/// The `generated: {by, at, hash}` record of a page, if it has one.
#[must_use]
pub fn generated_of(page: &str) -> Option<Generated> {
    let (front, _) = split(page)?;
    let line = front.lines().find(|l| l.starts_with("generated:"))?;
    Some(Generated {
        by: field(line, "by")?,
        at: field(line, "at").unwrap_or_default(),
        hash: field(line, "hash"),
    })
}

/// True when the page has a `generated` record.
#[must_use]
pub fn is_generated(page: &str) -> bool {
    generated_of(page).is_some()
}

/// Tells whether `existing` may be overwritten by a new generation.
#[must_use]
pub fn may_overwrite(existing: &str) -> Verdict {
    let body = split(existing).map_or("", |(_, b)| b);
    let marked = body.contains(&conventions().marker);
    match generated_of(existing) {
        None if marked => Verdict::HandEdited,
        None => Verdict::HandWritten,
        Some(g) if marked && g.hash.as_deref() == Some(&body_hash(body)) => Verdict::Overwrite,
        Some(_) => Verdict::HandEdited,
    }
}
