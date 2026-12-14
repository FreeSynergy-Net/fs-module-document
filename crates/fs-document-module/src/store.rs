//! The port of the documents: what the module needs from a store, and nothing about where the documents live.
//!
//! Pattern: Repository - one async trait; the object-model store (`fs-document-store`) and the memory store both stand behind it.
//! There is no delete: a delete without the generic trash would lose data (it arrives with the shared handler pair).

use async_trait::async_trait;
use fs_kernel_types::Utc;

use crate::{Document, DocumentId, DocumentName, DocumentText, Revision, StoreProblem};

/// One page of a list: where it starts and how many at most.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PageRequest {
    /// How many documents to skip.
    pub skip: usize,
    /// How many to give at most.
    pub take: usize,
}

/// A page of documents and how many there are in all.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DocumentPage {
    /// The documents of the page, in the order they were made.
    pub items: Vec<Document>,
    /// All documents of the store.
    pub total: usize,
}

/// The store of documents. Every call is one unit: it happens whole or not at all.
#[async_trait]
pub trait Documents: Send + Sync {
    /// Makes a document; its revision is the first. `at` is when the caller says it happened; a store that keeps its own clock
    /// (the object store) stamps its own time and takes `at` for nothing else.
    ///
    /// # Errors
    /// What the store cannot take.
    async fn create(
        &self,
        name: DocumentName,
        text: DocumentText,
        at: Utc,
    ) -> Result<Document, StoreProblem>;

    /// One document.
    ///
    /// # Errors
    /// [`StoreProblem::NotFound`].
    async fn get(&self, id: &DocumentId) -> Result<Document, StoreProblem>;

    /// A page of documents.
    ///
    /// # Errors
    /// What the store cannot read.
    async fn list(&self, page: PageRequest) -> Result<DocumentPage, StoreProblem>;

    /// Replaces the text of a document if it is still at the revision `expect`.
    ///
    /// # Errors
    /// [`StoreProblem::NotFound`], or [`StoreProblem::Conflict`] with the revision now (nothing is changed).
    async fn edit(
        &self,
        id: &DocumentId,
        expect: Revision,
        text: DocumentText,
        at: Utc,
    ) -> Result<Document, StoreProblem>;
}
