//! The port `Documents` over the memory store: create, get, list, edit with the expected revision.
//!
//! Pattern: Specification (tests).

use fs_document_module::{
    ContentLimit, DocumentId, DocumentName, DocumentText, Documents, MemoryDocuments, PageRequest,
    Revision, ShownTypes, StoreProblem,
};
use fs_kernel_types::Utc;

fn text(body: &str) -> DocumentText {
    DocumentText::new(
        "text/markdown",
        body,
        &ShownTypes::standard(),
        ContentLimit::standard(),
    )
    .unwrap()
}

fn name(n: &str) -> DocumentName {
    DocumentName::new(n).unwrap()
}

fn at(ms: i64) -> Utc {
    Utc::from_millis(ms)
}

#[test]
fn a_new_document_is_at_the_first_revision_and_can_be_read_back() {
    let store = MemoryDocuments::new();
    let made = store
        .create(name("  Notes "), text("# One"), at(1))
        .unwrap();
    assert_eq!(made.name().as_str(), "Notes");
    assert_eq!(made.revision(), Revision::read(1));
    assert_eq!(store.get(made.id()).unwrap(), made);
}

#[test]
fn an_edit_with_the_revision_it_was_read_at_changes_the_text_and_counts_up() {
    let store = MemoryDocuments::new();
    let made = store.create(name("A"), text("one"), at(1)).unwrap();
    let edited = store
        .edit(made.id(), made.revision(), text("two"), at(2))
        .unwrap();
    assert_eq!(edited.text().as_str(), "two");
    assert_eq!(edited.revision(), Revision::read(2));
    assert_eq!(edited.updated(), at(2));
}

#[test]
fn a_stale_edit_is_a_conflict_that_names_the_revision_now_and_changes_nothing() {
    let store = MemoryDocuments::new();
    let made = store.create(name("A"), text("one"), at(1)).unwrap();
    store
        .edit(made.id(), made.revision(), text("two"), at(2))
        .unwrap();
    let stale = store.edit(made.id(), made.revision(), text("three"), at(3));
    assert_eq!(
        stale,
        Err(StoreProblem::Conflict {
            current: Revision::read(2)
        })
    );
    assert_eq!(store.get(made.id()).unwrap().text().as_str(), "two");
}

#[test]
fn an_unknown_id_is_not_found_for_get_and_edit() {
    let store = MemoryDocuments::new();
    let id = DocumentId::read("document-9");
    assert_eq!(store.get(&id), Err(StoreProblem::NotFound(id.clone())));
    assert_eq!(
        store.edit(&id, Revision::read(1), text("x"), at(1)),
        Err(StoreProblem::NotFound(id))
    );
}

#[test]
fn the_list_is_paged_in_the_order_the_documents_were_made() {
    let store = MemoryDocuments::new();
    for n in ["a", "b", "c"] {
        store.create(name(n), text(n), at(1)).unwrap();
    }
    let page = store.list(PageRequest { skip: 1, take: 1 });
    assert_eq!(page.total, 3);
    assert_eq!(page.items.len(), 1);
    assert_eq!(page.items[0].name().as_str(), "b");
    assert_eq!(store.list(PageRequest { skip: 5, take: 2 }).items, []);
}

#[test]
fn names_are_trimmed_and_checked() {
    assert_eq!(DocumentName::new("   "), Err(StoreProblem::NameEmpty));
    let long = "x".repeat(201);
    assert_eq!(
        DocumentName::new(&long),
        Err(StoreProblem::NameTooLong { max: 200 })
    );
}
