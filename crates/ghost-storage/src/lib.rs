#![cfg(any(windows, target_os = "linux"))]

use std::{fs, io::Write, path::Path};

use ghost_network::{Identity, Result};

#[cfg(windows)]
#[path = "windows.rs"]
mod platform;

#[cfg(target_os = "linux")]
#[path = "linux.rs"]
mod platform;

const CERTIFICATE: &str = "cert.der";

/// Create an identity in a new directory and protect its key using the OS store.
pub fn init(directory: &Path) -> Result<()> {
    save(directory, &Identity::generate()?)
}

/// Load an identity from protected storage.
pub fn load(directory: &Path) -> Result<Identity> {
    let certificate = fs::read(directory.join(CERTIFICATE))?;
    let key = platform::load(directory, &certificate)?;
    let identity = Identity::from_der(certificate, key);
    identity.check_key_pair()?;
    Ok(identity)
}

fn save(directory: &Path, identity: &Identity) -> Result<()> {
    identity.check_key_pair()?;
    let builder = fs::DirBuilder::new();
    #[cfg(unix)]
    let builder = {
        use std::os::unix::fs::DirBuilderExt;
        let mut builder = builder;
        builder.mode(0o700);
        builder
    };
    builder.create(directory)?;

    // If the certificate write fails, there's no private key to clean up.
    fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(directory.join(CERTIFICATE))?
        .write_all(identity.certificate_der())?;
    platform::save(directory, identity)
}

#[cfg(test)]
mod tests;
