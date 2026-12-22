//! Pattern: Command (the record of one restore: a tracked page somebody wrote is overwritten again, and what was there is never lost; the core only BUILDS the record, the line and the side file name, the caller writes them).

use crate::guard::body_hash;

/// Who, when and what: the foreign content is kept whole.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RestoreRecord {
    pub path: String,
    pub foreign_hash: String,
    pub foreign_text: String,
    pub at: String,
    pub who: String,
}

/// Builds the record; an empty `who` is "unknown", never invented.
#[must_use]
pub fn restore_record(path: &str, foreign_text: &str, now: &str, who: &str) -> RestoreRecord {
    let who = who.trim();
    RestoreRecord {
        path: path.to_string(),
        foreign_hash: body_hash(foreign_text),
        foreign_text: foreign_text.to_string(),
        at: now.to_string(),
        who: if who.is_empty() {
            "unknown".into()
        } else {
            who.to_string()
        },
    }
}

/// The name of the side file for the foreign content: the path with `/` as `__`, the first 12 characters of the hash, `.foreign`. Only letters, digits, `.`, `-` and `_` are kept, so any path gives a safe name.
#[must_use]
pub fn restore_side_name(r: &RestoreRecord) -> String {
    let flat: String = r
        .path
        .chars()
        .map(|c| match c {
            '/' | '\\' => "__".to_string(),
            c if c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_') => c.to_string(),
            _ => "_".to_string(),
        })
        .collect();
    let short: String = r.foreign_hash.chars().take(12).collect();
    format!("{flat}.{short}.foreign")
}

/// One log line: when, who, path, foreign hash, side file name (tab separated).
#[must_use]
pub fn restore_log_line(r: &RestoreRecord) -> String {
    format!(
        "{}\t{}\t{}\t{}\t{}",
        r.at,
        r.who,
        r.path,
        r.foreign_hash,
        restore_side_name(r)
    )
}
