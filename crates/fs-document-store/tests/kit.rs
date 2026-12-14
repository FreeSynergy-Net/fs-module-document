//! The object store meets the kit of the port, and keeps a document as a plain AS2 object.
//!
//! Pattern: Specification (tests).

use std::sync::Arc;

use fs_document_module::{ContentLimit, DocumentName, DocumentText, Documents, ShownTypes, kit};
use fs_document_store::ObjectDocuments;
use fs_kernel_types::Utc;
use fs_objects::testing::{options, owner};
use fs_objects::{By, Query, Store, TursoStore};

async fn fresh() -> (Arc<TursoStore>, ObjectDocuments<TursoStore>) {
    let store = Arc::new(
        TursoStore::open_with(":memory:", options())
            .await
            .expect("a store in memory"),
    );
    let by = By::new("urn:fs:test", owner());
    (store.clone(), ObjectDocuments::new(store, by))
}

#[tokio::test]
async fn the_object_store_meets_the_kit() {
    kit::run(|| async { fresh().await.1 }).await;
}

#[tokio::test]
async fn a_document_is_an_as2_object_of_the_type_document_with_the_log_entry() {
    let (objects, documents) = fresh().await;
    let text = DocumentText::new(
        "text/markdown",
        "# Hi",
        &ShownTypes::standard(),
        ContentLimit::standard(),
    )
    .unwrap();
    let made = documents
        .create(
            DocumentName::new("Notes").unwrap(),
            text,
            Utc::from_millis(1),
        )
        .await
        .unwrap();
    let stored = objects
        .query(&Query::new().of_type("Document"))
        .await
        .unwrap();
    assert_eq!(stored.len(), 1);
    assert_eq!(stored[0].envelope.name, "Notes");
    assert_eq!(stored[0].content_type, "text/markdown");
    assert_eq!(stored[0].rev, made.revision().number());
}
