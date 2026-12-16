# Checklist: fs-module-document

- [x] (14.12.2026, branch unreviewed/d1b2-service 756c220; commands as handler objects instead of the `match` in `apply` stay open, see below) D1b-1 done in the crate: the port `Documents` (create, get, list, edit with the revision it was read at, no delete) and a memory store. D1b-2: the store over the object model (fs-objects: the activity log is the version history, `RecordView.revision` and `RevisionToken` are the revision), commands as handlers behind the door, on the 0.7.0 names.
- [ ] Delete and restore: advisors differ in one line. One says delete is the AS2 Delete activity of the fs-objects log with restore as `change.revert` (it exists); the other says the generic trash handlers do not exist yet. Until decided there is no delete here.
- [ ] D1c: the service is done (14.12.2026: form source rows list + editor, `catalog/` commands and forms, texts en/de); still open: `catalog/types.bin`, `metainfo.xml`, `.fs-rules.toml`, release workflow and packaging as a module.
- [ ] The `[patch]` block in the root `Cargo.toml` goes away when `fs-kernel-types` 0.1.12 (CreativeWork, Document, Page, `mediaType`) is published.
- [ ] Versions and trash are generic handlers for every kind, not part of this module (wait for that cut).
- [ ] Settings profile: the shown media types and the length limit are read from the settings of the module instead of the defaults of this crate.
- [ ] Page (wiki) with parent and order: after the first slice.
- [ ] Release caller (`.github/workflows/release.yml`, Windows build and smoke test), `metainfo.xml`, `catalog/settings.toml`: the module package (rides v0.0.1; written 2026-12-16 on branch `unreviewed/release-caller`, tick when landed and the first release run is green).
- [ ] Handler objects (`Handled`/`Parts`, as the setting service) instead of the `match` over the four command keys in `apply`.
- [x] (14.12.2026) Capability keys `document.list/get/create/edit` and the topic `document` landed in fs-kernel-interfaces next/0.7.0 (0ac2e94, test 7d0cb01).
- [ ] Check `is_known` for the document keys in the catalog test once this repo pins that interfaces head.
- [ ] The module-conformance suite of fs-kernel-module against the service; mutation tests and AI-seat rows before V1.
- [ ] Change feed: `changes` is empty and revert answers `not-revertible` (level 1); with delete/restore/purge.
- [ ] The object store stamps its own clock; the caller's `at` is unused there: settle in the port.
- [ ] 15.12. fs-objects: this repo still asks `fs-objects` 0.2 (store and service crates); the current line is 0.3 (served by the registry): move with the next change here, together with `fs-kernel-types` 0.1.13 from the registry (new names) in place of the dev patch pins.

Prepared with the help of an AI assistant (Claude).
- [x] Drop the person DEV patch (fs-module-person 48b3f64e) in the workspace `Cargo.toml` at the person 0.7.0 tag (fs-person-service 0.7.0 served; tag from C2). (2026-12-15)
- [ ] FULL review and mutation tests of fs-document-module, fs-document-store and fs-document-service before V1.
