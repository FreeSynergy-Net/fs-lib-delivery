//! A server on this device that answers range reads well and badly, with and without TLS.
//!
//! Pattern: Test Double (Fake) – it stands in for a remote host and records what arrived. Test equipment only.

use std::net::{Ipv4Addr, SocketAddr, TcpListener as Bound};
use std::sync::{Arc, Mutex, PoisonError};

use rustls::pki_types::PrivatePkcs8KeyDer;
use rustls::{ClientConfig, RootCertStore, ServerConfig};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio_rustls::TlsAcceptor;

use crate::reach::tls::provider;
use crate::{HttpReach, RemoteRules, UserAgent};

/// The version every good answer names.
pub(crate) const VERSION: &str = "\"v1\"";

/// The request heads that arrived, in order.
type Seen = Arc<Mutex<Vec<String>>>;

/// Both servers and the client that trusts the one with TLS.
pub(crate) struct Loopback {
    tls_port: u16,
    plain_port: u16,
    seen: Seen,
    trust: ClientConfig,
}

impl Loopback {
    /// Starts both servers on the running tokio runtime.
    ///
    /// # Panics
    /// Without a runtime or a loopback device.
    pub(crate) fn start() -> Self {
        let made = rcgen::generate_simple_self_signed(["127.0.0.1".into(), "localhost".into()])
            .expect("a certificate for the loopback");
        let certificate = made.cert.der().clone();
        let key = PrivatePkcs8KeyDer::from(made.signing_key.serialize_der());
        let provider = provider();
        let server = ServerConfig::builder_with_provider(provider.clone())
            .with_safe_default_protocol_versions()
            .expect("the protocol versions of ring")
            .with_no_client_auth()
            .with_single_cert(vec![certificate.clone()], key.into())
            .expect("the certificate fits its key");
        let mut roots = RootCertStore::empty();
        roots.add(certificate).expect("a root");
        let trust = ClientConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .expect("the protocol versions of ring")
            .with_root_certificates(roots)
            .with_no_client_auth();

        let seen = Seen::default();
        let (plain, plain_port) = listen();
        let (secure, tls_port) = listen();
        let log = seen.clone();
        tokio::spawn(async move {
            while let Ok((stream, _)) = plain.accept().await {
                answer(stream, &log, tls_port, plain_port).await;
            }
        });
        let log = seen.clone();
        let acceptor = TlsAcceptor::from(Arc::new(server));
        tokio::spawn(async move {
            while let Ok((stream, _)) = secure.accept().await {
                if let Ok(stream) = acceptor.accept(stream).await {
                    answer(stream, &log, tls_port, plain_port).await;
                }
            }
        });
        Self {
            tls_port,
            plain_port,
            seen,
            trust,
        }
    }

    /// A client that trusts this server, under the shipped rules.
    pub(crate) fn reach(&self) -> HttpReach {
        let rules = RemoteRules::default();
        let agent = UserAgent::parse("FreeSynergy-kit/1", &rules).expect("an agent");
        HttpReach::with_tls(&rules, &agent, self.trust.clone()).expect("a client")
    }

    pub(crate) fn https(&self, path: &str) -> String {
        format!("https://127.0.0.1:{}{path}", self.tls_port)
    }

    pub(crate) fn http(&self, path: &str) -> String {
        format!("http://127.0.0.1:{}{path}", self.plain_port)
    }

    /// What arrived since the last call.
    pub(crate) fn take(&self) -> Vec<String> {
        std::mem::take(&mut self.seen.lock().unwrap_or_else(PoisonError::into_inner))
    }
}

fn listen() -> (TcpListener, u16) {
    let bound = Bound::bind(SocketAddr::from((Ipv4Addr::LOCALHOST, 0))).expect("a loopback port");
    bound.set_nonblocking(true).expect("a non-blocking socket");
    let port = bound.local_addr().expect("its address").port();
    let listener = TcpListener::from_std(bound).expect("a tokio runtime");
    (listener, port)
}

/// One request, one answer, by the path.
async fn answer<S: AsyncRead + AsyncWrite + Unpin>(
    mut stream: S,
    seen: &Seen,
    tls_port: u16,
    plain_port: u16,
) {
    let mut head = Vec::new();
    let mut buffer = [0_u8; 1024];
    while !head.windows(4).any(|w| w == b"\r\n\r\n") {
        match stream.read(&mut buffer).await {
            Ok(n) if n > 0 => head.extend_from_slice(&buffer[..n]),
            _ => return,
        }
    }
    let head = String::from_utf8_lossy(&head).into_owned();
    let target = head.split(' ').nth(1).unwrap_or("/");
    let path = target.split('?').next().unwrap_or("/");
    let asked = asked(&head);
    let moved = |to: String| ("302 Found", format!("Location: {to}\r\n"), 0);
    let (status, extra, length) = match path {
        "/exact" => ("206 Partial Content", format!("ETag: {VERSION}\r\n"), asked),
        "/padded" => ("206 Partial Content", String::new(), asked + 1),
        "/gone" => ("416 Range Not Satisfiable", String::new(), 0),
        "/whole" => ("200 OK", String::new(), asked),
        "/moved" => moved("/exact".into()),
        "/away" => moved(format!("https://localhost:{tls_port}/exact")),
        "/plain" => moved(format!("http://127.0.0.1:{plain_port}/exact")),
        _ => ("404 Not Found", String::new(), 0),
    };
    seen.lock()
        .unwrap_or_else(PoisonError::into_inner)
        .push(head);
    let mut reply = format!(
        "HTTP/1.1 {status}\r\n{extra}Content-Length: {length}\r\nConnection: close\r\n\r\n"
    )
    .into_bytes();
    reply.resize(reply.len() + length, b'x');
    let _ = stream.write_all(&reply).await;
    let _ = stream.shutdown().await;
}

/// How many bytes `Range: bytes=a-b` asks for.
fn asked(head: &str) -> usize {
    head.lines()
        .filter_map(|l| {
            l.to_ascii_lowercase()
                .strip_prefix("range: bytes=")
                .map(str::to_owned)
        })
        .find_map(|r| {
            let (from, to) = r.trim().split_once('-')?;
            let (from, to) = (from.parse::<usize>().ok()?, to.parse::<usize>().ok()?);
            Some(to.checked_sub(from)? + 1)
        })
        .unwrap_or(0)
}
