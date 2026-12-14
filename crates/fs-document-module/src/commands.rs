//! The keys of the commands of the kind `Document`.
//!
//! Pattern: Value Object - the four keys are made once from the kind key `document`, so no caller spells a key by hand.

use fs_kernel_types::{CheckedName as _, CommandKey, KindKey, TypeProblem};

/// The commands of the first slice: list, read, create and edit one document.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DocumentCommands {
    /// `document.list`: the documents of a scope, paged.
    pub list: CommandKey,
    /// `document.get`: one document.
    pub get: CommandKey,
    /// `document.create`: a new document with a name and a media type.
    pub create: CommandKey,
    /// `document.edit`: change the `content` of a document (with the revision it was read at).
    pub edit: CommandKey,
}

impl DocumentCommands {
    /// The keys of the kind `document`.
    ///
    /// # Errors
    /// What the key types refuse; never for these words.
    pub fn new() -> Result<Self, TypeProblem> {
        let kind = KindKey::parse("document")?;
        Ok(Self {
            list: CommandKey::of(&kind, "list")?,
            get: CommandKey::of(&kind, "get")?,
            create: CommandKey::of(&kind, "create")?,
            edit: CommandKey::of(&kind, "edit")?,
        })
    }

    /// All four, in the order list, get, create, edit.
    #[must_use]
    pub fn all(&self) -> [&CommandKey; 4] {
        [&self.list, &self.get, &self.create, &self.edit]
    }
}
