# Ghost

Ghost is an open-source set of decentralized privacy apps, written in Rust. The
apps are distributed separately and share a common foundation called Ghost Core.

**It's early.** Most of what's described here is still being built, and none of
it has been audited. Please don't use it for anything sensitive yet.

## Where things stand

| Project         | What it does                                 | Status      |
| --------------- | -------------------------------------------- | ----------- |
| Ghost Core      | Shared libraries and a peer-to-peer demo CLI | In progress |
| Ghost Messenger | Private messaging                            | Planned     |
| Ghost Vault     | Storage for sensitive data                   | Planned     |
| Ghost Auth      | Login codes                                  | Planned     |
| Ghost Transfer  | Peer-to-peer file transfer                   | Planned     |

## Building

You'll need [Rust](https://rustup.rs) 1.85 or newer.

```sh
cargo build
cargo run -p ghost-core-cli
```

## Try the peer-to-peer demo

From the repository root, create two identities in new directories:

```sh
cargo run -p ghost-core-cli -- init alice
cargo run -p ghost-core-cli -- init bob
```

Start Alice listening:

```sh
cargo run -p ghost-core-cli -- listen alice bob/cert.der 127.0.0.1:7000
```

Then, in a second terminal, connect as Bob:

```sh
cargo run -p ghost-core-cli -- send bob alice/cert.der 127.0.0.1:7000
```

Type a line. It shows up on Alice's side, and Bob gets an acknowledgement.

To try it over a LAN, have Alice listen on an address Bob can reach. Exchange
only the `cert.der` files, which are public, over a channel you trust.

## Where identities are stored

Create identities in a directory inside your user profile.

- **Windows:** Ghost writes the public certificate and `identity.dpapi`, a DPAPI
  blob tied to your user account.
- **Linux:** Ghost writes the public certificate and puts the private key in your
  login session's Secret Service keyring. You'll need a Secret Service provider
  set up.

If Ghost can't get the credential, it stops with an error.

The operating system protects your key while it's stored, but only as well as
your account and unlocked session are protected. The identity is stored locally,
and the public certificate alone can't restore the key. Peer-to-peer backup and
recovery are planned but not built yet.

## Contributing

Help is welcome. Start with [CONTRIBUTING.md](CONTRIBUTING.md). If you're using
an AI agent, point it at [AGENTS.md](AGENTS.md) too.

## Security

Found a vulnerability? Please don't open a public issue.
[SECURITY.md](SECURITY.md) explains how to report it privately.
