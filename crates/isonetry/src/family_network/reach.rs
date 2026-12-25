use std::net::{Ipv4Addr, SocketAddr, TcpListener};
use std::sync::Arc;
use std::time::Duration;

use graphshell_native::{
    carrier::projection_alpn,
    invitation::{Card, Invitation, InvitationParty, InvitationTerms},
    network_carrier::dial_projection_session_bound,
};
use murm_overlay::iroh_mdns::MdnsDiscoveryMode;
use murm_sync::IrohOverlay;
use transport::{IrohTransport, PeerID, ReticulumInterface, ReticulumTransport, RnsRoute};

mod admission;
mod stream;

pub use admission::{Replayed, TablePolicies, admit};
pub use stream::{TableCarrier, TableStream, Traffic};

const RETICULUM: &str = "reticulum";
const ANNOUNCE_INTERVAL: Duration = Duration::from_secs(2);
const RELAY_WAIT: Duration = Duration::from_secs(10);

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reach {
    Internet,
    ThisNetwork,
    Reticulum {
        listen: Option<SocketAddr>,
        connect: Vec<SocketAddr>,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Patience {
    pub connect: Duration,
    pub reply: Duration,
    pub heartbeat: Option<Duration>,
}

impl Reach {
    pub fn patience(&self) -> Patience {
        match self {
            Self::Internet | Self::ThisNetwork => Patience {
                connect: Duration::from_secs(15),
                reply: Duration::from_secs(20),
                heartbeat: None,
            },
            Self::Reticulum { .. } => Patience {
                connect: Duration::from_secs(45),
                reply: Duration::from_secs(120),
                heartbeat: Some(Duration::from_secs(10)),
            },
        }
    }

    pub fn keeps_copies(&self) -> bool {
        !matches!(self, Self::Reticulum { .. })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CardAddress {
    Iroh(String),
    Reticulum {
        route: RnsRoute,
        addresses: Vec<SocketAddr>,
    },
}

impl CardAddress {
    pub fn parse(text: &str) -> Result<Self, String> {
        let mut words = text.split_whitespace();
        let first = words.next().ok_or("the table card has no address")?;
        if first != RETICULUM {
            return Ok(Self::Iroh(text.trim().to_owned()));
        }
        let route = words
            .next()
            .and_then(|word| word.parse::<RnsRoute>().ok())
            .ok_or("the table card's Reticulum address is damaged")?;
        let addresses = words
            .map(str::parse)
            .collect::<Result<Vec<SocketAddr>, _>>()
            .map_err(|_| "the table card's Reticulum address is damaged")?;
        Ok(Self::Reticulum { route, addresses })
    }

    pub fn text(&self) -> String {
        match self {
            Self::Iroh(ticket) => ticket.clone(),
            Self::Reticulum { route, addresses } => addresses
                .iter()
                .fold(format!("{RETICULUM} {route}"), |text, address| {
                    format!("{text} {address}")
                }),
        }
    }

    pub fn peer(&self) -> Result<PeerID, String> {
        match self {
            Self::Iroh(ticket) => transport::parse_ticket(ticket)
                .map(|(peer, _)| peer)
                .map_err(|error| error.to_string()),
            Self::Reticulum { route, .. } => Ok(route.peer()),
        }
    }
}

fn with_port(address: SocketAddr) -> Result<SocketAddr, String> {
    if address.port() != 0 {
        return Ok(address);
    }
    let free = TcpListener::bind(address)
        .and_then(|listener| listener.local_addr())
        .map_err(|error| format!("no free port at {}: {error}", address.ip()))?;
    Ok(free)
}

async fn internet(
    party: &dyn InvitationParty,
    terms: &InvitationTerms,
) -> Result<IrohTransport, String> {
    let key = party.carrier(terms.label)?;
    let relays: Vec<transport::RelayUrl> = iroh::defaults::prod::default_relay_map().urls();
    let builder = relays.into_iter().fold(
        IrohTransport::builder_for(&key).alpns(vec![projection_alpn()]),
        |builder, relay| builder.relay_url(relay),
    );
    let transport = builder
        .address_lookup(iroh::address_lookup::PkarrPublisher::n0_dns())
        .address_lookup(iroh::address_lookup::PkarrResolver::n0_dns())
        .address_lookup(iroh::address_lookup::DnsAddressLookup::n0_dns())
        .bind()
        .await
        .map_err(|error| error.to_string())?;
    let _ = tokio::time::timeout(RELAY_WAIT, transport.endpoint().online()).await;
    Ok(transport)
}

async fn overlay(
    carrier: IrohTransport,
    records: bool,
    discovery: bool,
) -> Result<IrohOverlay, String> {
    let builder = IrohOverlay::builder();
    let builder = if records { builder.gossip() } else { builder };
    let builder = if discovery {
        builder.mdns(MdnsDiscoveryMode::Active)
    } else {
        builder
    };
    builder
        .mount(Arc::new(carrier))
        .await
        .map_err(|error| error.to_string())
}

async fn this_network(
    party: &dyn InvitationParty,
    terms: &InvitationTerms,
    records: bool,
) -> Result<IrohOverlay, String> {
    let key = party.carrier(terms.label)?;
    let bind = || async {
        IrohTransport::builder_for(&key)
            .alpns(vec![projection_alpn()])
            .bind()
            .await
            .map_err(|error| error.to_string())
    };
    match overlay(bind().await?, records, true).await {
        Ok(found) => Ok(found),
        Err(_) => overlay(bind().await?, records, false).await,
    }
}

async fn reticulum(
    party: &dyn InvitationParty,
    terms: &InvitationTerms,
    listen: Option<SocketAddr>,
    connect: &[SocketAddr],
) -> Result<ReticulumTransport, String> {
    let key = party.carrier(terms.label)?;
    let interfaces = listen
        .map(|bind| ReticulumInterface::TcpServer { bind })
        .into_iter()
        .chain(
            connect
                .iter()
                .map(|&addr| ReticulumInterface::TcpClient { addr }),
        )
        .collect();
    ReticulumTransport::builder_for(&key)
        .interfaces(interfaces)
        .alpns(vec![projection_alpn()])
        .announce_interval(ANNOUNCE_INTERVAL)
        .connect_timeout(Duration::from_secs(45))
        .reliable_links(true)
        .bind()
        .await
        .map_err(|error| error.to_string())
}

pub async fn host(
    reach: &Reach,
    party: &dyn InvitationParty,
    terms: &InvitationTerms,
    records: bool,
) -> Result<(TableCarrier, String), String> {
    match reach {
        Reach::Internet => {
            let mounted = overlay(internet(party, terms).await?, records, false).await?;
            let ticket = mounted.ticket().await.map_err(|error| error.to_string())?;
            Ok((TableCarrier::iroh(mounted), ticket))
        },
        Reach::ThisNetwork => {
            let mounted = this_network(party, terms, records).await?;
            let ticket = mounted.ticket().await.map_err(|error| error.to_string())?;
            Ok((TableCarrier::iroh(mounted), ticket))
        },
        Reach::Reticulum { listen, connect } => {
            if listen.is_none() && connect.is_empty() {
                return Err("Choose an address for friends to reach you at.".into());
            }
            if listen.is_some_and(|address| address.ip().is_unspecified()) {
                return Err("Use the address your friends can reach, not 0.0.0.0.".into());
            }
            let listen = listen.map(with_port).transpose()?;
            let transport = reticulum(party, terms, listen, connect).await?;
            let card = CardAddress::Reticulum {
                route: transport.route(),
                addresses: listen.into_iter().chain(connect.iter().copied()).collect(),
            };
            Ok((TableCarrier::reticulum(transport), card.text()))
        },
    }
}

pub async fn guest(
    reach: &Reach,
    party: &dyn InvitationParty,
    terms: &InvitationTerms,
    records: bool,
    card: &CardAddress,
) -> Result<TableCarrier, String> {
    match (reach, card) {
        (Reach::Reticulum { listen, connect }, CardAddress::Reticulum { addresses, .. }) => {
            let listen = listen.map(with_port).transpose()?;
            if listen.is_some() || !connect.is_empty() {
                return reticulum(party, terms, listen, connect)
                    .await
                    .map(TableCarrier::reticulum);
            }
            let mut failure = "the table card names no address to connect to".to_owned();
            for address in addresses {
                match reticulum(party, terms, None, std::slice::from_ref(address)).await {
                    Ok(transport) => return Ok(TableCarrier::reticulum(transport)),
                    Err(error) => failure = error,
                }
            }
            Err(failure)
        },
        (Reach::Reticulum { .. }, CardAddress::Iroh(_)) => {
            Err("This table is not on Reticulum. Join it over the internet or this network.".into())
        },
        (_, CardAddress::Reticulum { .. }) => {
            Err("This table is reached over Reticulum. Choose Reticulum to join it.".into())
        },
        (Reach::Internet, CardAddress::Iroh(_)) => {
            overlay(internet(party, terms).await?, records, false)
                .await
                .map(TableCarrier::iroh)
        },
        (Reach::ThisNetwork, CardAddress::Iroh(_)) => this_network(party, terms, records)
            .await
            .map(TableCarrier::iroh),
    }
}

pub async fn dial(
    carrier: &TableCarrier,
    party: &dyn InvitationParty,
    terms: &InvitationTerms,
    invitation: &Invitation,
    card: &Card,
) -> Result<(PeerID, TableStream), String> {
    let peer = carrier.meet(&CardAddress::parse(&card.ticket)?).await?;
    if peer.to_bytes() != card.owner.peer() {
        return Err("the card's address names another holder".into());
    }
    let stream = dial_projection_session_bound(
        carrier,
        peer,
        |binding| invitation.hello_bound(terms, party, super::invited::profile(), binding),
        &Default::default(),
    )
    .await
    .map_err(|error| error.to_string())?
    .map_err(|reason| format!("admission refused: {reason:?}"))?;
    Ok((peer, stream))
}

pub fn any_loopback() -> SocketAddr {
    SocketAddr::from((Ipv4Addr::LOCALHOST, 0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn card_addresses_are_read_or_refused() {
        assert_eq!(
            CardAddress::parse("endpointabc").unwrap(),
            CardAddress::Iroh("endpointabc".into())
        );
        assert!(CardAddress::parse("reticulum nonsense").is_err());
        assert!(CardAddress::parse("").is_err());
    }
}
