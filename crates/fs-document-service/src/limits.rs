//! What a person may set about the module: the size of a page, the text limit and the media types shown.
//!
//! Pattern: Parameter Object (data with a default) - the default ships as data here and a settings profile replaces it; no number or
//! list stands in the code of a command. Nothing picks its own profile: the composition root hands the limits in.

use fs_document_module::{ContentLimit, ShownTypes};

/// How many documents a page holds: when the caller names none, and the most.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PageSize {
    default: u32,
    max: u32,
}

impl PageSize {
    /// A page of `default` documents when none is asked, never more than `max` (and never fewer than one).
    #[must_use]
    pub const fn new(default: u32, max: u32) -> Self {
        let max = if max == 0 { 1 } else { max };
        let default = if default == 0 || default > max {
            max
        } else {
            default
        };
        Self { default, max }
    }

    /// The default size: 100, at most 500 (the limit the command `document.list` declares).
    #[must_use]
    pub const fn standard() -> Self {
        Self::new(100, 500)
    }

    /// How many to give for a caller who asked `asked` (0 = nothing named).
    #[must_use]
    pub fn of(self, asked: u32) -> usize {
        (if asked == 0 {
            self.default
        } else {
            asked.min(self.max)
        }) as usize
    }
}

/// The limits and rules of the module: its page size, the longest text and the media types it shows.
#[derive(Clone, Debug)]
pub struct Limits {
    /// The page size.
    pub page: PageSize,
    /// The longest text.
    pub text: ContentLimit,
    /// The media types of a text.
    pub shown: ShownTypes,
}

impl Limits {
    /// The defaults: 100 documents a page, 1 MiB of text, `CommonMark` and plain text.
    #[must_use]
    pub fn standard() -> Self {
        Self {
            page: PageSize::standard(),
            text: ContentLimit::standard(),
            shown: ShownTypes::standard(),
        }
    }
}
