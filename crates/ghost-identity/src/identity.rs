use std::{
    fmt::Write,
    path::{Path, PathBuf},
};

use ghost_storage::profile;
use ring::{
    digest::{SHA256, digest},
    rand::{SecureRandom, SystemRandom},
    signature::{ED25519, Ed25519KeyPair, KeyPair, UnparsedPublicKey},
};
use zeroize::Zeroizing;

use crate::{Device, Error};

const VERSION: u8 = 1;
const SEED_BYTES: usize = 32;
const HEADER_BYTES: usize = 1 + 2 * SEED_BYTES;
const MAX_NAME_BYTES: usize = 128;

pub struct ProfileStore(PathBuf);

impl ProfileStore {
    pub fn open(directory: &Path) -> Result<Self, Error> {
        profile::initialize(directory)?;
        Ok(Self(directory.to_path_buf()))
    }

    pub fn load(&self) -> Result<Option<Identity>, Error> {
        profile::load(&self.0)?
            .map(|record| Identity::decode(&record))
            .transpose()
    }

    pub fn create(&self, name: &str) -> Result<Identity, Error> {
        if !valid_name(name) {
            return Err(Error::InvalidName);
        }
        let name = name.trim();

        // Preallocate the record. Reallocation could leave seeds in freed memory.
        let mut record = Zeroizing::new(Vec::with_capacity(HEADER_BYTES + name.len()));
        record.resize(HEADER_BYTES, 0);
        record[0] = VERSION;
        SystemRandom::new()
            .fill(&mut record[1..])
            .map_err(|_| Error::KeyGeneration)?;
        record.extend_from_slice(name.as_bytes());

        let identity = Identity::decode(&record)?;
        profile::create(&self.0, &record)?;
        Ok(identity)
    }
}

pub struct Identity {
    name: String,
    key: SigningKey,
    device: Device,
}

impl Identity {
    pub(crate) fn decode(record: &[u8]) -> Result<Self, Error> {
        let (header, name) = record
            .split_at_checked(HEADER_BYTES)
            .ok_or(Error::InvalidProfile)?;
        if header[0] != VERSION || name.len() > MAX_NAME_BYTES {
            return Err(Error::InvalidProfile);
        }
        let name = std::str::from_utf8(name).map_err(|_| Error::InvalidProfile)?;
        if !valid_name(name) {
            return Err(Error::InvalidProfile);
        }

        let key = SigningKey::from_seed(&header[1..1 + SEED_BYTES])?;
        let device = SigningKey::from_seed(&header[1 + SEED_BYTES..])?;
        if key.public_key() == device.public_key() {
            return Err(Error::InvalidProfile);
        }
        Ok(Self {
            name: name.to_owned(),
            key,
            device: Device(device),
        })
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn id(&self) -> String {
        self.key.fingerprint("gh_")
    }

    pub fn device(&self) -> &Device {
        &self.device
    }

    pub fn public_key(&self) -> &[u8] {
        self.key.public_key()
    }

    pub fn sign(&self, message: &[u8]) -> [u8; 64] {
        self.key.sign(message)
    }

    pub fn verify(public_key: &[u8], message: &[u8], signature: &[u8]) -> bool {
        UnparsedPublicKey::new(&ED25519, public_key)
            .verify(message, signature)
            .is_ok()
    }
}

fn valid_name(name: &str) -> bool {
    // Line breaks and bidi controls can spoof terminal output.
    !name.trim().is_empty()
        && name.len() <= MAX_NAME_BYTES
        && !name.chars().any(|character| {
            character.is_control()
                || matches!(character, '\u{2028}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
        })
}

pub(crate) struct SigningKey(Ed25519KeyPair);

impl SigningKey {
    fn from_seed(seed: &[u8]) -> Result<Self, Error> {
        Ed25519KeyPair::from_seed_unchecked(seed)
            .map(Self)
            .map_err(|_| Error::InvalidProfile)
    }

    pub(crate) fn public_key(&self) -> &[u8] {
        self.0.public_key().as_ref()
    }

    pub(crate) fn sign(&self, message: &[u8]) -> [u8; 64] {
        let mut bytes = [0; 64];
        bytes.copy_from_slice(self.0.sign(message).as_ref());
        bytes
    }

    pub(crate) fn fingerprint(&self, prefix: &str) -> String {
        let mut id = String::with_capacity(prefix.len() + 64);
        id.push_str(prefix);
        for byte in digest(&SHA256, self.public_key()).as_ref() {
            write!(&mut id, "{byte:02x}").expect("writing to String cannot fail");
        }
        id
    }
}
