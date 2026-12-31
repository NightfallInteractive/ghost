#![cfg(any(windows, target_os = "linux"))]

mod device;
mod error;
mod identity;

pub use device::Device;
pub use error::Error;
pub use identity::{Identity, ProfileStore};

#[cfg(test)]
mod tests;
