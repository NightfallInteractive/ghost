#[cfg(any(windows, target_os = "linux"))]
pub mod storage;

mod p2p;

pub use p2p::{Identity, Listener, MAX_MESSAGE_BYTES, Result, Session, connect};
