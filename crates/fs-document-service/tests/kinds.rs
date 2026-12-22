//! The module serves the released base kind `Document` itself, as data: no sub-kind that only extends it (§7a.4).
//!
//! Pattern: Contract test – the typed reader of `fs-kernel-module` reads the kind as the host will.

use fs_document_service::COMMANDS;
use fs_kernel_module::read_kinds;
use fs_kernel_types::CheckedName as _;

#[test]
fn the_kind_is_the_released_document_and_joins_no_word_before_the_host_serves_it() {
    let kinds = read_kinds(COMMANDS).expect("the sheet reads");
    assert_eq!(kinds.len(), 1);
    assert_eq!(kinds[0].kind.to_string(), "document");
    assert_eq!(
        kinds[0].object.as_ref().map(|o| o.as_str().to_owned()),
        Some("Document".to_owned())
    );
    assert!(
        kinds[0].sets.is_empty(),
        "the hand-written service serves the words"
    );
}
