//! What the document module tells the shell of every module service about its start.
//!
//! Pattern: Factory Method (`DoorStart::doors`) over the one [`build`]: the doors are made from the start value of the shell (its
//! data folder, owner and ports). The wait for the person "me" is the shell's (`serve_late`), not the module's.

use std::io;

use fs_document_store::ObjectDocuments;
use fs_kernel_service_shell::{About, DoorStart, ModuleName, ModuleService};
use fs_objects::TursoStore;
use fs_rpc::{ServerIdentity, Start};

use crate::compose::{NAME, build};
use crate::forms::PROGRAM;
use crate::service::DocumentService;

/// The document module as a service. It has no sample and never starts without its owner.
#[derive(Clone, Copy, Debug, Default)]
pub struct DocumentModule;

impl ModuleService for DocumentModule {
    fn module(&self) -> ModuleName {
        ModuleName::new(PROGRAM)
    }

    fn identity(&self) -> ServerIdentity {
        ServerIdentity::new(NAME, env!("CARGO_PKG_VERSION"))
    }

    fn about(&self) -> About {
        About(
            "Serves the form source of the module document (forms rows, single-record; commands document.list, document.get, document.create, document.edit); the actor is the connection.",
        )
    }
}

impl DoorStart for DocumentModule {
    type Doors = DocumentService<ObjectDocuments<TursoStore>>;

    async fn doors(&self, start: &Start) -> io::Result<Self::Doors> {
        build(start).await
    }
}
