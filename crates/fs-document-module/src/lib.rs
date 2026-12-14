//! `fs-document-module`: what the module `document` knows about its kind `Document` (a `CreativeWork` with `content` and a
//! required `mediaType`): the keys of its commands, the rules a text must meet before it is stored, and the port `Documents`
//! (create, get, list, and edit with the revision it was read at; no delete yet) with a memory store (slices D1a and D1b).
//! The store over the object model and the service come on top and take their rules from here.
//!
//! Pattern: Facade - this file only declares modules and re-exports.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod commands;
mod content;
mod document;
#[cfg(feature = "conformance")]
pub mod kit;
mod memory;
mod names;
mod problem;
mod problem_store;
mod store;

pub use commands::DocumentCommands;
pub use content::{ContentLimit, DocumentText, ShownTypes};
pub use document::Document;
pub use memory::MemoryDocuments;
pub use names::{DocumentId, DocumentName, NAME_MAX, Revision};
pub use problem::ContentProblem;
pub use problem_store::StoreProblem;
pub use store::{DocumentPage, Documents, PageRequest};
