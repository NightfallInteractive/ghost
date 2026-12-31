use std::{env, path::PathBuf};

use ghost_core::{
    Result,
    identity::{Device, Identity, ProfileStore},
};

fn open_store() -> Result<ProfileStore> {
    #[cfg(windows)]
    let directory =
        absolute_env("LOCALAPPDATA").ok_or("LOCALAPPDATA must point to an absolute path")?;

    #[cfg(target_os = "linux")]
    let directory = absolute_env("XDG_DATA_HOME")
        .or_else(|| absolute_env("HOME").map(|home| home.join(".local/share")))
        .ok_or("XDG_DATA_HOME or HOME must point to an absolute path")?;

    Ok(ProfileStore::open(&directory.join("ghost-core"))?)
}

fn absolute_env(name: &str) -> Option<PathBuf> {
    // The active profile must not change with the working directory.
    env::var_os(name)
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
}

fn load_identity() -> Result<Identity> {
    open_store()?.load()?.ok_or_else(|| {
        "Ghost is awaiting onboarding. Run ghost-core identity create --name <display-name>.".into()
    })
}

pub(super) fn create(name: &str) -> Result<()> {
    let identity = open_store()?.create(name)?;
    print_identity(&identity);
    Ok(())
}

pub(super) fn show_identity() -> Result<()> {
    print_identity(&load_identity()?);
    Ok(())
}

pub(super) fn show_device() -> Result<()> {
    print_device(load_identity()?.device());
    Ok(())
}

pub(super) fn status() -> Result<()> {
    let identity = open_store()?.load()?;
    let storage = if identity.is_some() {
        "Ready"
    } else {
        "Directory ready"
    };
    println!("Ghost Core v{}", env!("CARGO_PKG_VERSION"));
    println!();
    if let Some(identity) = identity {
        print_identity(&identity);
        println!();
        print_device(identity.device());
    } else {
        println!("Identity");
        println!("  Status:       Awaiting onboarding");
    }
    println!();
    println!("Core");
    println!("  Storage:      {storage}");
    println!("  Network:      Stopped");
    Ok(())
}

fn print_identity(identity: &Identity) {
    println!("Identity");
    println!("  Display name: {}", identity.name());
    println!("  Ghost ID:     {}", identity.id());
    println!("  Status:       Initialized");
}

fn print_device(device: &Device) {
    println!("Device");
    println!("  Name:         {}", device.name());
    println!("  Device ID:    {}", device.id());
}
