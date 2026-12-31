use std::{io, net::SocketAddr, sync::Arc, time::Duration};

use rustls::{
    ClientConfig, RootCertStore, ServerConfig,
    pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer, ServerName},
    server::WebPkiClientVerifier,
};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
    time::timeout,
};
use tokio_rustls::{TlsAcceptor, TlsConnector, TlsStream};

pub const MAX_MESSAGE_BYTES: usize = 16 * 1024;
const DEADLINE: Duration = Duration::from_secs(10);
// TLS needs a name for verification. The certificate pin identifies the peer.
const NAME: &str = "peer.ghost.invalid";
const PROTOCOL: &[u8] = b"ghost-message/1";

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;

pub struct Identity {
    certificate: CertificateDer<'static>,
    key: PrivateKeyDer<'static>,
}

impl Identity {
    pub fn generate() -> Result<Self> {
        let identity = rcgen::generate_simple_self_signed(vec![NAME.into()])?;
        Ok(Self::from_der(
            identity.cert.der().to_vec(),
            identity.key_pair.serialize_der(),
        ))
    }

    pub fn from_der(certificate: Vec<u8>, key: Vec<u8>) -> Self {
        Self {
            certificate: certificate.into(),
            key: PrivatePkcs8KeyDer::from(key).into(),
        }
    }

    /// Validate that the private key matches the certificate before using protected storage.
    #[cfg(any(windows, target_os = "linux"))]
    #[doc(hidden)]
    pub fn check_key_pair(&self) -> Result<()> {
        rustls::sign::CertifiedKey::from_der(
            vec![self.certificate.clone()],
            self.key.clone_key(),
            &provider(),
        )?
        .keys_match()?;
        Ok(())
    }

    pub fn certificate_der(&self) -> &[u8] {
        self.certificate.as_ref()
    }

    pub fn private_key_der(&self) -> &[u8] {
        self.key.secret_der()
    }
}

/// Authenticates the peer against the exact certificate supplied in `peer`.
pub async fn connect(address: SocketAddr, identity: &Identity, peer: Vec<u8>) -> Result<Session> {
    let peer = CertificateDer::from(peer);
    let mut config = ClientConfig::builder_with_provider(provider())
        .with_protocol_versions(&[&rustls::version::TLS13])?
        .with_root_certificates(roots(&peer)?)
        .with_client_auth_cert(vec![identity.certificate.clone()], identity.key.clone_key())?;
    config.alpn_protocols = vec![PROTOCOL.to_vec()];
    config.resumption = rustls::client::Resumption::disabled();

    let stream = timeout(DEADLINE, async {
        let tcp = TcpStream::connect(address).await?;
        TlsConnector::from(Arc::new(config))
            .connect(
                ServerName::try_from(NAME).expect("valid static DNS name"),
                tcp,
            )
            .await
    })
    .await??;
    Session::authenticated(stream.into(), &peer)
}

pub struct Listener {
    tcp: TcpListener,
    acceptor: TlsAcceptor,
    peer: CertificateDer<'static>,
}

impl Listener {
    pub async fn bind(address: SocketAddr, identity: &Identity, peer: Vec<u8>) -> Result<Self> {
        let peer = CertificateDer::from(peer);
        let provider = provider();
        let verifier = WebPkiClientVerifier::builder_with_provider(
            Arc::new(roots(&peer)?),
            Arc::clone(&provider),
        )
        .build()?;
        let mut config = ServerConfig::builder_with_provider(provider)
            .with_protocol_versions(&[&rustls::version::TLS13])?
            .with_client_cert_verifier(verifier)
            .with_single_cert(vec![identity.certificate.clone()], identity.key.clone_key())?;
        config.alpn_protocols = vec![PROTOCOL.to_vec()];
        config.send_tls13_tickets = 0;

        Ok(Self {
            tcp: TcpListener::bind(address).await?,
            acceptor: TlsAcceptor::from(Arc::new(config)),
            peer,
        })
    }

    pub fn local_addr(&self) -> io::Result<SocketAddr> {
        self.tcp.local_addr()
    }

    /// The handshake deadline starts after TCP accept.
    pub async fn accept(&self) -> Result<Session> {
        let (tcp, _) = self.tcp.accept().await?;
        let stream = timeout(DEADLINE, self.acceptor.accept(tcp)).await??;
        Session::authenticated(stream.into(), &self.peer)
    }
}

// No post-quantum key exchange with ring.
#[allow(deprecated)]
fn provider() -> Arc<rustls::crypto::CryptoProvider> {
    Arc::new(rustls::crypto::ring::default_provider())
}

fn roots(peer: &CertificateDer<'static>) -> Result<RootCertStore> {
    let mut roots = RootCertStore::empty();
    roots.add(peer.clone())?;
    Ok(roots)
}

pub struct Session(TlsStream<TcpStream>);

impl Session {
    fn authenticated(stream: TlsStream<TcpStream>, peer: &CertificateDer<'_>) -> Result<Self> {
        // Keep the exact leaf check. Chain validation can accept a different leaf.
        let (_, connection) = stream.get_ref();
        if connection
            .peer_certificates()
            .and_then(|chain| chain.first())
            != Some(peer)
            || connection.alpn_protocol() != Some(PROTOCOL)
        {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "unexpected peer or protocol",
            )
            .into());
        }
        Ok(Self(stream))
    }

    /// An I/O error or cancellation closes the session.
    pub async fn send(mut self, message: &str) -> Result<Self> {
        if message.len() > MAX_MESSAGE_BYTES {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "message too large").into());
        }
        timeout(DEADLINE, async {
            self.0.write_u32(message.len() as u32).await?;
            self.0.write_all(message.as_bytes()).await?;
            self.0.flush().await
        })
        .await??;
        Ok(self)
    }

    /// An I/O error or cancellation closes the session.
    pub async fn receive(mut self) -> Result<(Self, String)> {
        let bytes = timeout(DEADLINE, async {
            let length = self.0.read_u32().await? as usize;
            if length > MAX_MESSAGE_BYTES {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "message too large",
                ));
            }
            // Keep the cap before the allocation. The peer controls the length.
            let mut bytes = vec![0; length];
            self.0.read_exact(&mut bytes).await?;
            Ok(bytes)
        })
        .await??;
        let message = String::from_utf8(bytes)
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "message is not UTF-8"))?;
        Ok((self, message))
    }
}

#[cfg(test)]
mod tests;
