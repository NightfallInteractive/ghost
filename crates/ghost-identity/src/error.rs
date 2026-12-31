use std::{fmt, io};

#[derive(Debug)]
pub enum Error {
    InvalidName,
    InvalidProfile,
    KeyGeneration,
    Storage(io::Error),
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidName => {
                formatter.write_str("display name must be 1–128 bytes without control characters")
            }
            Self::InvalidProfile => formatter.write_str("invalid or unsupported profile record"),
            Self::KeyGeneration => formatter.write_str("could not generate profile keys"),
            Self::Storage(error) if error.kind() == io::ErrorKind::AlreadyExists => {
                formatter.write_str("a Ghost profile already exists")
            }
            Self::Storage(error) => write!(formatter, "profile storage: {error}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Storage(error) => Some(error),
            _ => None,
        }
    }
}

impl From<io::Error> for Error {
    fn from(error: io::Error) -> Self {
        Self::Storage(error)
    }
}
