# fs-module-document

The module `document`: documents as AS2 `Document` (a `CreativeWork` with `content` and a required `mediaType`), the data side of the program `fs-writers`.

**State: slice D1a.** One library crate, `fs-document-module`: the keys of the four commands (`document.list`, `.get`, `.create`, `.edit`) and the rules a text must meet (a media type the module can show, a length limit; both defaults that a settings profile can replace). No store and no service yet. The base kinds come from `fs-kernel-types` (MV-2); CommonMark reading is the job of `fs-lib-document`.

The `[patch]` block in the root `Cargo.toml` is development only and goes before any release.

Dual licensed `MIT OR Apache-2.0`. Written with the help of an AI assistant (Claude).
