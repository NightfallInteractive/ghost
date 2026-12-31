#![cfg(target_os = "linux")]

use std::{env, fs, io};

use ghost_identity::{Error, ProfileStore};

#[test]
#[ignore = "requires the disposable Secret Service started by scripts/test-linux-profile.sh"]
fn persists_identity_and_rejects_replacement_when_credential_is_missing() {
    let session = env::var("GHOST_PROFILE_TEST_SESSION")
        .expect("run scripts/test-linux-profile.sh to start an isolated Secret Service");
    let address = env::var("DBUS_SESSION_BUS_ADDRESS").expect("missing test session bus");
    let socket = format!("unix:path={session}/bus");
    let endpoint = address
        .split_once(",guid=")
        .map_or(address.as_str(), |(path, _)| path);
    assert_eq!(endpoint, socket, "expected the disposable test bus");
    assert!(!address.contains(';'), "expected a single test bus address");

    let directory = tempfile::tempdir_in(session).unwrap();
    let store = ProfileStore::open(directory.path()).unwrap();
    assert!(store.load().unwrap().is_none());
    let created = store.create("Linux test profile").unwrap();
    let ghost_id = created.id();
    let device_id = created.device().id();
    drop(created);
    drop(store);

    let store = ProfileStore::open(directory.path()).unwrap();
    assert_existing_profile(store.create("Replacement"));
    let restored = store.load().unwrap().unwrap();
    assert_eq!(restored.name(), "Linux test profile");
    assert_eq!(restored.id(), ghost_id);
    assert_eq!(restored.device().id(), device_id);

    let path = directory.path().join("profile.v1");
    let reference = fs::read_to_string(&path).unwrap();
    let credential = keyring::Entry::new("ghost-core.profile.v1", &reference).unwrap();
    credential.delete_credential().unwrap();

    assert!(matches!(store.load(), Err(Error::Storage(_))));
    assert_existing_profile(store.create("Replacement"));
    assert_eq!(fs::read(&path).unwrap(), reference.as_bytes());
    assert!(matches!(store.load(), Err(Error::Storage(_))));
}

fn assert_existing_profile(result: Result<ghost_identity::Identity, Error>) {
    assert!(
        matches!(result, Err(Error::Storage(error)) if error.kind() == io::ErrorKind::AlreadyExists)
    );
}
