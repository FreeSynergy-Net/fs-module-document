//! A stored document and its line in a list.
//!
//! Pattern: Value Object - what the store hands out; the store is the only place that makes one.

use fs_kernel_types::Utc;

use crate::{DocumentId, DocumentName, DocumentText, Revision};

/// A document as the store keeps it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Document {
    pub(crate) id: DocumentId,
    pub(crate) name: DocumentName,
    pub(crate) text: DocumentText,
    pub(crate) revision: Revision,
    pub(crate) updated: Utc,
}

impl Document {
    /// The identity.
    #[must_use]
    pub fn id(&self) -> &DocumentId {
        &self.id
    }

    /// The name.
    #[must_use]
    pub fn name(&self) -> &DocumentName {
        &self.name
    }

    /// The text with its media type.
    #[must_use]
    pub fn text(&self) -> &DocumentText {
        &self.text
    }

    /// The revision now.
    #[must_use]
    pub fn revision(&self) -> Revision {
        self.revision
    }

    /// When it changed last, as the caller said at the change.
    #[must_use]
    pub fn updated(&self) -> Utc {
        self.updated
    }
}
