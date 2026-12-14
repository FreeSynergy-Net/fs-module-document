//! The text of a document and the rules it must meet.
//!
//! Pattern: Value Object (parse, do not validate: a `DocumentText` is always a shown media type within the limit) + Specification
//! (`ShownTypes`, `ContentLimit` are the rules, defaults as data a settings profile can replace).

use fs_kernel_types::{BasicValue as _, MediaTypeName};

use crate::ContentProblem;

/// The media types this module can show. The default is `CommonMark` and plain text; a settings profile may list more.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShownTypes(Vec<MediaTypeName>);

impl ShownTypes {
    /// The default list: `text/markdown` (the first slice) and `text/plain`.
    ///
    /// # Panics
    /// Never: both words are media types.
    #[must_use]
    pub fn standard() -> Self {
        let parse = |t: &str| MediaTypeName::parse(t).expect("a media type");
        Self(vec![parse("text/markdown"), parse("text/plain")])
    }

    /// A list of media types given as text.
    ///
    /// # Errors
    /// [`ContentProblem::BadMediaType`] for the first entry that is none; [`ContentProblem::NotShown`] for an empty list (a module shows at least one type).
    pub fn of(types: &[&str]) -> Result<Self, ContentProblem> {
        types
            .iter()
            .map(|t| MediaTypeName::parse(t).map_err(ContentProblem::BadMediaType))
            .collect::<Result<Vec<_>, _>>()
            .and_then(|list| {
                if list.is_empty() {
                    Err(ContentProblem::NotShown(String::new()))
                } else {
                    Ok(Self(list))
                }
            })
    }

    /// The type a new document gets when none is named: the first of the list.
    #[must_use]
    pub fn first(&self) -> &MediaTypeName {
        &self.0[0]
    }

    fn shows(&self, media: &MediaTypeName) -> bool {
        self.0.contains(media)
    }
}

/// The longest text in bytes. The default is 1 MiB; a settings profile may change it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ContentLimit(usize);

impl ContentLimit {
    /// The default limit: 1 MiB.
    #[must_use]
    pub const fn standard() -> Self {
        Self(1024 * 1024)
    }

    /// A limit of `max` bytes.
    #[must_use]
    pub const fn bytes(max: usize) -> Self {
        Self(max)
    }
}

/// A text with its media type, checked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DocumentText {
    media: MediaTypeName,
    body: String,
}

impl DocumentText {
    /// The text `body` of the media type `media`, if the type is one this module shows and the text meets the limit.
    ///
    /// # Errors
    /// [`ContentProblem::BadMediaType`], [`ContentProblem::NotShown`] or [`ContentProblem::TooLong`].
    pub fn new(
        media: &str,
        body: &str,
        shown: &ShownTypes,
        limit: ContentLimit,
    ) -> Result<Self, ContentProblem> {
        let media = MediaTypeName::parse(media).map_err(ContentProblem::BadMediaType)?;
        if !shown.shows(&media) {
            return Err(ContentProblem::NotShown(media.as_str().to_owned()));
        }
        if body.len() > limit.0 {
            return Err(ContentProblem::TooLong { max: limit.0 });
        }
        Ok(Self {
            media,
            body: body.to_owned(),
        })
    }

    /// A text as a store read it back: it met the rules when it was written, and a rule lowered since does not lock it out.
    #[must_use]
    pub fn kept(media: MediaTypeName, body: String) -> Self {
        Self { media, body }
    }

    /// The media type, canonical (lower case).
    #[must_use]
    pub fn media_type(&self) -> &MediaTypeName {
        &self.media
    }

    /// The text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.body
    }
}
