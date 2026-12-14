//! What the module says about itself, and the refusals it speaks.
//!
//! Pattern: Adapter - the names of `catalog/forms.json` and `catalog/commands.json` as constants, and the `Refusal` of the module
//! contract (`fs_kernel_interfaces::module`) as one function; the wrapper adds the prefix `form-source-`.

#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract `ModuleCore`

use fs_kernel_interfaces::forms::parse_key;
use fs_kernel_interfaces::module::{NamedKind, Refusal};

/// Who the service says it is in `hello`: the module name and the contract.
pub const PROVIDER: &str = "document";
/// The module name of the socket and the data folder (`document.sock`).
pub const PROGRAM: &str = "document";
/// The level of `FormSource` this core says: 1 = page and invoke (nothing is logged for taking back yet).
pub const LEVEL: u32 = 1;
/// The list of documents; `catalog/forms.json` declares it as `1.0.0`.
pub const FORM_ROWS: &str = "rows@1.0.0";
/// One document as a whole and editable (scope = its id); declared as `1.2.0`.
pub const FORM_RECORD: &str = "single-record@1.2.0";
/// The commands, the capability keys of `catalog/commands.json`.
pub const COMMAND_LIST: &str = "document.list";
/// `document.get`: one document by id (read).
pub const COMMAND_GET: &str = "document.get";
/// `document.create`: a new document.
pub const COMMAND_CREATE: &str = "document.create";
/// `document.edit`: replace the text of a document (with the revision it was read at).
pub const COMMAND_EDIT: &str = "document.edit";

/// Which of its forms a key names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Served {
    /// `rows@1.0`: the list.
    Rows,
    /// `single-record@1.2`: one document.
    Record,
}

/// The form a key `name@x.y` or `name@x.y.z` names (the patch does not count), if this module draws it.
pub(crate) fn served(form: &str) -> Option<Served> {
    let (name, v) = parse_key(form)?;
    match (name, v.major, v.minor) {
        ("rows", 1, 0) => Some(Served::Rows),
        ("single-record", 1, 2) => Some(Served::Record),
        _ => None,
    }
}

/// A refusal of `kind` with a reason for people (the status is the kind's).
pub(crate) fn refuse(kind: &'static NamedKind, detail: impl AsRef<str>) -> Refusal {
    Refusal::saying(&kind, detail.as_ref())
}
