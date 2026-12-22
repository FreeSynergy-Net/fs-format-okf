//! Pattern: Fake (cards and pages in a tempdir; one row per verdict and per rule of the card guard).

use std::fs;

use fs_format_okf::{
    adopt, body_hash, cards_to_text, check_card_changes, decide, facts_to_page, parse_cards,
    record_write, restore_log_line, restore_record, restore_side_name, roundtrip, stale,
    GateVerdict, PageCard, RepoFacts, Verdict,
};

fn card(path: &str, tracking: &str) -> PageCard {
    PageCard {
        path: path.into(),
        tracking: tracking.into(),
        decided_by: "A Person".into(),
        decided_at: "2026-12-22T10:00:00Z".into(),
        ..PageCard::default()
    }
}

fn page(name: &str) -> String {
    let f = RepoFacts {
        name: name.into(),
        paragraph: "Text here. More.".into(),
        head: "0123456789".into(),
        ..RepoFacts::default()
    };
    facts_to_page(&f)
}

#[test]
fn one_row_per_verdict() {
    let p = page("fs-a");
    let mut gen = card("repos/fs-a.md", "generated");
    gen.last_hash = body_hash(&p);
    let mut open = card("repos/fs-b.md", "generated");
    open.decided_by.clear();
    let cards = vec![gen, card("decisions/x.md", "hand"), open];
    assert_eq!(decide(&cards, "nowhere.md", Some(&p)), Verdict::NoCard);
    assert_eq!(
        decide(&cards, "decisions/x.md", Some("hand text")),
        Verdict::Hand
    );
    assert_eq!(decide(&cards, "repos/fs-b.md", None), Verdict::Undecided);
    assert_eq!(
        decide(&cards, "repos/fs-a.md", Some(&p)),
        Verdict::Overwrite
    );
    assert_eq!(decide(&cards, "repos/fs-a.md", None), Verdict::Overwrite);
    let edited = p.replace("Text here", "Changed");
    assert_eq!(
        decide(&cards, "repos/fs-a.md", Some(&edited)),
        Verdict::Restore
    );
    let mut blank = card("repos/fs-c.md", "generated");
    blank.decided_at = " ".into();
    assert_eq!(decide(&[blank], "repos/fs-c.md", None), Verdict::Undecided);
}

#[test]
fn hash_is_the_same_with_windows_line_endings() {
    let p = page("fs-a");
    let crlf = p.replace('\n', "\r\n");
    assert_eq!(body_hash(&p), body_hash(&crlf));
    let mut c = card("repos/fs-a.md", "generated");
    c.last_hash = body_hash(&p);
    assert_eq!(
        decide(&[c], "repos/fs-a.md", Some(&crlf)),
        Verdict::Overwrite
    );
}

#[test]
fn front_matter_does_not_count_in_the_hash() {
    let p = page("fs-a");
    assert_eq!(
        body_hash(&p),
        body_hash(&p.replace("status: draft", "status: final"))
    );
    assert!(!p.contains("generated:"));
    assert!(p.contains("<!-- generated, do not edit -->"));
}

#[test]
fn record_write_and_adopt_touch_only_the_three_fields() {
    let d = tempfile::tempdir().unwrap();
    fs::create_dir_all(d.path().join("repos")).unwrap();
    fs::write(d.path().join("repos/fs-a.md"), page("fs-a")).unwrap();
    fs::write(d.path().join("repos/fs-h.md"), "hand").unwrap();
    let mut a = card("repos/fs-a.md", "generated");
    a.sources = vec!["repo:fs-a@main".into()];
    let cards = vec![
        a.clone(),
        card("repos/fs-h.md", "hand"),
        card("repos/fs-none.md", "generated"),
    ];
    let out = adopt(&cards, d.path(), "T1", "g@1");
    assert_eq!(out[0].last_hash, body_hash(&page("fs-a")));
    assert_eq!(
        (out[0].last_at.as_str(), out[0].generator.as_str()),
        ("T1", "g@1")
    );
    let same = PageCard {
        last_hash: String::new(),
        last_at: String::new(),
        generator: String::new(),
        ..out[0].clone()
    };
    assert_eq!(same, a);
    assert_eq!(out[1], cards[1]);
    assert_eq!(out[2], cards[2]);
    assert_eq!(out.len(), cards.len());
    let again = adopt(&out, d.path(), "T2", "g@2");
    assert_eq!(again, out);
    let w = record_write(&cards, "repos/fs-none.md", "x", "T3", "g@3");
    assert_eq!(w[2].last_hash, body_hash("x"));
    assert_eq!(
        PageCard {
            last_hash: String::new(),
            last_at: String::new(),
            generator: String::new(),
            ..w[2].clone()
        },
        cards[2]
    );
    assert_eq!((&w[0], &w[1]), (&cards[0], &cards[1]));
}

#[test]
fn stale_never_lists_a_hand_page() {
    let mut g = card("repos/fs-a.md", "generated");
    g.sources = vec!["repo:fs-a@main".into()];
    let mut ok = card("repos/fs-b.md", "generated");
    ok.sources = vec!["repo:fs-b@main".into()];
    let mut h = card("repos/fs-h.md", "hand");
    h.sources = vec!["repo:gone@main".into()];
    let cards = vec![g, ok, h, card("repos/fs-n.md", "generated")];
    assert_eq!(
        stale(&cards, &["repo:fs-b@main".to_string()]),
        vec!["repos/fs-a.md".to_string()]
    );
}

