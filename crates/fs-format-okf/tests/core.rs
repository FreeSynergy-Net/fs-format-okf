//! Pattern: Fake (fixture trees and pages in a tempdir; the sheets are read as the files they are).

use std::fs;
use std::path::Path;

use fs_format_okf::sheet::{parse, SHEETS};
use fs_format_okf::{
    facts_from_tree, facts_to_page, generated_of, is_generated, may_overwrite, module_to_page,
    page_to_facts, page_to_module, page_to_workflow, roundtrip, workflow_to_page, ModuleFacts,
    RepoFacts, Verdict, WorkflowFacts,
};
use serde::Serialize;

const README: &str = "# fs-x\n\nFirst line of the text.\nSecond line. Third.\n\nOther paragraph.\n";
const CHECK: &str =
    "- [x] done one\n- [ ] open one (owner: a)\n  - [ ] indented open\n- [x] done two\n";

fn tree(files: &[(&str, &str)]) -> tempfile::TempDir {
    let t = tempfile::tempdir().unwrap();
    for (n, c) in files {
        fs::create_dir_all(t.path().join(n).parent().unwrap()).unwrap();
        fs::write(t.path().join(n), c).unwrap();
    }
    fs::create_dir_all(t.path().join(".git")).unwrap();
    t
}

fn page_of(files: &[(&str, &str)]) -> String {
    let t = tree(files);
    facts_to_page(
        &facts_from_tree(t.path(), "fs-module-x", "0123456789abcdef"),
        "T",
    )
}

fn keys<T: Serialize + Default>() -> Vec<(String, String)> {
    let v = toml::Value::try_from(T::default()).unwrap();
    v.as_table()
        .unwrap()
        .iter()
        .map(|(k, v)| {
            let t = match v {
                toml::Value::String(_) => "text",
                toml::Value::Boolean(_) => "flag",
                toml::Value::Array(_) => "list",
                _ => "other",
            };
            (k.clone(), t.to_string())
        })
        .collect()
}

#[test]
fn conventions_parse() {
    assert!(fs_format_okf::conventions::conventions()
        .marker
        .contains("generated, do not edit"));
}

#[test]
fn structs_carry_exactly_the_sheet_fields() {
    let sheets: Vec<_> = SHEETS.iter().map(|s| parse(s).unwrap()).collect();
    let of = |kind: &str| {
        let s = sheets.iter().find(|s| s.kind == kind).unwrap();
        let mut f: Vec<_> = s
            .field
            .iter()
            .map(|f| (f.name.clone(), f.basic.clone()))
            .collect();
        f.sort();
        f
    };
    let sorted = |mut v: Vec<(String, String)>| {
        v.sort();
        v
    };
    assert_eq!(of("Repo"), sorted(keys::<RepoFacts>()));
    assert_eq!(of("Module"), sorted(keys::<ModuleFacts>()));
    assert_eq!(of("Workflow"), sorted(keys::<WorkflowFacts>()));
    assert!(sheets
        .iter()
        .all(|s| s.field.iter().all(|f| !f.label.is_empty())));
    for (file, text) in [
        ("repo", SHEETS[0]),
        ("module", SHEETS[1]),
        ("workflow", SHEETS[2]),
    ] {
        let on_disk =
            Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../data/sheets/{file}.toml"));
        assert_eq!(fs::read_to_string(on_disk).unwrap(), text);
    }
}

#[test]
fn repo_page_shape_and_open_lines() {
    let p = page_of(&[
        ("README.md", README),
        ("CHECKLIST.md", CHECK),
        ("LICENSE-MIT", ""),
        ("LICENSE-APACHE", ""),
        ("src/a.rs", ""),
    ]);
    let order: Vec<usize> = [
        "type: Repo",
        "## What it is",
        "## Contents",
        "## Licence",
        "## State",
        "## Open items",
    ]
    .iter()
    .map(|h| p.find(h).unwrap())
    .collect();
    assert!(order.windows(2).all(|w| w[0] < w[1]));
    assert!(p.contains("tags: [x, module]"));
    assert!(p.contains("description: \"First line of the text.\""));
    assert!(p.contains("- [ ] open one (owner: a)\n  - [ ] indented open"));
    assert!(!p.contains("done one"));
    assert!(p.contains("- `src/`") && !p.contains(".git"));
    assert!(p.contains("`LICENSE-APACHE` and `LICENSE-MIT` exist"));
    assert!(p.contains("head 01234567."));
    assert!(p.contains("<!-- generated, do not edit -->"));
    assert!(p.ends_with("(Claude).\n"));
}

