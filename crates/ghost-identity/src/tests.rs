use crate::Identity;

fn test_record() -> Vec<u8> {
    let mut record = vec![1; 65];
    record[33..].fill(2);
    record.extend_from_slice(b"Test profile");
    record
}

#[test]
fn separates_signing_keys_and_rejects_bad_signatures() {
    let identity = Identity::decode(&test_record()).unwrap();
    let device = identity.device();
    let message = b"test message";
    let signature = identity.sign(message);
    assert_ne!(identity.public_key(), device.public_key());
    assert!(Identity::verify(identity.public_key(), message, &signature));
    assert!(!Identity::verify(device.public_key(), message, &signature));
    assert!(!Identity::verify(
        identity.public_key(),
        b"altered",
        &signature
    ));
    assert!(!Identity::verify(
        identity.public_key(),
        message,
        &signature[..63]
    ));
    assert!(Identity::verify(
        device.public_key(),
        message,
        &device.sign(message)
    ));
}

#[test]
fn rejects_malformed_profiles() {
    let mut record = test_record();
    assert!(Identity::decode(&record[..64]).is_err());
    record[0] = 2;
    assert!(Identity::decode(&record).is_err());
    record[0] = 1;
    record[33..65].fill(1);
    assert!(Identity::decode(&record).is_err());
    record[33..65].fill(2);
    record[65] = 0x1b;
    assert!(Identity::decode(&record).is_err());
}

#[cfg(windows)]
#[test]
fn restores_the_same_profile_and_device_and_refuses_replacement() {
    use crate::ProfileStore;

    let directory = tempfile::tempdir().unwrap();
    let store = ProfileStore::open(directory.path()).unwrap();
    assert!(store.load().unwrap().is_none());
    assert!(store.create("bad\n").is_err());
    assert!(store.load().unwrap().is_none());
    let original = store.create("Wyatt").unwrap();
    assert!(store.create("Replacement").is_err());
    let restored = ProfileStore::open(directory.path())
        .unwrap()
        .load()
        .unwrap()
        .unwrap();
    assert_eq!(restored.name(), "Wyatt");
    assert_eq!(restored.id(), original.id());
    assert_eq!(restored.device().id(), original.device().id());
    assert!(Identity::verify(
        restored.public_key(),
        b"test",
        &original.sign(b"test")
    ));
}

#[cfg(windows)]
#[test]
fn rejects_plaintext_instead_of_replacing_an_unreadable_profile() {
    use std::fs;

    use crate::ProfileStore;

    let directory = tempfile::tempdir().unwrap();
    let store = ProfileStore::open(directory.path()).unwrap();
    store.create("Wyatt").unwrap();
    let path = directory.path().join("profile.v1");
    fs::write(&path, test_record()).unwrap();
    assert!(store.load().is_err());
    assert!(store.create("Replacement").is_err());
    assert_eq!(fs::read(path).unwrap(), test_record());
}
