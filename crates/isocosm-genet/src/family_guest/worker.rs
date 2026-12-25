use super::kept::Table;
use super::session::{Ended, Session};
use super::*;

const FIRST_DELAY: Duration = Duration::from_millis(500);
const LONGEST_DELAY: Duration = Duration::from_secs(30);

pub(super) struct Settings {
    pub handle: tokio::runtime::Handle,
    pub identity: Arc<dyn Signer + Send + Sync>,
    pub reach: Reach,
    pub records: bool,
    pub invitation_path: PathBuf,
    pub card_path: PathBuf,
    pub route_path: PathBuf,
    pub offer_path: Option<PathBuf>,
    pub request_path: Option<PathBuf>,
    pub kept_path: PathBuf,
    pub author_topic: Option<[u8; 32]>,
    pub peer: [u8; 32],
    pub carrier: CarrierSlot,
    #[cfg(test)]
    pub meters: Meters,
}

pub(super) fn run(
    settings: Settings,
    mut commands: command::UnboundedReceiver<Command>,
    send: &dyn Fn(Event),
) {
    let mut table = Table::open(settings.kept_path.clone());
    if table.has_seen_anything() {
        send(Event::Connected(false));
        send(Event::Status("Showing the table as you last saw it".into()));
        send(Event::Projections(table.views(false)));
    }
    send(Event::Status("Waiting for the host's invitation".into()));
    let mut delay = FIRST_DELAY;
    loop {
        if commands.is_closed() {
            break;
        }
        let mut pause = FIRST_DELAY;
        if settings.invitation_path.exists()
            && (settings.card_path.exists() || settings.route_path.exists())
        {
            let mut joined = false;
            let ended = Session::join(&settings, &mut table, send).and_then(|mut session| {
                joined = true;
                session.serve(&mut commands, send)
            });
            match ended {
                Ok(Ended::Closed) => break,
                Err(error) => {
                    send(Event::Status(format!("Reconnecting to the table: {error}")));
                    let (released, wait) = mpsc::channel();
                    send(Event::Disconnected(released));
                    if wait.recv().is_err() {
                        break;
                    }
                    if table.has_seen_anything() {
                        send(Event::Projections(table.views(false)));
                    }
                    if joined {
                        delay = FIRST_DELAY;
                    }
                    pause = delay;
                    delay = (delay * 2).min(LONGEST_DELAY);
                },
            }
        }
        if !wait_offline(&settings.handle, &mut commands, &mut table, pause, send) {
            break;
        }
    }
}

fn wait_offline(
    handle: &tokio::runtime::Handle,
    commands: &mut command::UnboundedReceiver<Command>,
    table: &mut Table,
    pause: Duration,
    send: &dyn Fn(Event),
) -> bool {
    let until = std::time::Instant::now() + pause;
    loop {
        let left = until.saturating_duration_since(std::time::Instant::now());
        if left.is_zero() {
            return true;
        }
        let next = handle.block_on(async { tokio::time::timeout(left, commands.recv()).await });
        match next {
            Err(_) => return true,
            Ok(None) => return false,
            Ok(Some(Command::Look(projection))) => table.look(projection),
            Ok(Some(Command::Invoke(request))) => {
                send(Event::Status(table.act_offline(request)));
                send(Event::Projections(table.views(false)));
            },
            #[cfg(test)]
            Ok(Some(Command::ReadResource(_, reply))) => {
                let _ = reply.send(Err("not connected".into()));
            },
        }
    }
}
