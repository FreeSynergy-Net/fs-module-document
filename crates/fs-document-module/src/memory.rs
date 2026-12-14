//! The documents in memory.
//!
//! Pattern: Repository (in memory) - the first store and the one the tests use; it makes the same promises as any other.

use std::sync::Mutex;

use async_trait::async_trait;

use fs_kernel_types::Utc;

use crate::{
    Document, DocumentId, DocumentName, DocumentPage, DocumentText, Documents, PageRequest,
    Revision, StoreProblem,
};

/// Documents in a `Vec`, in the order they were made.
#[derive(Debug, Default)]
pub struct MemoryDocuments {
    inner: Mutex<Inner>,
}

#[derive(Debug, Default)]
struct Inner {
    made: u64,
    all: Vec<Document>,
}

impl MemoryDocuments {
    /// An empty store.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Inner> {
        self.inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

#[async_trait]
impl Documents for MemoryDocuments {
    async fn create(
        &self,
        name: DocumentName,
        text: DocumentText,
        at: Utc,
    ) -> Result<Document, StoreProblem> {
        let mut inner = self.lock();
        inner.made += 1;
        let document = Document {
            id: DocumentId::made(inner.made),
            name,
            text,
            revision: Revision::FIRST,
            updated: at,
        };
        inner.all.push(document.clone());
        Ok(document)
    }

    async fn get(&self, id: &DocumentId) -> Result<Document, StoreProblem> {
        self.lock()
            .all
            .iter()
            .find(|d| d.id == *id)
            .cloned()
            .ok_or_else(|| StoreProblem::NotFound(id.clone()))
    }

    async fn list(&self, page: PageRequest) -> Result<DocumentPage, StoreProblem> {
        let inner = self.lock();
        Ok(DocumentPage {
            items: inner
                .all
                .iter()
                .skip(page.skip)
                .take(page.take)
                .cloned()
                .collect(),
            total: inner.all.len(),
        })
    }

    async fn edit(
        &self,
        id: &DocumentId,
        expect: Revision,
        text: DocumentText,
        at: Utc,
    ) -> Result<Document, StoreProblem> {
        let mut inner = self.lock();
        let found = inner
            .all
            .iter_mut()
            .find(|d| d.id == *id)
            .ok_or_else(|| StoreProblem::NotFound(id.clone()))?;
        if found.revision != expect {
            return Err(StoreProblem::Conflict {
                current: found.revision,
            });
        }
        found.text = text;
        found.revision = found.revision.next();
        found.updated = at;
        Ok(found.clone())
    }
}
