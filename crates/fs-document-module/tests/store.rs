//! The port `Documents` over the memory store: the rows of the kit, and the rule of a name.
//!
//! Pattern: Specification (tests).

use fs_document_module::{DocumentName, MemoryDocuments, StoreProblem, kit};

#[tokio::test]
async fn the_memory_store_meets_the_kit() {
    kit::run(|| async { MemoryDocuments::new() }).await;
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
