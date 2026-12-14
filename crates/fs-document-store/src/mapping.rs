//! A document as an object, and back.
//!
//! Pattern: Adapter (Projection) - the AS2 envelope carries the name, the `content_type` the media type, `content` the text; nothing
//! else of a document is stored, so a reader of the object model sees a plain AS2 `Document`.

use fs_document_module::{
    Document, DocumentId, DocumentName, DocumentText, Revision, StoreProblem,
};
use fs_kernel_types::{BasicValue as _, MediaTypeName, Utc};
use fs_objects::{Envelope, ObjectId, StoredObject};
use serde_json::{Value, json};

/// The AS2 type of a stored document.
pub(crate) const OBJECT_TYPE: &str = "Document";
/// The member of `content` that holds the text.
const TEXT_MEMBER: &str = "content";

/// A new object for a document.
pub(crate) fn object_of(name: &DocumentName, text: &DocumentText) -> StoredObject {
    StoredObject::new(
        Envelope::new(OBJECT_TYPE, name.as_str()),
        text.media_type().as_str(),
        content_of(text),
    )
}

/// The `content` of an object for a text.
pub(crate) fn content_of(text: &DocumentText) -> Value {
    json!({ TEXT_MEMBER: text.as_str() })
}

/// The id of a document as the id of its object; an id that is none names no document.
pub(crate) fn object_id(id: &DocumentId) -> Result<ObjectId, StoreProblem> {
    id.as_str()
        .parse()
        .map_err(|_| StoreProblem::NotFound(id.clone()))
}

/// The document an object holds; a stored object that is no document, or whose text is damaged, is none.
pub(crate) fn document_of(object: &StoredObject) -> Result<Document, StoreProblem> {
    let id = DocumentId::read(&object.envelope.id.to_string());
    if object.envelope.object_type != OBJECT_TYPE {
        return Err(StoreProblem::NotFound(id));
    }
    let broken = |what: &str| StoreProblem::Unavailable(format!("{id} is damaged: {what}"));
    let media = MediaTypeName::parse(&object.content_type).map_err(|_| broken("its media type"))?;
    let body = object
        .content
        .get(TEXT_MEMBER)
        .and_then(Value::as_str)
        .ok_or_else(|| broken("its text"))?;
    let name = DocumentName::new(&object.envelope.name).map_err(|_| broken("its name"))?;
    Ok(Document::kept(
        id,
        name,
        DocumentText::kept(media, body.to_owned()),
        Revision::read(object.rev),
        Utc::from_millis(object.envelope.updated.timestamp_millis()),
    ))
}

/// The refusal for a failure of the store.
pub(crate) fn problem_of(why: &fs_objects::Error) -> StoreProblem {
    match why {
        fs_objects::Error::NotFound(id) => {
            StoreProblem::NotFound(DocumentId::read(&id.to_string()))
        }
        other => StoreProblem::Unavailable(other.to_string()),
    }
}
