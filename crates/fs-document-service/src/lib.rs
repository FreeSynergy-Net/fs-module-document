//! `fs-document-service`: the module document as a service (one process per person) over fs-rpc. It serves the form source of the
//! module `document` as `Guarded<DocumentCore<D>>` (rights: the owner only): the forms `rows@1.0.0` (the list) and
//! `single-record@1.2.0` (the editor) and the commands `document.list`, `document.get`, `document.create` and `document.edit`.
//! The documents are the port `Documents`, here `ObjectDocuments` of `fs-document-store` over the object model.
//!
//! Nobody names the actor: the connection only decides who may call, the owner is the person "me" of the module person (the service
//! stays up and says `not-set-up-yet` until it exists). First slice: nothing is deleted and nothing is taken back yet.
//!
//! Pattern: Facade - this file only declares modules and re-exports.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod args;
mod catalog;
mod commands;
mod compose;
mod core;
mod errors;
mod forms;
mod limits;
mod revision;
mod rows;
mod service;
mod start;

pub use catalog::{COMMANDS, FORMS};
pub use compose::{build, build_over};
pub use core::DocumentCore;
pub use forms::{
    COMMAND_CREATE, COMMAND_EDIT, COMMAND_GET, COMMAND_LIST, FORM_RECORD, FORM_ROWS, LEVEL,
    PROGRAM, PROVIDER,
};
pub use limits::{Limits, PageSize};
pub use service::DocumentService;
pub use start::DocumentModule;
