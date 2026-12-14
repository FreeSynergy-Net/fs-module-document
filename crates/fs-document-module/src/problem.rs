//! Why a text is refused.
//!
//! Pattern: Value Object (a closed set of refusals, each with what the caller needs to say it).

use std::fmt;

use fs_kernel_types::TypeProblem;

/// A text the module does not take.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ContentProblem {
    /// The media type is no media type (RFC 6838) or is empty.
    BadMediaType(TypeProblem),
    /// A valid media type this module cannot show.
    NotShown(String),
    /// The text is longer than the limit (in bytes).
    TooLong {
        /// The limit that was met.
        max: usize,
    },
}

impl fmt::Display for ContentProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadMediaType(why) => write!(f, "not a media type: {why:?}"),
            Self::NotShown(media) => write!(f, "the media type {media} cannot be shown here"),
            Self::TooLong { max } => write!(f, "the text is longer than {max} bytes"),
        }
    }
}

impl std::error::Error for ContentProblem {}
