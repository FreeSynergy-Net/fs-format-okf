//! Pattern: Facade (plain functions, no trait, no CLI: [`reader`] reads a cloned tree into typed values, [`render`] writes the pages, [`parse`] reads them back, [`guard`] decides from the page card whether a page may be written, [`gate`] checks changes of the card file, [`roundtrip`] is the read-back check; sheets and conventions are data files).

pub mod card;
pub mod cardops;
pub mod conventions;
pub mod facts;
pub mod gate;
pub mod guard;
pub mod page;
pub mod parse;
pub mod parse_other;
pub mod reader;
pub mod render;
pub mod render_other;
pub mod restore;
pub mod roundtrip;
pub mod sheet;

pub use card::{cards_to_text, parse_cards, PageCard};
pub use cardops::{adopt, generator_name, record_write, stale};
pub use facts::{ModuleFacts, RepoFacts, WorkflowFacts};
pub use gate::{check_card_changes, GateVerdict};
pub use guard::{body_hash, decide, page_body, Verdict};
pub use parse::page_to_facts;
pub use parse_other::{page_to_module, page_to_workflow};
pub use reader::facts_from_tree;
pub use render::facts_to_page;
pub use render_other::{module_to_page, workflow_to_page};
pub use restore::{restore_log_line, restore_record, restore_side_name, RestoreRecord};
pub use roundtrip::{roundtrip, RoundTrip};
