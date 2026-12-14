//! The factory of the capability of one connection.
//!
//! Pattern: Factory - `DocumentService` hands every connection fs-rpc accepts the `FormSource` of the one `Guarded<DocumentCore>`
//! (rights asked by the owner-only rules before every change and every read, never by this file). The caller is read by the system
//! (`SO_PEERCRED` on Unix); a connection whose caller the system does not tell is dropped by fs-rpc and reported to `refused`.

use std::rc::Rc;

use fs_document_module::Documents;
use fs_rpc::{Caller, CallerError, Guarded, PerConnection, Ports};

use crate::core::DocumentCore;

/// The service: one store behind one guarded core, one `FormSource` per connection.
pub struct DocumentService<D: Documents + 'static> {
    guarded: Guarded<DocumentCore<D>>,
    refused: Rc<dyn Fn(&CallerError)>,
}

impl<D: Documents + 'static> DocumentService<D> {
    /// Serve `core` behind the wrapper with the `ports` of a composition root (the one way `FormSource` leaves this module).
    ///
    /// # Panics
    /// Outside a `LocalSet`: `Guarded::new` starts the pump of the change feed as a local task.
    pub fn guarding(
        core: DocumentCore<D>,
        ports: Ports,
        refused: impl Fn(&CallerError) + 'static,
    ) -> Self {
        Self {
            guarded: Guarded::new(core, ports),
            refused: Rc::new(refused),
        }
    }
}

impl<D: Documents + 'static> PerConnection for DocumentService<D> {
    fn bootstrap(&mut self, caller: &Caller) -> capnp::capability::Client {
        self.guarded.connect(caller).client
    }

    fn refused(&mut self, why: &CallerError) {
        (self.refused)(why);
    }
}
