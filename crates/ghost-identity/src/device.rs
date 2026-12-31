use crate::identity::SigningKey;

pub struct Device(pub(crate) SigningKey);

impl Device {
    pub fn name(&self) -> &'static str {
        "Desktop"
    }

    pub fn id(&self) -> String {
        self.0.fingerprint("gd_")
    }

    pub fn public_key(&self) -> &[u8] {
        self.0.public_key()
    }

    pub fn sign(&self, message: &[u8]) -> [u8; 64] {
        self.0.sign(message)
    }
}
