//! The document module as a `ModuleCore` for `fs_rpc::Guarded`: the forms `rows` and `single-record`, and the commands
//! `document.list`, `document.get`, `document.create`, `document.edit`, and nothing else.
//!
//! Pattern: Adapter - binds `FormSource` (`page`, `invoke`) to the port `Documents` (generic, so the memory store runs the very same
//! core). The order check -> change -> report stands once in `Guarded<DocumentCore>`. Deviation: nothing can be taken back yet (delete
//! and restore come with the trash over the activity log): `changes` is empty and `command_of` names nothing, so the door answers
//! `unknown-change` to every revert. Rights are asked by `Guarded` and, once more before any read of the store, by `page`.

#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract `ModuleCore`
#![allow(clippy::unused_async_trait_impl)] // the trait is async, some methods have nothing to await

use fs_document_module::{Documents, PageRequest};
use fs_kernel_interfaces::module::{
    Applied, Blob, ChangeFeed, ChangePage, ChangesQuery, ClearedRevert, Context, Declaration,
    ModuleCore, ModuleRead, Page, PageQuery, Refusal, RightsRules, StepRef,
};
use fs_kernel_interfaces::object::Stamped;
use fs_kernel_module::{CommandKind, declaration, read_commands};
use fs_kernel_types::Utc;

use crate::catalog::COMMANDS;
use crate::errors::refusal_of;
use crate::forms::{
    COMMAND_CREATE, COMMAND_EDIT, COMMAND_GET, COMMAND_LIST, LEVEL, PROVIDER, Served, refuse,
    served,
};
use crate::limits::Limits;
use crate::rows::{row, whole};
use fs_kernel_interfaces::module::kinds;

/// The document module over one store of documents, the limits it keeps and the rules that say who may.
pub struct DocumentCore<D> {
    pub(crate) documents: D,
    pub(crate) limits: Limits,
    rules: Box<dyn RightsRules>,
    declared: Declaration,
}

/// What `catalog/commands.json` declares.
fn declared() -> Declaration {
    // The list and the new document are about the set, a look-up and an edit about one record.
    let commands = read_commands(COMMANDS, |key| match key {
        COMMAND_GET | COMMAND_EDIT => CommandKind::Record,
        _ => CommandKind::Set,
    })
    .expect("the embedded commands.json reads");
    declaration(&commands).expect("the embedded commands.json declares every command completely")
}

impl<D: Documents + 'static> DocumentCore<D> {
    /// The module over `documents` with these `limits`; `rules` say who may.
    #[must_use]
    pub fn new(documents: D, limits: Limits, rules: Box<dyn RightsRules>) -> Self {
        Self {
            documents,
            limits,
            rules,
            declared: declared(),
        }
    }

    /// What this module offers on a page of the list: a new document on the set.
    fn offer(page: &mut Page) {
        page.may = vec![COMMAND_CREATE.to_owned()];
    }

    async fn rows_page(&self, q: &PageQuery) -> Result<Page, Refusal> {
        if !q.scope.is_empty() && q.scope != "all" {
            return Err(refuse(
                kinds::UNKNOWN_SCOPE,
                "the rows of this module have the scope \"all\" (or none)",
            ));
        }
        let skip = match q.cursor.trim() {
            "" => 0,
            c => c.parse::<usize>().map_err(|_| {
                refuse(
                    kinds::BAD_ARGUMENTS,
                    "cursor: is the cursor of a page before",
                )
            })?,
        };
        let listed = self
            .documents
            .list(PageRequest {
                skip,
                take: self.limits.page.of(q.limit),
            })
            .await
            .map_err(|e| refusal_of(&e))?;
        let next = skip + listed.items.len();
        let mut page = Page::default();
        page.records = listed.items.iter().map(row).collect();
        page.total = Some(listed.total as u64);
        if next < listed.total {
            page.next = next.to_string();
        }
        Self::offer(&mut page);
        Ok(page)
    }

    async fn record_page(&self, scope: &str) -> Result<Page, Refusal> {
        let id =
            fs_document_module::DocumentId::read(scope.strip_prefix("urn:uuid:").unwrap_or(scope));
        let found = self.documents.get(&id).await.map_err(|e| refusal_of(&e))?;
        let mut page = Page::default();
        page.records = vec![whole(&found)];
        page.total = Some(1);
        Ok(page)
    }
}

impl<D: Documents + 'static> ModuleRead for DocumentCore<D> {
    fn level(&self) -> u32 {
        LEVEL
    }

    fn provider(&self) -> &str {
        PROVIDER
    }

    fn rules(&self) -> &dyn RightsRules {
        self.rules.as_ref()
    }

    fn declared(&self) -> &Declaration {
        &self.declared
    }

    async fn page(&self, cx: &Context, q: PageQuery) -> Result<Page, Refusal> {
        let Some(form) = served(&q.form) else {
            return Err(refuse(
                kinds::UNKNOWN_FORM,
                "this module draws rows@1.0.0 and single-record@1.2.0",
            ));
        };
        if self.rules.hidden(cx, "", "").is_some() {
            return Ok(Page::default());
        }
        match form {
            Served::Rows => self.rows_page(&q).await,
            Served::Record => self.record_page(&q.scope).await,
        }
    }

    async fn blob(&self, _cx: &Context, _record: &str, _field: &str) -> Result<Blob, Refusal> {
        Err(refuse(
            kinds::UNSUPPORTED,
            "this module has no image or file field",
        ))
    }

    async fn changes(&self, _cx: &Context, _q: ChangesQuery) -> Result<ChangePage, Refusal> {
        Ok(ChangePage::default())
    }

    fn feed(&self, _sink: ChangeFeed) {
        // No change feed yet: the answer of a command tells the new record.
    }
}

impl<D: Documents + 'static> ModuleCore for DocumentCore<D> {
    async fn apply(&self, sent: &Stamped) -> Result<Applied, Refusal> {
        let c = &sent.command().what;
        match c.command.as_str() {
            COMMAND_LIST => self.list(c).await,
            COMMAND_GET => self.get(c).await,
            COMMAND_CREATE => self.create(c, sent.at()).await,
            COMMAND_EDIT => self.edit(c, sent.at()).await,
            other => Err(refuse(
                kinds::UNKNOWN_COMMAND,
                format!("no command {other:?}"),
            )),
        }
    }

    /// No command of this module can be taken back yet. The door gets no further than `command_of`, which names nothing.
    async fn revert(
        &self,
        _cleared: ClearedRevert<'_>,
        _step: StepRef,
        _at: Utc,
    ) -> Result<Applied, Refusal> {
        Err(refuse(
            kinds::NOT_REVERTIBLE,
            "taking back comes with the trash over the activity log",
        ))
    }

    /// No change is recorded with its command (`changes` is empty): `None` for every change and every caller.
    async fn command_of(&self, _cx: &Context, _change: &str) -> Result<Option<String>, Refusal> {
        Ok(None)
    }
}
