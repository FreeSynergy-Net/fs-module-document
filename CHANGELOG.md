# Changelog

Version = tag.

## Unreleased

- Module package pieces: the release caller (`release.yml`, kind module, name `document`, service `fs-document-service`, Windows x86_64 on), `metainfo.xml` and `catalog/settings.toml`. Written with the help of Claude Sonnet 5.5 (Anthropic).

## 0.0.1 - 15.12.2026

Working version, only lightly tested, may change.

- This tag publishes the library crates only; the program package of the service comes with the release caller (card, 0.0.2).
- Pin-only wave to fs-kernel-rpc 0.7.0: fs-rpc, fs-kernel-rights, fs-kernel-service-shell 0.7.0, fs-kernel-types 0.1.13, rust-version 1.95; the rpc, interfaces and types dev patches are dropped (served); fs-person-service 0.7.0 comes from the registry, no patch and no git source remain. No code change was needed. Written with the help of Claude Sonnet 5.5 (Anthropic).
- Slice D1b-1: the port `Documents` (create, get, list, edit with the expected revision; a stale edit is a conflict that names the revision now) and the memory store `MemoryDocuments`; named values `DocumentId`, `DocumentName`, `Revision`. No delete. Written with the help of Claude Sonnet 5.5 (Anthropic).
- Slice D1a: the crate `fs-document-module` (command keys and the text rules of the kind Document), development patch to fs-kernel-types main 8f25e487 (MV-2). Written with the help of Claude Sonnet 5.5 (Anthropic).
