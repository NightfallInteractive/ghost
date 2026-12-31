#[cfg(any(windows, target_os = "linux"))]
pub use ghost_identity as identity;
pub use ghost_network::{Identity, Listener, MAX_MESSAGE_BYTES, Result, Session, connect};
#[cfg(any(windows, target_os = "linux"))]
pub use ghost_storage as storage;
