use super::*;

#[test]
fn load_rejects_an_unprotected_key() {
    let directory = tempfile::tempdir().unwrap();
    let identity = Identity::generate().unwrap();
    fs::write(
        directory.path().join(CERTIFICATE),
        identity.certificate_der(),
    )
    .unwrap();
    fs::write(
        directory.path().join("identity.key"),
        identity.private_key_der(),
    )
    .unwrap();

    assert!(load(directory.path()).is_err());
}

#[cfg(windows)]
#[test]
fn windows_loads_protected_keys_and_rejects_corruption() {
    let temp = tempfile::tempdir().unwrap();
    let directory = temp.path().join("protected");
    init(&directory).unwrap();
    let loaded = load(&directory).unwrap();
    assert_eq!(
        loaded.certificate_der(),
        fs::read(directory.join(CERTIFICATE)).unwrap()
    );
    assert!(!directory.join("identity.key").exists());

    fs::write(directory.join("identity.dpapi"), "corrupt").unwrap();
    assert!(load(&directory).is_err());
}
