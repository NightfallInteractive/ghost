use std::{
    fs::{self, File},
    io::{self, Read, Write},
    path::Path,
};

use tempfile::NamedTempFile;
use zeroize::Zeroizing;

const FILE_NAME: &str = "profile.v1";
const MAX_FILE_BYTES: u64 = 16 * 1024;

pub fn initialize(directory: &Path) -> io::Result<()> {
    let mut builder = fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(target_os = "linux")]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    builder.create(directory)
}

/// Returns `None` for a missing profile and an error for an unreadable one.
pub fn load(directory: &Path) -> io::Result<Option<Zeroizing<Vec<u8>>>> {
    let path = directory.join(FILE_NAME);
    let metadata = match path.symlink_metadata() {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    };
    if !metadata.is_file() {
        return Err(io::Error::other("profile storage is not a regular file"));
    }
    let mut stored = Vec::new();
    // Read one extra byte to detect oversized records.
    File::open(path)?
        .take(MAX_FILE_BYTES + 1)
        .read_to_end(&mut stored)?;
    if stored.len() as u64 > MAX_FILE_BYTES {
        return Err(io::Error::other("profile storage exceeds the size limit"));
    }
    unprotect(&stored).map(Some)
}

/// Creates a profile and returns `AlreadyExists` if one is already present.
pub fn create(directory: &Path, secret: &[u8]) -> io::Result<()> {
    let path = directory.join(FILE_NAME);
    match path.symlink_metadata() {
        Ok(_) => {
            return Err(io::Error::new(
                io::ErrorKind::AlreadyExists,
                "profile already exists",
            ));
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(error),
    }
    let mut temporary = NamedTempFile::new_in(directory)?;
    let stored = protect(secret)?;
    let published = (|| {
        temporary.write_all(&stored)?;
        temporary.as_file().sync_all()?;
        // The existence check can race with another creator.
        temporary
            .persist_noclobber(path)
            .map_err(|error| error.error)?;
        Ok(())
    })();

    // Clean up only this attempt's Secret Service entry. Another creator may have won.
    #[cfg(target_os = "linux")]
    if published.is_err() {
        if let Ok(credential) = entry(&stored) {
            let _ = credential.delete_credential();
        }
    }
    published
}

fn unavailable() -> io::Error {
    io::Error::other("OS-protected profile storage is unavailable or invalid")
}

#[cfg(windows)]
fn protect(secret: &[u8]) -> io::Result<Vec<u8>> {
    use windows_dpapi::{Scope, encrypt_data};
    encrypt_data(secret, Scope::User, None).map_err(|_| unavailable())
}

#[cfg(windows)]
fn unprotect(stored: &[u8]) -> io::Result<Zeroizing<Vec<u8>>> {
    use windows_dpapi::{Scope, decrypt_data};
    decrypt_data(stored, Scope::User, None)
        .map(Zeroizing::new)
        .map_err(|_| unavailable())
}

#[cfg(target_os = "linux")]
fn entry(reference: &[u8]) -> io::Result<keyring::Entry> {
    if reference.len() != 64
        || !reference
            .iter()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
    {
        return Err(unavailable());
    }
    let account = std::str::from_utf8(reference).map_err(|_| unavailable())?;
    keyring::Entry::new("ghost-core.profile.v1", account).map_err(|_| unavailable())
}

#[cfg(target_os = "linux")]
fn protect(secret: &[u8]) -> io::Result<Vec<u8>> {
    use std::fmt::Write;

    use ring::rand::{SecureRandom, SystemRandom};
    let mut id = [0u8; 32];
    SystemRandom::new()
        .fill(&mut id)
        .map_err(|_| unavailable())?;
    let mut reference = String::with_capacity(64);
    for byte in id {
        write!(&mut reference, "{byte:02x}").expect("writing to String cannot fail");
    }
    entry(reference.as_bytes())?
        .set_secret(secret)
        .map_err(|_| unavailable())?;
    Ok(reference.into_bytes())
}

#[cfg(target_os = "linux")]
fn unprotect(stored: &[u8]) -> io::Result<Zeroizing<Vec<u8>>> {
    entry(stored)?
        .get_secret()
        .map(Zeroizing::new)
        .map_err(|_| unavailable())
}
