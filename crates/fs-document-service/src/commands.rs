//! The four commands of the module: `document.list`, `document.get`, `document.create`, `document.edit`.
//!
//! Pattern: Command (one method per command over the port `Documents`) - the text values of the wire checked into the values of the
//! module once (`DocumentName`, `DocumentText`), a failure of the port as a `Refusal`. The actor is the connection, never an argument;
//! whether the caller may is asked by `Guarded` (the rules of the owner) before `apply`.

#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract `ModuleCore`

use fs_document_module::{DocumentName, DocumentText, Documents, PageRequest};
use fs_kernel_interfaces::module::{Applied, Invocation, Refusal};
use fs_kernel_types::Utc;

use crate::args::{CREATE_ARGS, EDIT_ARGS, GET_ARGS, LIST_ARGS, bad, collect, target};
use crate::core::DocumentCore;
use crate::errors::refusal_of;
use crate::forms::refuse;
use crate::revision::revision_of;
use fs_kernel_interfaces::module::kinds;

fn done(record: &str, text: &str) -> Applied {
    let mut done = Applied::default();
    record.clone_into(&mut done.record);
    text.clone_into(&mut done.text);
    done
}

fn set_only(c: &Invocation) -> Result<(), Refusal> {
    if c.record.as_deref().is_some_and(|r| !r.is_empty()) {
        return Err(bad(&c.command, "is about the set: `record` must be empty"));
    }
    Ok(())
}

fn no_expect(c: &Invocation) -> Result<(), Refusal> {
    if c.expect.is_some() {
        return Err(refuse(
            kinds::UNSUPPORTED,
            format!(
                "{} has no compare-and-set: `expect` is not taken",
                c.command
            ),
        ));
    }
    Ok(())
}

impl<D: Documents + 'static> DocumentCore<D> {
    pub(crate) async fn list(&self, c: &Invocation) -> Result<Applied, Refusal> {
        let got = collect(&c.args, &LIST_ARGS)?;
        no_expect(c)?;
        let skip = match got
            .get("cursor")
            .map(|c| c.trim())
            .filter(|c| !c.is_empty())
        {
            None => 0,
            Some(c) => c
                .parse::<usize>()
                .map_err(|_| bad("cursor", "is the cursor of a page before"))?,
        };
        let asked = match got.get("limit").map(|l| l.trim()).filter(|l| !l.is_empty()) {
            None => 0,
            Some(l) => l.parse::<u32>().map_err(|_| bad("limit", "is a number"))?,
        };
        let page = self
            .documents
            .list(PageRequest {
                skip,
                take: self.limits.page.of(asked),
            })
            .await
            .map_err(|e| refusal_of(&e))?;
        let next = skip + page.items.len();
        let more = next < page.total;
        Ok(done(
            &if more {
                next.to_string()
            } else {
                String::new()
            },
            &format!(
                "document-list:{}{}",
                page.items.len(),
                if more { ":more" } else { "" }
            ),
        ))
    }

    pub(crate) async fn get(&self, c: &Invocation) -> Result<Applied, Refusal> {
        let got = collect(&c.args, &GET_ARGS)?;
        no_expect(c)?;
        let id = target(c, got.get("id"))?;
        let found = self.documents.get(&id).await.map_err(|e| refusal_of(&e))?;
        Ok(done(found.id().as_str(), "document-found"))
    }

    pub(crate) async fn create(&self, c: &Invocation, at: Utc) -> Result<Applied, Refusal> {
        let got = collect(&c.args, &CREATE_ARGS)?;
        set_only(c)?;
        no_expect(c)?;
        let name = DocumentName::new(got.get("name").map_or("", String::as_str))
            .map_err(|e| refusal_of(&e))?;
        let media = got
            .get("media-type")
            .map(|m| m.trim())
            .filter(|m| !m.is_empty())
            .unwrap_or_else(|| self.limits.shown.first().as_str());
        let text = DocumentText::new(
            media,
            got.get("content").map_or("", String::as_str),
            &self.limits.shown,
            self.limits.text,
        )
        .map_err(|e| refusal_of(&e.into()))?;
        let made = self
            .documents
            .create(name, text, at)
            .await
            .map_err(|e| refusal_of(&e))?;
        Ok(done(made.id().as_str(), "document-created"))
    }

    pub(crate) async fn edit(&self, c: &Invocation, at: Utc) -> Result<Applied, Refusal> {
        let got = collect(&c.args, &EDIT_ARGS)?;
        let id = target(c, got.get("id"))?;
        let seen = c
            .expected_revision()
            .as_ref()
            .and_then(revision_of)
            .ok_or_else(|| {
                refuse(
                    kinds::BAD_ARGUMENTS,
                    "document.edit needs the revision the caller saw in `expect`",
                )
            })?;
        let content = got
            .get("content")
            .ok_or_else(|| bad("content", "is missing"))?;
        // The media type stays what it is: the editor changes the text, not its kind.
        let old = self.documents.get(&id).await.map_err(|e| refusal_of(&e))?;
        let text = DocumentText::new(
            old.text().media_type().as_str(),
            content,
            &self.limits.shown,
            self.limits.text,
        )
        .map_err(|e| refusal_of(&e.into()))?;
        let edited = self
            .documents
            .edit(&id, seen, text, at)
            .await
            .map_err(|e| refusal_of(&e))?;
        Ok(done(edited.id().as_str(), "document-edited"))
    }
}
