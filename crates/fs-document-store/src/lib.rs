//! `fs-document-store`: the documents of the module document on the object model. Its ONE responsibility: the port `Documents` over
//! `fs-objects`, so a document is an AS2 object of the type `Document` whose every change is one unit with its entry in the log.
//!
//! The revision of a document is the `rev` of its object (the port's `Revision` is only its edge form); a stale edit is the
//! `Conflict` of the store's compare-and-set. There is no delete here: it comes as the AS2 `Delete` of the log with the trash.
//!
//! Not here: the rules of a text and a name (`fs-document-module`), the wire and the forms (`fs-document-service`).
//!
//! Pattern: Facade - this file only declares modules and re-exports.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod mapping;
mod object_documents;

pub use object_documents::ObjectDocuments;
