//! Pattern: Template Method (the shared frame of every generated page: front matter with `generated: {by, at, hash}`, then the marker and the body; the hash covers everything below the front matter).

use crate::conventions::conventions;
use crate::guard::body_hash;

/// Builds a page from its front matter lines (each ends with a newline, `generated` is added) and its body (starts with `# name`).
#[must_use]
pub fn assemble(front: &str, body: &str, at: &str) -> String {
    let c = conventions();
    let text = format!("\n{}\n\n{body}", c.marker);
    format!(
        "---\n{front}generated: {{by: \"{}\", at: \"{at}\", hash: \"{}\"}}\n---\n{text}",
        c.generated_by,
        body_hash(&text),
    )
}

/// The text of `## title` up to the next `## ` heading, trimmed.
#[must_use]
pub fn section<'a>(page: &'a str, title: &str) -> &'a str {
    let head = format!("\n## {title}\n");
    let Some(at) = page.find(&head) else {
        return "";
    };
    let rest = &page[at + head.len()..];
    rest.find("\n## ").map_or(rest, |e| &rest[..e]).trim()
}

/// The `type:` of a page.
#[must_use]
pub fn kind_of(page: &str) -> Option<&str> {
    page.lines()
        .find_map(|l| l.strip_prefix("type: "))
        .map(str::trim)
}

/// The name in the `# name` title.
#[must_use]
pub fn title_of(page: &str) -> Option<&str> {
    page.lines()
        .find_map(|l| l.strip_prefix("# "))
        .map(str::trim)
}

/// The first sentence of a text (up to the first full stop and a space, kept).
#[must_use]
pub fn first_sentence(text: &str) -> String {
    text.find(". ")
        .map_or_else(|| text.to_string(), |i| text[..=i].to_string())
}

/// A text as a double quoted front matter value.
#[must_use]
pub fn quote(text: &str) -> String {
    format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\""))
}
