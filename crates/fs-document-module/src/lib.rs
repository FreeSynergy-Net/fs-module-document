//! `fs-document-module`: what the module `document` knows about its kind `Document` (a `CreativeWork` with `content` and a
//! required `mediaType`): the keys of its commands and the rules a text must meet before it is stored. No store and no service
//! yet (slice D1a); both come on top and take their rules from here.
//!
//! Pattern: Facade - this file only declares modules and re-exports.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod commands;
mod content;
mod problem;

pub use commands::DocumentCommands;
pub use content::{ContentLimit, DocumentText, ShownTypes};
pub use problem::ContentProblem;
