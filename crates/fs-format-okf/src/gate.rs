//! Pattern: Specification (M2: a change of the card file that widens what the generator may write needs a named person in the commit message).

use std::collections::BTreeSet;

use crate::card::{PageCard, GENERATED, HAND};
use crate::guard::card_of;

/// The gate result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GateVerdict {
    Green,
    /// One line per finding.
    Red(Vec<String>),
}

/// Paths the message names as decided: a line `page-card: <path> decided by <person>`.
fn authorised(message: &str) -> BTreeSet<String> {
    message
        .lines()
        .filter_map(|l| l.trim().strip_prefix("page-card: "))
        .filter_map(|r| r.split_once(" decided by "))
        .filter(|(_, who)| !who.trim().is_empty())
        .map(|(p, _)| p.trim().to_string())
        .collect()
}

/// RED when a card flips hand to generated, a card is deleted, or a generated card is added, unless the message authorises that path.
/// A change of `last_hash`, `last_at` or `generator` alone is green.
#[must_use]
pub fn check_card_changes(old: &[PageCard], new: &[PageCard], message: &str) -> GateVerdict {
    let ok = authorised(message);
    let mut red = vec![];
    let mut flag = |path: &str, what: &str| {
        if !ok.contains(path) {
            red.push(format!(
                "{path}: {what} without a `page-card: {path} decided by <person>` line"
            ));
        }
    };
    for o in old {
        match card_of(new, &o.path) {
            None => flag(&o.path, "card deleted"),
            Some(n) if o.tracking == HAND && n.tracking == GENERATED => {
                flag(&o.path, "hand page made generated");
            }
            Some(_) => {}
        }
    }
    for n in new
        .iter()
        .filter(|n| card_of(old, &n.path).is_none() && n.tracking == GENERATED)
    {
        flag(&n.path, "generated card added");
    }
    if red.is_empty() {
        GateVerdict::Green
    } else {
        GateVerdict::Red(red)
    }
}
