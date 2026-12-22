# Checklist: fs-format-okf

- [x] (22.12.2026, c5/core f8b8841, 18 tests green) Core as plain functions, independent of the Format trait: a READER builds typed values in the shape of the future Repo/Module/Workflow kind sheets from the repo files (README, CHECKLIST, manifest); a WRITER renders them as pages (the future export function). The existing pages are the test oracle.
- [ ] Conventions as data: front-matter schema, required fields, the marker 'generated, do not edit'. A page is either generated or hand-written, never mixed; the generator refuses to overwrite a hand-written page; a hand-edited derived page makes the run red.
- [x] (22.12.2026, c5/core f8b8841: roundtrip lists restored pages) The format's own read-back: export, import, compare is the roundtrip check; the wiki's docs check calls it (one owner of the rules).
- [ ] Extend fs-format-markdown (first proof F-8); wait for the model format trait in interfaces.
- [ ] Workflow okf.refresh: okf.export, okf.check, landing through the tool; no script.
- [ ] Later: swap the reader for catalog/object data; import hand-written pages (decisions, rules, terms) as records.
- [ ] Page cards (user's safety rule): `data/page-cards.toml` has one card per page (tracking generated or hand, who decided and when, last hash); the guard decides from the card only (no card, hand or undecided = never written; a changed generated page = red); core and gate done on branch c5/core, a PERSON must fill `decided_by` and `decided_at` of every row (all empty today) and check the proposed classification; the commit gate `check_card_changes` still needs a caller in the docs repo's CI.
- [ ] Export to an existing target file asks the person: overwrite / merge / rename (the not-tracked case; a tracked page is restored and the foreign content logged, see `restore_record`).