#[test]
fn m2_rows() {
    let hand = card("a.md", "hand");
    let gen = card("a.md", "generated");
    let old = vec![hand.clone()];
    assert!(
        matches!(check_card_changes(&old, std::slice::from_ref(&gen), "x"), GateVerdict::Red(r) if r.len() == 1)
    );
    assert_eq!(
        check_card_changes(
            &old,
            std::slice::from_ref(&gen),
            "msg\npage-card: a.md decided by A Person\n"
        ),
        GateVerdict::Green
    );
    assert!(matches!(
        check_card_changes(
            &old,
            std::slice::from_ref(&gen),
            "page-card: a.md decided by "
        ),
        GateVerdict::Red(_)
    ));
    assert!(matches!(
        check_card_changes(
            &old,
            std::slice::from_ref(&gen),
            "page-card: b.md decided by P"
        ),
        GateVerdict::Red(_)
    ));
    assert!(matches!(
        check_card_changes(&old, &[], "x"),
        GateVerdict::Red(_)
    ));
    assert!(matches!(
        check_card_changes(&[], std::slice::from_ref(&gen), "x"),
        GateVerdict::Red(_)
    ));
    assert_eq!(
        check_card_changes(&[], std::slice::from_ref(&hand), "x"),
        GateVerdict::Green
    );
    let touched = PageCard {
        last_hash: "h".into(),
        last_at: "t".into(),
        generator: "g".into(),
        ..gen.clone()
    };
    assert_eq!(
        check_card_changes(std::slice::from_ref(&gen), &[touched], "x"),
        GateVerdict::Green
    );
    assert_eq!(
        check_card_changes(std::slice::from_ref(&gen), &[hand], "x"),
        GateVerdict::Green
    );
}

#[test]
fn card_file_round_trips_and_the_shipped_file_loads() {
    let mut c = card("a.md", "generated");
    c.sources = vec!["repo:a@main".into(), "repo:b@main".into()];
    c.reason = "say \"hi\"".into();
    assert_eq!(parse_cards(&cards_to_text(&[c.clone()])).unwrap(), vec![c]);
    // A Windows checkout may hold CRLF; the card file is read and written with LF.
    let text = include_str!("../../../data/page-cards.toml").replace("\r\n", "\n");
    let text = text.as_str();
    let cards = parse_cards(text).unwrap();
    assert_ne!(cards.len(), 0);
    assert_eq!(cards_to_text(&cards), text);
    assert!(cards
        .iter()
        .all(|c| c.decided_by.is_empty() && c.decided_at.is_empty()));
    assert!(cards
        .iter()
        .all(|c| c.tracking == "generated" || c.tracking == "hand"));
}

#[test]
fn roundtrip_reads_the_cards() {
    let d = tempfile::tempdir().unwrap();
    let p = page("fs-a");
    fs::write(d.path().join("fs-a.md"), &p).unwrap();
    fs::write(d.path().join("fs-h.md"), "hand text").unwrap();
    fs::write(d.path().join("fs-nocard.md"), "whatever").unwrap();
    let mut a = card("fs-a.md", "generated");
    a.last_hash = body_hash(&p);
    let cards = vec![a.clone(), card("fs-h.md", "hand")];
    let r = roundtrip(d.path(), &cards);
    assert!(r.is_green(), "{:?}", r.red);
    assert_eq!((r.checked, r.skipped), (1, 1));
    fs::write(d.path().join("fs-a.md"), p.replace("More.", "Other.")).unwrap();
    let r = roundtrip(d.path(), &cards);
    assert!(r.is_green());
    assert_eq!(r.restored, vec!["fs-a.md".to_string()]);
    let wrong = p.replace("status: draft", "status: final");
    fs::write(d.path().join("fs-a.md"), &wrong).unwrap();
    a.last_hash = body_hash(&wrong);
    let r = roundtrip(d.path(), &[a]);
    assert_eq!(r.red.len(), 1, "{r:?}");
}

#[test]
fn restore_record_keeps_the_foreign_content_and_the_log_line_has_five_parts() {
    let foreign = "somebody's text\nwith lines";
    let r = restore_record("repos/fs-a.md", foreign, "2026-12-22T11:00:00Z", "  ");
    assert_eq!(r.foreign_text, foreign);
    assert_eq!(r.who, "unknown");
    assert_eq!(r.foreign_hash, body_hash(foreign));
    let named = restore_record("repos/fs-a.md", foreign, "T", "A Person");
    assert_eq!(named.who, "A Person");
    let line = restore_log_line(&r);
    let parts: Vec<&str> = line.split('\t').collect();
    assert_eq!(parts.len(), 5);
    assert_eq!(
        &parts[..4],
        &[
            "2026-12-22T11:00:00Z",
            "unknown",
            "repos/fs-a.md",
            r.foreign_hash.as_str()
        ]
    );
    assert_eq!(parts[4], restore_side_name(&r));
    assert!(parts[4].starts_with("repos__fs-a.md.") && parts[4].ends_with(".foreign"));
}

#[test]
fn side_name_is_safe_for_any_path() {
    for path in ["", "Ünï/cödé ✓.md", "a\\b/../c", "\u{0}x", "日本語.md"] {
        let name = restore_side_name(&restore_record(path, "t", "T", "w"));
        assert!(
            name.chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_')),
            "{name}"
        );
        assert!(name.ends_with(".foreign"));
    }
}
