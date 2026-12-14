# Checklist: fs-module-document

- [ ] D1b-1 done in the crate: the port `Documents` (create, get, list, edit with the revision it was read at, no delete) and a memory store. D1b-2: the store over the object model (fs-objects: the activity log is the version history, `RecordView.revision` and `RevisionToken` are the revision), commands as handlers behind the door, on the 0.7.0 names.
- [ ] Delete and restore: advisors differ in one line. One says delete is the AS2 Delete activity of the fs-objects log with restore as `change.revert` (it exists); the other says the generic trash handlers do not exist yet. Until decided there is no delete here.
- [ ] D1c: the service (form source: rows list, one document in the editor), `catalog/` files, release workflow and packaging as a module.
- [ ] The `[patch]` block in the root `Cargo.toml` goes away when `fs-kernel-types` 0.1.12 (CreativeWork, Document, Page, `mediaType`) is published.
- [ ] Versions and trash are generic handlers for every kind, not part of this module (wait for that cut).
- [ ] Settings profile: the shown media types and the length limit are read from the settings of the module instead of the defaults of this crate.
- [ ] Page (wiki) with parent and order: after the first slice.
- [ ] The release workflow is added with the service (no binary yet).

Prepared with the help of an AI assistant (Claude).
