//! The rows every store of the port `Documents` must pass. A crate that implements the port runs them on its own store.
//!
//! Pattern: Conformance Kit (Template Method) - one function runs every row on a fresh store; the rows say what the port promises
//! and nothing about where the documents live. Behind the feature `conformance`.

use std::future::Future;

use fs_kernel_types::Utc;

use crate::{
    ContentLimit, DocumentId, DocumentName, DocumentText, Documents, PageRequest, Revision,
    ShownTypes, StoreProblem,
};

fn text(body: &str) -> DocumentText {
    DocumentText::new(
        "text/markdown",
        body,
        &ShownTypes::standard(),
        ContentLimit::standard(),
    )
    .expect("a markdown text within the limit")
}

fn name(n: &str) -> DocumentName {
    DocumentName::new(n).expect("a name")
}

fn at(ms: i64) -> Utc {
    Utc::from_millis(ms)
}

/// Runs every row; `make` gives a fresh, empty store for each.
///
/// # Panics
/// A row that the store does not meet.
pub async fn run<D, F, Fut>(make: F)
where
    D: Documents,
    F: Fn() -> Fut,
    Fut: Future<Output = D>,
{
    new_document_reads_back(&make().await).await;
    edit_counts_up(&make().await).await;
    stale_edit_conflicts(&make().await).await;
    unknown_id_is_not_found(&make().await).await;
    list_is_paged_in_creation_order(&make().await).await;
}

async fn new_document_reads_back(store: &impl Documents) {
    let made = store
        .create(name("  Notes "), text("# One"), at(1))
        .await
        .unwrap();
    assert_eq!(made.name().as_str(), "Notes");
    assert_eq!(made.revision(), Revision::read(1));
    let read = store.get(made.id()).await.unwrap();
    assert_eq!(read.text(), made.text());
    assert_eq!(read.revision(), made.revision());
}

async fn edit_counts_up(store: &impl Documents) {
    let made = store.create(name("A"), text("one"), at(1)).await.unwrap();
    let edited = store
        .edit(made.id(), made.revision(), text("two"), at(2))
        .await
        .unwrap();
    assert_eq!(edited.text().as_str(), "two");
    assert_eq!(edited.revision(), Revision::read(2));
}

async fn stale_edit_conflicts(store: &impl Documents) {
    let made = store.create(name("A"), text("one"), at(1)).await.unwrap();
    store
        .edit(made.id(), made.revision(), text("two"), at(2))
        .await
        .unwrap();
    let stale = store
        .edit(made.id(), made.revision(), text("three"), at(3))
        .await;
    assert_eq!(
        stale.err(),
        Some(StoreProblem::Conflict {
            current: Revision::read(2)
        })
    );
    assert_eq!(store.get(made.id()).await.unwrap().text().as_str(), "two");
}

async fn unknown_id_is_not_found(store: &impl Documents) {
    let id = DocumentId::read("document-9");
    assert_eq!(
        store.get(&id).await.err(),
        Some(StoreProblem::NotFound(id.clone()))
    );
    assert_eq!(
        store
            .edit(&id, Revision::read(1), text("x"), at(1))
            .await
            .err(),
        Some(StoreProblem::NotFound(id))
    );
}

async fn list_is_paged_in_creation_order(store: &impl Documents) {
    for n in ["a", "b", "c"] {
        store.create(name(n), text(n), at(1)).await.unwrap();
    }
    let page = store.list(PageRequest { skip: 1, take: 1 }).await.unwrap();
    assert_eq!(page.total, 3);
    assert_eq!(page.items.len(), 1);
    assert_eq!(page.items[0].name().as_str(), "b");
    let beyond = store.list(PageRequest { skip: 5, take: 2 }).await.unwrap();
    assert_eq!(beyond.items.len(), 0);
    assert_eq!(beyond.total, 3);
}
