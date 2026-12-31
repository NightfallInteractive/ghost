use std::{fmt::Write, path::Path};

use keyring::Entry;
use ring::digest::{SHA256, digest};

use ghost_network::{Identity, Result};

fn entry(certificate: &[u8]) -> keyring::Result<Entry> {
    // Moving the certificate within the same account must keep the key lookup working.
    let mut id = String::with_capacity(64);
    for byte in digest(&SHA256, certificate).as_ref() {
        write!(&mut id, "{byte:02x}").expect("writing to a String cannot fail");
    }
    Entry::new("ghost-core.identity", &id)
}

pub(super) fn save(_directory: &Path, identity: &Identity) -> Result<()> {
    entry(identity.certificate_der())?.set_secret(identity.private_key_der())?;
    Ok(())
}

pub(super) fn load(_directory: &Path, certificate: &[u8]) -> Result<Vec<u8>> {
    Ok(entry(certificate)?.get_secret()?)
}
