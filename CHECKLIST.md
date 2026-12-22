# Checklist: fs-format-okf

- [ ] Core as plain functions, independent of the Format trait: a READER builds typed values in the shape of the future Repo/Module/Workflow kind sheets from the repo files (README, CHECKLIST, manifest); a WRITER renders them as pages (the future export function). The existing pages are the test oracle.
- [ ] Conventions as data: front-matter schema, required fields, the marker 'generated, do not edit'. A page is either generated or hand-written, never mixed; the generator refuses to overwrite a hand-written page; a hand-edited derived page makes the run red.
- [ ] The format's own read-back: export, import, compare is the roundtrip check; the wiki's docs check calls it (one owner of the rules).
- [ ] Extend fs-format-markdown (first proof F-8); wait for the model format trait in interfaces.
- [ ] Workflow okf.refresh: okf.export, okf.check, landing through the tool; no script.
- [ ] Later: swap the reader for catalog/object data; import hand-written pages (decisions, rules, terms) as records.
