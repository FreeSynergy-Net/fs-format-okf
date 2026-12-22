# Changelog

Version = tag.

## 0.0.1

Working version, only lightly tested, may change.

- First version (written with AI help, Claude Sonnet 5.5): the core of the OKF format as plain functions: Repo, Module and Workflow values in the shape of their sheets, a writer, a reader of a tree, a page reader, a guard, and the read-back (export, import, compare).
- Page cards: `data/page-cards.toml` has one card per page; the guard decides from the card only (a page with no card, a hand page or an undecided page is never written; a changed generated page is red).
- Tracked pages: a written tracked page is restored, with a restore record, a log line and a side file name.
- Not yet: the Format trait, the CI caller of the card check in the docs repo (see `CHECKLIST.md`).
