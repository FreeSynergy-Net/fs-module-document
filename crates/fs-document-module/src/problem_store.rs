//! Why the store refuses a call.
//!
//! Pattern: Value Object (a closed set of refusals).

use std::fmt;

use crate::{ContentProblem, DocumentId, Revision};

/// A call the store does not carry out.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum StoreProblem {
    /// No document has this id.
    NotFound(DocumentId),
    /// The edit named a revision that is no longer the current one: nothing was changed (a 409).
    Conflict {
        /// The revision the document has now.
        current: Revision,
    },
    /// The name is empty.
    NameEmpty,
    /// The name is longer than the limit.
    NameTooLong {
        /// The limit in characters.
        max: usize,
    },
    /// The text is refused.
    Content(ContentProblem),
    /// The store itself failed (its backend); nothing was changed. The text says why, for people and the log.
    Unavailable(String),
}

impl From<ContentProblem> for StoreProblem {
    fn from(why: ContentProblem) -> Self {
        Self::Content(why)
    }
}

impl fmt::Display for StoreProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFound(id) => write!(f, "no document {id}"),
            Self::Conflict { current } => {
                write!(f, "the document is at revision {} now", current.number())
            }
            Self::NameEmpty => f.write_str("the name is empty"),
            Self::NameTooLong { max } => write!(f, "the name is longer than {max} characters"),
            Self::Content(why) => write!(f, "{why}"),
            Self::Unavailable(why) => write!(f, "the store failed: {why}"),
        }
    }
}

impl std::error::Error for StoreProblem {}
