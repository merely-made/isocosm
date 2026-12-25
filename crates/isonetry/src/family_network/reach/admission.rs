use std::pin::Pin;
use std::task::{Context, Poll};
use std::time::Duration;

use graphshell_native::{admission::ActionCheck, carrier::admit_stream_with};
use notochord::{AdmittedSession, LocalNetworkPolicy, RevocationLedger, SessionHello, read_frame};
use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};
use transport::AcceptedSession;

pub struct Replayed<S> {
    held: Vec<u8>,
    taken: usize,
    inner: S,
}

impl<S: AsyncRead + Unpin> AsyncRead for Replayed<S> {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<std::io::Result<()>> {
        if self.taken < self.held.len() {
            let count = buf.remaining().min(self.held.len() - self.taken);
            let from = self.taken;
            buf.put_slice(&self.held[from..from + count]);
            self.taken += count;
            return Poll::Ready(Ok(()));
        }
        Pin::new(&mut self.inner).poll_read(cx, buf)
    }
}

impl<S: AsyncWrite + Unpin> AsyncWrite for Replayed<S> {
    fn poll_write(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<std::io::Result<usize>> {
        Pin::new(&mut self.inner).poll_write(cx, buf)
    }

    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<std::io::Result<()>> {
        Pin::new(&mut self.inner).poll_flush(cx)
    }

    fn poll_shutdown(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<std::io::Result<()>> {
        Pin::new(&mut self.inner).poll_shutdown(cx)
    }
}

#[derive(Clone)]
pub struct TablePolicies(pub Vec<LocalNetworkPolicy>);

pub async fn admit<S>(
    accepted: AcceptedSession<S>,
    policies: &TablePolicies,
    now_ms: u64,
    active_sessions: u32,
    serves: ActionCheck<'_>,
) -> Result<AdmittedSession<Replayed<S>>, String>
where
    S: AsyncRead + AsyncWrite + Unpin,
{
    let (mut stream, facts) = accepted.into_session();
    let first = policies.0.first().ok_or("this table admits nobody")?;
    let limits = first.limits.clamped();
    let wait = Duration::from_millis(u64::from(limits.deadline_ms));
    let hello = tokio::time::timeout(wait, read_frame(&mut stream, limits.max_hello_bytes))
        .await
        .map_err(|_| "the player never introduced themselves")?
        .map_err(|error| error.to_string())?;
    let network = SessionHello::decode(&hello, &limits)
        .map_err(|error| error.to_string())?
        .claims()
        .network;
    let policy = policies
        .0
        .iter()
        .find(|policy| policy.network == network)
        .unwrap_or(first);
    let length = u32::try_from(hello.len()).map_err(|_| "the introduction is too long")?;
    let mut held = length.to_be_bytes().to_vec();
    held.extend(hello);
    let replayed = Replayed {
        held,
        taken: 0,
        inner: stream,
    };
    admit_stream_with(
        replayed,
        &facts,
        policy,
        &RevocationLedger::default(),
        now_ms,
        active_sessions,
        serves,
    )
    .await
    .map_err(|error| error.to_string())?
    .map_err(|refusal| format!("{refusal:?}"))
}
