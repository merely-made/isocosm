use super::host::{self, Hosting};
use crate::family_table::FamilyTable;
use crate::family_table::host_net::{Bound, HostNet, bind};
use crate::peer_session::custody::TableIdentity;
use isocosm_views::ShareWay;
use isonetry::family_network::reach::Reach;
use std::path::Path;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, SendError, TryRecvError, channel};

pub(super) struct Opening {
    bound: Receiver<Result<Bound, String>>,
    pub hosting: Hosting,
    pub identity: TableIdentity,
}

impl Opening {
    pub(super) fn start(
        hosting: Hosting,
        identity: TableIdentity,
        reach: Reach,
        wake: Arc<dyn Fn() + Send + Sync>,
    ) -> Result<Self, String> {
        let (sender, bound) = channel();
        let signer = Arc::clone(&identity.signer);
        std::thread::Builder::new()
            .name("isocosm-open".into())
            .spawn(move || {
                if let Err(SendError(Ok(unwanted))) = sender.send(bind(&reach, &signer, false)) {
                    unwanted.close();
                }
                wake();
            })
            .map_err(|error| error.to_string())?;
        Ok(Self { bound, hosting, identity })
    }

    pub(super) fn poll(&self) -> Option<Result<Bound, String>> {
        match self.bound.try_recv() {
            Ok(bound) => Some(bound),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => Some(Err("the connection was not made".into())),
        }
    }

    fn failed(&self) -> String {
        let check = match self.hosting.way {
            ShareWay::Reticulum => "Check the addresses and try again.",
            ShareWay::Internet | ShareWay::ThisNetwork => "Check your connection and try again.",
        };
        format!("Your table could not be opened to friends. {check}")
    }

    pub(super) fn complete(
        self,
        bound: Result<Bound, String>,
        table: Option<&mut FamilyTable>,
        wake: Arc<dyn Fn() + Send + Sync>,
    ) -> Result<(Hosting, HostNet), String> {
        let bound = bound.map_err(|detail| {
            eprintln!("[isocosm-family] the table was not opened: {detail}");
            self.failed()
        })?;
        let same = |table: &&mut FamilyTable| {
            host::folder(Path::new(""), table).file_name() == self.hosting.folder.file_name()
        };
        let Some(table) = table.filter(same) else {
            bound.close();
            return Err("The campaign changed while connecting. Open the table again.".into());
        };
        let net = self.hosting.finish(table, &self.identity, bound, wake)?;
        Ok((self.hosting, net))
    }
}
