use std::{fs, io::Write, path::Path};

use windows_dpapi::{Scope, decrypt_data, encrypt_data};

use ghost_network::{Identity, Result};

const PROTECTED_KEY: &str = "identity.dpapi";

pub(super) fn save(directory: &Path, identity: &Identity) -> Result<()> {
    let encrypted = encrypt_data(identity.private_key_der(), Scope::User, None)?;
    fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(directory.join(PROTECTED_KEY))?
        .write_all(&encrypted)?;
    Ok(())
}

pub(super) fn load(directory: &Path, _certificate: &[u8]) -> Result<Vec<u8>> {
    let encrypted = fs::read(directory.join(PROTECTED_KEY))?;
    Ok(decrypt_data(&encrypted, Scope::User, None)?)
}
