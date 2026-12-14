//! The kind Document of fs-kernel-types and the rules of this crate.
//!
//! Pattern: Specification (tests).

use fs_document_module::{
    ContentLimit, ContentProblem, DocumentCommands, DocumentText, ShownTypes,
};
use fs_kernel_types::{BaseKinds, BasicType, KindName, PublishedKinds};

fn text(media: &str, body: &str) -> Result<DocumentText, ContentProblem> {
    DocumentText::new(
        media,
        body,
        &ShownTypes::standard(),
        ContentLimit::standard(),
    )
}

#[test]
fn the_base_kind_document_has_content_and_a_required_media_type() {
    let kind = BaseKinds.kind(&KindName::document()).unwrap();
    kind.validate().unwrap();
    assert_eq!(kind.parents(), [KindName::creative_work()]);
    let field = |n: &str| kind.fields.iter().find(|f| f.name == n).unwrap();
    assert_eq!(field("content").basic, BasicType::MultilineText);
    assert_eq!(field("mediaType").basic, BasicType::MediaType);
    assert!(field("mediaType").required);
}

#[test]
fn the_four_command_keys_are_made_from_the_kind_key() {
    let keys = DocumentCommands::new().unwrap();
    let said: Vec<String> = keys.all().iter().map(ToString::to_string).collect();
    assert_eq!(
        said,
        [
            "document.list",
            "document.get",
            "document.create",
            "document.edit"
        ]
    );
}

#[test]
fn markdown_is_taken_and_written_in_lower_case() {
    let t = text("Text/Markdown", "# Title").unwrap();
    assert_eq!(t.media_type().as_str(), "text/markdown");
    assert_eq!(t.as_str(), "# Title");
}

#[test]
fn a_valid_media_type_that_cannot_be_shown_is_refused_by_name() {
    assert_eq!(
        text("application/x-evil", "x"),
        Err(ContentProblem::NotShown("application/x-evil".to_owned()))
    );
}

#[test]
fn nonsense_and_parameters_are_no_media_type() {
    assert!(matches!(
        text("markdown", "x"),
        Err(ContentProblem::BadMediaType(_))
    ));
    assert!(matches!(
        text("", "x"),
        Err(ContentProblem::BadMediaType(_))
    ));
    assert!(matches!(
        text("text/markdown; charset=utf-8", "x"),
        Err(ContentProblem::BadMediaType(_))
    ));
}

#[test]
fn a_text_over_the_limit_is_refused_and_one_at_the_limit_is_taken() {
    let shown = ShownTypes::standard();
    let limit = ContentLimit::bytes(4);
    assert!(DocumentText::new("text/plain", "abcd", &shown, limit).is_ok());
    assert_eq!(
        DocumentText::new("text/plain", "abcde", &shown, limit),
        Err(ContentProblem::TooLong { max: 4 })
    );
}

#[test]
fn a_settings_profile_can_list_more_types() {
    let shown = ShownTypes::of(&["text/markdown", "text/x-rust"]).unwrap();
    assert!(
        DocumentText::new(
            "text/x-rust",
            "fn main() {}",
            &shown,
            ContentLimit::standard()
        )
        .is_ok()
    );
    assert!(ShownTypes::of(&["nope"]).is_err());
}
