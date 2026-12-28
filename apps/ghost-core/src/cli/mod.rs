use std::{
    env, fs,
    io::{self, BufRead, Read, Write},
    path::Path,
};

use ghost_core::{Identity, Listener, MAX_MESSAGE_BYTES, Result, connect};

const USAGE: &str = "Usage:
  ghost-core init <identity-dir>
  ghost-core listen <identity-dir> <peer-cert.der> <bind-ip:port>
  ghost-core send <identity-dir> <peer-cert.der> <peer-ip:port>";

pub(crate) async fn run() -> Result<()> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    match args.as_slice() {
        [] => println!("{USAGE}"),
        [flag] if flag == "--help" || flag == "-h" => println!("{USAGE}"),
        [command, directory] if command == "init" => init(Path::new(directory))?,
        [command, directory, peer, address] if command == "listen" || command == "send" => {
            let directory = Path::new(directory);
            let address = address.to_str().ok_or("invalid socket address")?.parse()?;
            let own = Identity::from_der(
                fs::read(directory.join("cert.der"))?,
                fs::read(directory.join("identity.key"))?,
            );
            let peer = fs::read(peer)?;

            if command == "listen" {
                let listener = Listener::bind(address, &own, peer).await?;
                eprintln!("Listening on {}", listener.local_addr()?);
                let (session, message) = listener.accept().await?.receive().await?;
                // A peer can hide terminal escape sequences in a message.
                println!("{}", message.escape_debug());
                session.send("received").await?;
            } else {
                eprintln!("Enter one line of text:");
                let mut message = String::new();
                // +2 for CRLF.
                io::stdin()
                    .lock()
                    .take((MAX_MESSAGE_BYTES + 2) as u64)
                    .read_line(&mut message)?;
                if message.ends_with('\n') {
                    message.pop();
                    if message.ends_with('\r') {
                        message.pop();
                    }
                }
                if message.len() > MAX_MESSAGE_BYTES {
                    return Err("message too large".into());
                }
                let session = connect(address, &own, peer).await?.send(&message).await?;
                let (_, reply) = session.receive().await?;
                if reply != "received" {
                    return Err("unexpected peer reply".into());
                }
                eprintln!("Peer acknowledged receipt");
            }
        }
        _ => return Err(USAGE.into()),
    }
    Ok(())
}

fn init(directory: &Path) -> Result<()> {
    let identity = Identity::generate()?;
    let mut builder = fs::DirBuilder::new();
    let mut key = fs::OpenOptions::new();
    key.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
        builder.mode(0o700);
        key.mode(0o600);
    }
    #[cfg(not(unix))]
    let _ = &mut builder;

    // Refuse an existing directory so init can't replace a peer identity.
    builder.create(directory)?;
    key.open(directory.join("identity.key"))?
        .write_all(identity.private_key_der())?;
    fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(directory.join("cert.der"))?
        .write_all(identity.certificate_der())?;
    println!(
        "Public peer certificate: {}",
        directory.join("cert.der").display()
    );
    Ok(())
}
