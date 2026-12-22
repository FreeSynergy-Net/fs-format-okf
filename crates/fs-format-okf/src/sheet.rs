//! Pattern: Registry of data (the kind sheets `data/sheets/*.toml`: kind, fields, basic type, label name; the structs of [`crate::facts`] carry exactly these fields).

use serde::Deserialize;

/// One field of a kind.
#[derive(Debug, Deserialize, PartialEq, Eq)]
pub struct Field {
    pub name: String,
    /// `text`, `flag` or `list`.
    #[serde(rename = "type")]
    pub basic: String,
    pub label: String,
}

/// The sheet of one kind.
#[derive(Debug, Deserialize)]
pub struct Sheet {
    pub kind: String,
    pub field: Vec<Field>,
}

/// The four sheets, as embedded.
pub const SHEETS: [&str; 4] = [
    include_str!("../../../data/sheets/repo.toml"),
    include_str!("../../../data/sheets/module.toml"),
    include_str!("../../../data/sheets/workflow.toml"),
    include_str!("../../../data/sheets/page-card.toml"),
];

/// Reads one sheet.
///
/// # Errors
/// When the text is not a sheet.
pub fn parse(text: &str) -> Result<Sheet, String> {
    toml::from_str(text).map_err(|e| format!("sheet: {e}"))
}
