use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::task::{Context, Poll};
use std::time::Duration;

use murm_sync::IrohOverlay;
use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};
use transport::{
    AcceptedSession, Alpn, IngressContext, IrohStream, OutboundSession, PeerID, ReticulumStream,
    ReticulumTransport, Transport, TransportError,
};

use super::CardAddress;

#[derive(Debug, Default)]
pub struct Traffic {
    sent: AtomicU64,
    received: AtomicU64,
}

impl Traffic {
    pub fn sent(&self) -> u64 {
        self.sent.load(Ordering::Relaxed)
    }

    pub fn received(&self) -> u64 {
        self.received.load(Ordering::Relaxed)
    }

    pub fn total(&self) -> u64 {
        self.sent() + self.received()
    }
}

enum Raw {
    Iroh(IrohStream),
    Reticulum(ReticulumStream),
}

pub struct TableStream {
    raw: Raw,
    traffic: Arc<Traffic>,
}

impl TableStream {
    pub fn traffic(&self) -> Arc<Traffic> {
        Arc::clone(&self.traffic)
    }

    fn new(raw: Raw) -> Self {
        Self {
            raw,
            traffic: Arc::default(),
        }
    }
}

impl AsyncRead for TableStream {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<std::io::Result<()>> {
        let before = buf.filled().len();
        let polled = match &mut self.raw {
            Raw::Iroh(stream) => Pin::new(stream).poll_read(cx, buf),
            Raw::Reticulum(stream) => Pin::new(stream).poll_read(cx, buf),
        };
        let read = (buf.filled().len() - before) as u64;
        self.traffic.received.fetch_add(read, Ordering::Relaxed);
        polled
    }
}

impl AsyncWrite for TableStream {
    fn poll_write(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<std::io::Result<usize>> {
        let polled = match &mut self.raw {
            Raw::Iroh(stream) => Pin::new(stream).poll_write(cx, buf),
            Raw::Reticulum(stream) => Pin::new(stream).poll_write(cx, buf),
        };
        if let Poll::Ready(Ok(written)) = &polled {
            self.traffic
                .sent
                .fetch_add(*written as u64, Ordering::Relaxed);
        }
        polled
    }

    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<std::io::Result<()>> {
        match &mut self.raw {
            Raw::Iroh(stream) => Pin::new(stream).poll_flush(cx),
            Raw::Reticulum(stream) => Pin::new(stream).poll_flush(cx),
        }
    }

    fn poll_shutdown(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<std::io::Result<()>> {
        match &mut self.raw {
            Raw::Iroh(stream) => Pin::new(stream).poll_shutdown(cx),
            Raw::Reticulum(stream) => Pin::new(stream).poll_shutdown(cx),
        }
    }
}

#[derive(Clone)]
pub enum TableCarrier {
    Iroh(Arc<IrohOverlay>),
    Reticulum(Arc<ReticulumTransport>),
}

impl TableCarrier {
    pub fn iroh(overlay: IrohOverlay) -> Self {
        Self::Iroh(Arc::new(overlay))
    }

    pub fn reticulum(transport: ReticulumTransport) -> Self {
        Self::Reticulum(Arc::new(transport))
    }

    pub fn overlay(&self) -> Option<&Arc<IrohOverlay>> {
        match self {
            Self::Iroh(overlay) => Some(overlay),
            Self::Reticulum(_) => None,
        }
    }

    pub async fn meet(&self, card: &CardAddress) -> Result<PeerID, String> {
        match (self, card) {
            (Self::Iroh(overlay), CardAddress::Iroh(ticket)) => overlay
                .add_peer_ticket(ticket)
                .await
                .map_err(|error| error.to_string()),
            (Self::Reticulum(transport), CardAddress::Reticulum { route, .. }) => transport
                .add_route(route)
                .map_err(|error| error.to_string()),
            _ => Err("the table card is for another kind of connection".into()),
        }
    }

    pub async fn add_topic(&self, peer: PeerID, topic: [u8; 32]) -> Result<(), String> {
        match self {
            Self::Iroh(overlay) => overlay
                .add_topics(peer, &[topic])
                .await
                .map_err(|error| error.to_string()),
            Self::Reticulum(_) => Ok(()),
        }
    }

    pub async fn close(&self) {
        match self {
            Self::Iroh(overlay) => {
                let _ = overlay.close().await;
            },
            Self::Reticulum(transport) => transport.shutdown(Duration::from_secs(1)).await,
        }
    }
}

impl Transport for TableCarrier {
    type Stream = TableStream;

    fn local_peer_id(&self) -> PeerID {
        match self {
            Self::Iroh(overlay) => overlay.local_peer_id(),
            Self::Reticulum(transport) => transport.local_peer_id(),
        }
    }

    fn carrier_context(&self) -> IngressContext {
        match self {
            Self::Iroh(overlay) => overlay.carrier_context(),
            Self::Reticulum(transport) => transport.carrier_context(),
        }
    }

    fn holds_route(&self, peer: PeerID) -> Option<bool> {
        match self {
            Self::Iroh(overlay) => overlay.holds_route(peer),
            Self::Reticulum(transport) => transport.holds_route(peer),
        }
    }

    async fn connect(&self, peer: PeerID, alpn: Alpn) -> Result<TableStream, TransportError> {
        self.connect_session(peer, alpn)
            .await
            .map(|session| session.stream)
    }

    async fn connect_session(
        &self,
        peer: PeerID,
        alpn: Alpn,
    ) -> Result<OutboundSession<TableStream>, TransportError> {
        Ok(match self {
            Self::Iroh(overlay) => {
                let session = overlay.connect_session(peer, alpn).await?;
                OutboundSession {
                    stream: TableStream::new(Raw::Iroh(session.stream)),
                    protocol: session.protocol,
                    authenticated_initiator: session.authenticated_initiator,
                    shared_link: session.shared_link,
                    context: session.context,
                }
            },
            Self::Reticulum(transport) => {
                let session = transport.connect_session(peer, alpn).await?;
                OutboundSession {
                    stream: TableStream::new(Raw::Reticulum(session.stream)),
                    protocol: session.protocol,
                    authenticated_initiator: session.authenticated_initiator,
                    shared_link: session.shared_link,
                    context: session.context,
                }
            },
        })
    }

    async fn accept(&self, alpn: Alpn) -> Result<AcceptedSession<TableStream>, TransportError> {
        Ok(match self {
            Self::Iroh(overlay) => {
                let session = overlay.accept(alpn).await?;
                AcceptedSession {
                    stream: TableStream::new(Raw::Iroh(session.stream)),
                    protocol: session.protocol,
                    peer: session.peer,
                    ingress: session.ingress,
                }
            },
            Self::Reticulum(transport) => {
                let session = transport.accept(alpn).await?;
                AcceptedSession {
                    stream: TableStream::new(Raw::Reticulum(session.stream)),
                    protocol: session.protocol,
                    peer: session.peer,
                    ingress: session.ingress,
                }
            },
        })
    }
}
