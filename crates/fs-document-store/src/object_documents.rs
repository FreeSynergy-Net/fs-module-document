//! The port `Documents` over any store of `fs-objects`.
//!
//! Pattern: Repository (over the object model) - behind the same port as the memory store; the compare-and-set of the edit is the
//! `expect` of the store's `write_by`, so a revision is never kept twice. Deviation: the object store stamps its own clock, so the
//! `at` of a call is not used and `updated` is the time of the store.

use std::sync::Arc;

use async_trait::async_trait;
use fs_document_module::{
    Document, DocumentId, DocumentName, DocumentPage, DocumentText, Documents, PageRequest,
    Revision, StoreProblem,
};
use fs_kernel_types::Utc;
use fs_objects::{By, Order, Outcome, Query, Store, Write};

use crate::mapping::{OBJECT_TYPE, content_of, document_of, object_id, object_of, problem_of};

/// The documents of one person in an object store; every call acts as `by`.
pub struct ObjectDocuments<S> {
    store: Arc<S>,
    by: By,
}

impl<S: Store> ObjectDocuments<S> {
    /// The documents in `store`, written as `by` (the actor and the owner of what is made).
    #[must_use]
    pub fn new(store: Arc<S>, by: By) -> Self {
        Self { store, by }
    }

    async fn read(&self, id: &DocumentId) -> Result<fs_objects::StoredObject, StoreProblem> {
        self.store
            .get(object_id(id)?)
            .await
            .map_err(|e| problem_of(&e))?
            .ok_or_else(|| StoreProblem::NotFound(id.clone()))
    }

    async fn write(
        &self,
        object: fs_objects::StoredObject,
        expect: Option<u64>,
    ) -> Result<Outcome, StoreProblem> {
        self.store
            .write_by(&self.by, vec![Write::Put { object, expect }])
            .await
            .map_err(|e| problem_of(&e))
    }

    fn listing() -> Query {
        Query::new()
            .of_type(OBJECT_TYPE)
            .ordered(Order::PublishedAsc)
    }
}

#[async_trait]
impl<S: Store> Documents for ObjectDocuments<S> {
    async fn create(
        &self,
        name: DocumentName,
        text: DocumentText,
        _at: Utc,
    ) -> Result<Document, StoreProblem> {
        let object = object_of(&name, &text);
        let id = DocumentId::read(&object.envelope.id.to_string());
        match self.write(object, None).await? {
            Outcome::Done(_) => self.get(&id).await,
            _ => Err(StoreProblem::Unavailable(
                "the store did not take the new document".to_owned(),
            )),
        }
    }

    async fn get(&self, id: &DocumentId) -> Result<Document, StoreProblem> {
        document_of(&self.read(id).await?)
    }

    async fn list(&self, page: PageRequest) -> Result<DocumentPage, StoreProblem> {
        let rows = self
            .store
            .query(&Self::listing().offset(page.skip).limit(page.take))
            .await
            .map_err(|e| problem_of(&e))?;
        let total = self
            .store
            .count(&Self::listing())
            .await
            .map_err(|e| problem_of(&e))?;
        let items = rows
            .iter()
            .map(document_of)
            .collect::<Result<Vec<_>, _>>()?;
        Ok(DocumentPage { items, total })
    }

    async fn edit(
        &self,
        id: &DocumentId,
        expect: Revision,
        text: DocumentText,
        _at: Utc,
    ) -> Result<Document, StoreProblem> {
        let mut object = self.read(id).await?;
        document_of(&object)?; // a stored object that is no document is none
        text.media_type()
            .as_str()
            .clone_into(&mut object.content_type);
        object.content = content_of(&text);
        match self.write(object, Some(expect.number())).await? {
            Outcome::Done(_) => self.get(id).await,
            Outcome::Conflict { .. } => Err(StoreProblem::Conflict {
                current: self.get(id).await?.revision(),
            }),
            Outcome::Gone => Err(StoreProblem::NotFound(id.clone())),
            _ => Err(StoreProblem::Unavailable(
                "the store did not take the edit".to_owned(),
            )),
        }
    }
}
