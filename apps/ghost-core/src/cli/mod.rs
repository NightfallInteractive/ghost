use std::{
    env, fs,
    io::{self, BufRead, Read},
    path::Path,
};

use ghost_core::{Listener, MAX_MESSAGE_BYTES, Result, connect, storage};

mod profile;

const USAGE: &str = "Usage:
  ghost-core identity create --name <display-name>
  ghost-core identity show
  ghost-core device show
  ghost-core status
  ghost-core init <identity-dir>
  ghost-core listen <identity-dir> <peer-cert.der> <bind-ip:port>
  ghost-core send <identity-dir> <peer-cert.der> <peer-ip:port>";

pub(crate) async fn run() -> Result<()> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    match args.as_slice() {
        [] => profile::status()?,
        [flag] if flag == "--help" || flag == "-h" => println!("{USAGE}"),
        [command] if command == "status" => profile::status()?,
        [command, action] if command == "identity" && action == "show" => profile::show_identity()?,
        [command, action] if command == "device" && action == "show" => profile::show_device()?,
        [command, action, flag, name]
            if command == "identity" && action == "create" && flag == "--name" =>
        {
            profile::create(name.to_str().ok_or("display name must be UTF-8")?)?;
        }
        [command, directory] if command == "init" => {
            storage::init(Path::new(directory))?;
            print_certificate(Path::new(directory));
        }
        [command, directory, peer, address] if command == "listen" || command == "send" => {
            let directory = Path::new(directory);
            let address = address.to_str().ok_or("invalid socket address")?.parse()?;
            let own = storage::load(directory)?;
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

fn print_certificate(directory: &Path) {
    println!(
        "Public peer certificate: {}",
        directory.join("cert.der").display()
    );
}
