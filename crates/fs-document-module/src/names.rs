//! The small named values of a document: its id, its name and its revision.
//!
//! Pattern: Value Object - each is checked where it is made (parse, do not validate) and never handed out as a bare text or number.

use std::fmt;

/// The longest name of a document, in characters.
pub const NAME_MAX: usize = 200;

/// The identity of a document: a text the store made, never chosen by a caller.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DocumentId(String);

impl DocumentId {
    /// The id the store made (`n` is its own counter).
    pub(crate) fn made(n: u64) -> Self {
        Self(format!("document-{n}"))
    }

    /// An id read from outside (a command argument); whether a document of that id exists is the store's answer.
    #[must_use]
    pub fn read(text: &str) -> Self {
        Self(text.to_owned())
    }

    /// The id as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for DocumentId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// The revision of a document: it starts at 1 and grows by one with every change. An edit names the one it was read at.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Revision(u64);

impl Revision {
    /// The first revision.
    pub(crate) const FIRST: Self = Self(1);

    /// The revision after this one.
    pub(crate) fn next(self) -> Self {
        Self(self.0 + 1)
    }

    /// A revision read from outside (the expectation of an edit).
    #[must_use]
    pub const fn read(number: u64) -> Self {
        Self(number)
    }

    /// The number, for the wire only.
    #[must_use]
    pub const fn number(self) -> u64 {
        self.0
    }
}

/// The name of a document: not empty after trimming, at most [`NAME_MAX`] characters.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DocumentName(String);

impl DocumentName {
    /// The name `text`, trimmed.
    ///
    /// # Errors
    /// [`crate::StoreProblem::NameEmpty`] or [`crate::StoreProblem::NameTooLong`].
    pub fn new(text: &str) -> Result<Self, crate::StoreProblem> {
        let name = text.trim();
        if name.is_empty() {
            return Err(crate::StoreProblem::NameEmpty);
        }
        if name.chars().count() > NAME_MAX {
            return Err(crate::StoreProblem::NameTooLong { max: NAME_MAX });
        }
        Ok(Self(name.to_owned()))
    }

    /// The name as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
