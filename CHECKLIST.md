# Checklist: fs-module-document

- [ ] D1b: the store of documents over the object model (create, read, list, edit with the revision it was read at), commands as handlers behind the door, on the 0.7.0 names.
- [ ] D1c: the service (form source: rows list, one document in the editor), `catalog/` files, release workflow and packaging as a module.
- [ ] The `[patch]` block in the root `Cargo.toml` goes away when `fs-kernel-types` 0.1.12 (CreativeWork, Document, Page, `mediaType`) is published.
- [ ] Versions and trash are generic handlers for every kind, not part of this module (wait for that cut).
- [ ] Settings profile: the shown media types and the length limit are read from the settings of the module instead of the defaults of this crate.
- [ ] Page (wiki) with parent and order: after the first slice.
- [ ] The release workflow is added with the service (no binary yet).

Prepared with the help of an AI assistant (Claude).
