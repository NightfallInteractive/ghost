use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error("Expected an HTTPS base URL or a local loopback HTTP URL without credentials")]
    InvalidBaseUrl,
    #[error("Could not initialize the hosted API client")]
    ClientInitialization,
    #[error("The hosted API request timed out")]
    Timeout,
    #[error("Could not communicate with the hosted API")]
    Transport,
    #[error("The hosted API returned HTTP {status}")]
    Http { status: u16 },
    #[error("The hosted API response exceeded the size limit")]
    ResponseTooLarge,
    #[error("Invalid response from the hosted API")]
    InvalidResponse,
    #[error("Unsupported hosted API version {found}")]
    UnsupportedVersion { found: u32 },
    #[error("The hosted API is unavailable")]
    Unavailable,
}

impl Error {
    pub(crate) fn transport(error: reqwest::Error) -> Self {
        if error.is_timeout() {
            Self::Timeout
        } else {
            Self::Transport
        }
    }
}
