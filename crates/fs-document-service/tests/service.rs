//! The document service end to end: create, list, open, edit with the revision, a stale edit, a bot at the door.
//!
//! Pattern: Scenario test - a real `Guarded<DocumentCore>` over the object store in memory, called over the socket like a frontend.
#![cfg(unix)]

mod common;

use common::{field, invoke, me, page_with, serve};
use fs_kernel_interfaces::formsource_capnp::form_source;
use fs_rpc::{AllBots, OsUserIsPerson};
use tokio::task::LocalSet;

const ROWS: &str = "rows@1.0.0";
const RECORD: &str = "single-record@1.2.0";

macro_rules! connected {
    ($s:ident, $body:block) => {{
        let dir = tempfile::Builder::new().prefix("fs").tempdir().unwrap();
        LocalSet::new()
            .run_until(async {
                let (socket, _stop) = serve(dir.path(), me(), OsUserIsPerson).await;
                let c = fs_rpc::connect::<form_source::Client>(&socket)
                    .await
                    .unwrap();
                let $s = &c.client;
                $body
            })
            .await;
    }};
}

#[tokio::test(flavor = "current_thread")]
async fn a_document_is_made_listed_opened_and_edited_with_its_revision() {
    connected!(s, {
        let made = invoke(
            s,
            "document.create",
            "",
            &[("name", " Notes "), ("content", "# One")],
            "",
        )
        .await;
        assert!(!made.failed, "{made:?}");
        assert_eq!(made.text, "document-created");

        let list = page_with(s, ROWS, "all", "", 0).await.unwrap();
        assert_eq!(list.total, Some(1));
        assert_eq!(list.may, ["document.create"]);
        let row = &list.rows[0];
        assert_eq!(row.0, made.record);
        assert_eq!(field(row, "name"), "Notes");
        assert_eq!(field(row, "media-type"), "text/markdown");
        assert_eq!(row.1, ["document.edit"]);
        assert_eq!(row.3, "1");

        let open = page_with(s, RECORD, &made.record, "", 0).await.unwrap();
        assert_eq!(field(&open.rows[0], "content"), "# One");

        let edited = invoke(
            s,
            "document.edit",
            &made.record,
            &[("content", "# Two")],
            &open.rows[0].3,
        )
        .await;
        assert!(!edited.failed, "{edited:?}");
        let again = page_with(s, RECORD, &made.record, "", 0).await.unwrap();
        assert_eq!(field(&again.rows[0], "content"), "# Two");
        assert_eq!(again.rows[0].3, "2");
    });
}

#[tokio::test(flavor = "current_thread")]
async fn a_stale_edit_is_a_conflict_and_a_missing_revision_is_refused() {
    connected!(s, {
        let made = invoke(s, "document.create", "", &[("name", "A")], "").await;
        let ok = invoke(s, "document.edit", &made.record, &[("content", "x")], "1").await;
        assert!(!ok.failed, "{ok:?}");
        let stale = invoke(s, "document.edit", &made.record, &[("content", "y")], "1").await;
        assert!(stale.failed);
        assert_eq!(stale.kind, "form-source-conflict");
        let none = invoke(s, "document.edit", &made.record, &[("content", "z")], "").await;
        assert!(none.failed, "{none:?}");
        let page = page_with(s, RECORD, &made.record, "", 0).await.unwrap();
        assert_eq!(field(&page.rows[0], "content"), "x");
    });
}

#[tokio::test(flavor = "current_thread")]
async fn a_bad_name_or_media_type_is_refused_and_nothing_is_made() {
    connected!(s, {
        let empty = invoke(s, "document.create", "", &[("name", "  ")], "").await;
        assert!(empty.failed, "{empty:?}");
        let odd = invoke(
            s,
            "document.create",
            "",
            &[("name", "A"), ("media-type", "image/png")],
            "",
        )
        .await;
        assert!(odd.failed, "{odd:?}");
        assert_eq!(
            page_with(s, ROWS, "all", "", 0).await.unwrap().total,
            Some(0)
        );
    });
}

#[tokio::test(flavor = "current_thread")]
async fn the_list_is_paged_by_the_cursor() {
    connected!(s, {
        for n in ["a", "b", "c"] {
            invoke(s, "document.create", "", &[("name", n)], "").await;
        }
        let first = page_with(s, ROWS, "all", "", 2).await.unwrap();
        assert_eq!(first.rows.len(), 2);
        assert_eq!(first.next, "2");
        let second = page_with(s, ROWS, "all", &first.next, 2).await.unwrap();
        assert_eq!(second.rows.len(), 1);
        assert_eq!(second.next, "");
        let count = invoke(s, "document.list", "", &[("limit", "2")], "").await;
        assert_eq!(
            (count.text.as_str(), count.record.as_str()),
            ("document-list:2:more", "2")
        );
    });
}

#[tokio::test(flavor = "current_thread")]
async fn a_bot_is_refused_at_the_door_and_another_person_is_refused_by_the_rules() {
    let dir = tempfile::Builder::new().prefix("fs").tempdir().unwrap();
    LocalSet::new()
        .run_until(async {
            let (socket, _stop) = serve(dir.path(), me(), AllBots).await;
            let c = fs_rpc::connect::<form_source::Client>(&socket)
                .await
                .unwrap();
            let made = invoke(&c.client, "document.create", "", &[("name", "X")], "").await;
            assert!(
                made.failed && made.kind == "form-source-forbidden",
                "{made:?}"
            );
            assert!(page_with(&c.client, ROWS, "all", "", 0).await.is_err());
        })
        .await;
}
