# Changelog

Version = tag.

## Unreleased

- Slice D1b-1: the port `Documents` (create, get, list, edit with the expected revision; a stale edit is a conflict that names the revision now) and the memory store `MemoryDocuments`; named values `DocumentId`, `DocumentName`, `Revision`. No delete. Written with the help of Claude Sonnet 5.5 (Anthropic).
- Slice D1a: the crate `fs-document-module` (command keys and the text rules of the kind Document), development patch to fs-kernel-types main 8f25e487 (MV-2). Written with the help of Claude Sonnet 5.5 (Anthropic).
