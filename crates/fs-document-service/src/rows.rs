//! A document as a record of the form `rows` or `single-record`.
//!
//! Pattern: Adapter (Projection) - the document of the port as a `RecordView` by the field names of `catalog/forms.json`; the module
//! delivers the values as text, the revision as the token of the contract, and lists what it offers on the record (`edit`).

use fs_document_module::Document;
use fs_kernel_interfaces::module::{RecordView, Value};

use crate::forms::COMMAND_EDIT;
use crate::revision::token_of;

fn value(path: &str, text: &str) -> Value {
    Value::new(path, text)
}

fn shell(document: &Document, values: Vec<Value>) -> RecordView {
    let mut view = RecordView::default();
    document.id().as_str().clone_into(&mut view.id);
    view.values = values;
    view.revision = token_of(document.revision());
    view.may = vec![COMMAND_EDIT.to_owned()];
    view
}

/// The line of a document in the list: name, media type and when it changed.
#[must_use]
pub(crate) fn row(document: &Document) -> RecordView {
    shell(
        document,
        vec![
            value("name", document.name().as_str()),
            value("media-type", document.text().media_type().as_str()),
            value(
                "updated",
                &document.updated().to_rfc3339().unwrap_or_default(),
            ),
        ],
    )
}

/// The whole document: name, media type and text (what the editor starts with).
#[must_use]
pub(crate) fn whole(document: &Document) -> RecordView {
    shell(
        document,
        vec![
            value("name", document.name().as_str()),
            value("media-type", document.text().media_type().as_str()),
            value("content", document.text().as_str()),
        ],
    )
}