#[test]
fn version_sources_and_none() {
    let ws = page_of(&[("Cargo.toml", "[workspace.package]\nversion = \"1.2.3\"\n")]);
    assert!(ws.contains("Version: 1.2.3 (`[workspace.package] version` in `Cargo.toml`)"));
    let pk = page_of(&[(
        "Cargo.toml",
        "[package]\nname = \"a\"\nversion = \"0.4.0\"\n",
    )]);
    assert!(pk.contains("Version: 0.4.0 (`[package] version` in `Cargo.toml`)"));
    let sc = page_of(&[("scaffold.toml", "[program]\nversion = \"0.0.1\"\n")]);
    assert!(sc.contains("Version: 0.0.1 (`[program] version` in `scaffold.toml`)"));
    assert!(page_of(&[]).contains("Version: none."));
}

#[test]
fn no_checklist_and_idempotent() {
    let a = page_of(&[("README.md", README)]);
    assert!(a.contains("No open items"));
    assert_eq!(a, page_of(&[("README.md", README)]));
}

#[test]
fn page_to_facts_to_page_is_stable() {
    let t = tree(&[
        ("README.md", README),
        ("CHECKLIST.md", CHECK),
        ("LICENSE-MIT", ""),
        ("Cargo.toml", "[package]\nversion = \"0.1.0\"\n"),
        ("docs/x", ""),
    ]);
    let facts = facts_from_tree(t.path(), "fs-lib-y", "abcdef0123456789");
    let page = facts_to_page(&facts, "2026-12-22T10:00:00Z");
    let back = page_to_facts(&page).unwrap();
    assert_eq!(back.open, facts.open);
    assert_eq!(back.entries, facts.entries);
    assert_eq!(back.version, "0.1.0");
    assert_eq!(facts_to_page(&back, "2026-12-22T10:00:00Z"), page);
}

#[test]
fn module_and_workflow_rows() {
    let m = ModuleFacts {
        name: "fs-module-t".into(),
        summary: "Tables. More.".into(),
        version: "0.1.0".into(),
        commands: vec!["record.add".into(), "record.edit".into()],
    };
    let p = module_to_page(&m, "T");
    assert_eq!(page_to_module(&p).unwrap(), m);
    assert_eq!(may_overwrite(&p), Verdict::Overwrite);
    let w = WorkflowFacts {
        name: "okf-refresh".into(),
        summary: "Refreshes the pages.".into(),
        steps: vec!["export".into(), "check".into()],
    };
    let p = workflow_to_page(&w, "T");
    assert_eq!(page_to_workflow(&p).unwrap(), w);
}

#[test]
fn guard_rows() {
    let page = page_of(&[("README.md", README)]);
    assert!(is_generated(&page));
    assert_eq!(generated_of(&page).unwrap().at, "T");
    assert_eq!(may_overwrite(&page), Verdict::Overwrite);
    let hand = "---\ntype: Repo\ntitle: \"x\"\n---\n\n# x\n\nText.\n";
    assert!(!is_generated(hand));
    assert_eq!(may_overwrite(hand), Verdict::HandWritten);
    let edited = page.replace("First line", "Changed line");
    assert_eq!(may_overwrite(&edited), Verdict::HandEdited);
    let no_hash = "---\ntype: Repo\ngenerated: {by: \"process:old\", at: \"T\"}\n---\n\n# x\n";
    assert_eq!(may_overwrite(no_hash), Verdict::HandEdited);
    let mixed = hand.replace("Text.", "<!-- generated, do not edit -->");
    assert_eq!(may_overwrite(&mixed), Verdict::HandEdited);
}

#[test]
fn roundtrip_over_a_folder() {
    let d = tempfile::tempdir().unwrap();
    let page = page_of(&[("README.md", README), ("CHECKLIST.md", CHECK)]);
    fs::write(d.path().join("a.md"), &page).unwrap();
    fs::write(d.path().join("hand.md"), "---\ntype: Rule\n---\n\n# r\n").unwrap();
    let r = roundtrip(d.path());
    assert!(r.is_green(), "{:?}", r.red);
    assert_eq!((r.checked, r.hand_written), (1, 1));
    fs::write(d.path().join("b.md"), page.replace("Third.", "Fourth.")).unwrap();
    let r = roundtrip(d.path());
    assert_eq!(r.red.len(), 1);
    assert_eq!(r.red[0].0, "b.md");
}

/// Oracle: with `OKF_ORACLE_DIR` (the old pages) and `OKF_ORACLE_OUT` set, every page is read and written again into the out folder.
#[test]
fn oracle_regenerates_old_pages() {
    let (Ok(from), Ok(to)) = (
        std::env::var("OKF_ORACLE_DIR"),
        std::env::var("OKF_ORACLE_OUT"),
    ) else {
        return;
    };
    fs::create_dir_all(&to).unwrap();
    for name in std::env::var("OKF_ORACLE_PAGES")
        .unwrap()
        .split_whitespace()
    {
        let old = fs::read_to_string(Path::new(&from).join(name)).unwrap();
        let at = generated_of(&old).map_or_else(String::new, |g| g.at);
        let facts = page_to_facts(&old).unwrap();
        fs::write(Path::new(&to).join(name), facts_to_page(&facts, &at)).unwrap();
    }
}
