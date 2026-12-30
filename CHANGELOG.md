# Changelog

Version = tag.

## 0.1.0

Released 30.12.2026.

BREAKING: the module changes its shape; there is NO migration (the program fs-writers moves in the same wave; nothing of the old service is kept usable).

- (written with AI help, Claude Sonnet 5.5) The module is data only: the sheet `commands.toml` (kind `documents`, record `Writing`), `samples.toml` and the texts. The old library crates (`fs-document-module`, `fs-document-service`, `fs-document-store`), the hand-written `catalog/commands.json`, the Cargo files and the Rust gates are removed in the same head (the catalog is made from the sheet by `fs-blueprint commands`); the object host serves the module.
- The word `update` needs the revision the person saw (`expect = "required"`): a record changed since is refused and nothing is written, so a save never overwrites a newer text.
- The old package `fs-document-service` (0.0.1) is obsolete; this package replaces it.

## 0.0.1 - 15.12.2026

Working version, only lightly tested, may change.

- This tag publishes the library crates and the module package fs-module-document (RPM, Windows x86_64).
- Module package pieces: the release caller (`release.yml`, kind module, name `document`, service `fs-document-service`, Windows x86_64 on), `metainfo.xml` and `catalog/settings.toml`. Written with the help of Claude Sonnet 5.5 (Anthropic).
- Pin-only wave to fs-kernel-rpc 0.7.0: fs-rpc, fs-kernel-rights, fs-kernel-service-shell 0.7.0, fs-kernel-types 0.1.13, rust-version 1.95; the rpc, interfaces and types dev patches are dropped (served); fs-person-service 0.7.0 comes from the registry, no patch and no git source remain. No code change was needed. Written with the help of Claude Sonnet 5.5 (Anthropic).
- Slice D1b-1: the port `Documents` (create, get, list, edit with the expected revision; a stale edit is a conflict that names the revision now) and the memory store `MemoryDocuments`; named values `DocumentId`, `DocumentName`, `Revision`. No delete. Written with the help of Claude Sonnet 5.5 (Anthropic).
- Slice D1a: the crate `fs-document-module` (command keys and the text rules of the kind Document), development patch to fs-kernel-types main 8f25e487 (MV-2). Written with the help of Claude Sonnet 5.5 (Anthropic).
