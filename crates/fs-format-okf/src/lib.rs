//! Pattern: Facade (plain functions, no trait, no CLI: [`reader`] reads a cloned tree into typed values, [`render`] writes the pages, [`parse`] reads them back, [`guard`] says whether a page may be overwritten, [`roundtrip`] is the read-back check; sheets and conventions are data files).

pub mod conventions;
pub mod facts;
pub mod guard;
pub mod page;
pub mod parse;
pub mod parse_other;
pub mod reader;
pub mod render;
pub mod render_other;
pub mod roundtrip;
pub mod sheet;

pub use facts::{ModuleFacts, RepoFacts, WorkflowFacts};
pub use guard::{body_hash, generated_of, is_generated, may_overwrite, Generated, Verdict};
pub use parse::page_to_facts;
pub use parse_other::{page_to_module, page_to_workflow};
pub use reader::facts_from_tree;
pub use render::facts_to_page;
pub use render_other::{module_to_page, workflow_to_page};
pub use roundtrip::{roundtrip, RoundTrip};
