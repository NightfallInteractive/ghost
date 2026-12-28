# Ghost

Ghost is a set of open source, peer-to-peer privacy and security tools, written in Rust.

**It's early.** Most of what's described here is still being built, and none of it has been audited. Please don't use it for anything sensitive yet.

## What's planned

| App             | What it does                                                | Status      |
| --------------- | ----------------------------------------------------------- | ----------- |
| ghost-core      | The shared foundation: identity, nodes, peers               | In progress |
| ghost-messenger | End-to-end encrypted P2P chat, with post-quantum encryption | Planned     |
| ghost-auth      | Authenticator for login codes                               | Planned     |
| ghost-pass      | Stores your passwords                                       | Planned     |
| ghost-go        | A Tor-style browser for `.ghost` sites                      | Planned     |

And tons more! come back frequently for updates and releases.

## Building

You'll need [Rust](https://rustup.rs) 1.85 or newer.

    cargo build
    cargo run -p ghost-core

## Try the peer-to-peer MVP

Create two identities in new directories, then run the listener and sender in
separate terminals from the repository root.

```sh
cargo run -p ghost-core -- init alice
cargo run -p ghost-core -- init bob
cargo run -p ghost-core -- listen alice bob/cert.der 127.0.0.1:7000
```

In the other terminal:

```sh
cargo run -p ghost-core -- send bob alice/cert.der 127.0.0.1:7000
```

Type one line. Alice displays the message and Bob gets an acknowledgement.
For a LAN test, use a reachable listener address and exchange only the public
`cert.der` files through a trusted channel.

### Identity storage on Windows and Linux

Use a directory in your user profile. On Windows, Ghost writes the public
certificate and a user-scoped DPAPI blob called `identity.dpapi`. On Linux,
Ghost writes the public certificate and stores the private key in your login
session's Secret Service keyring. Linux requires a configured Secret Service
provider. If the credential is unavailable, Ghost stops with an error.
OS storage protects keys at rest and depends on the security of the account
and its unlocked session.

Moving the public certificate alone cannot restore a key.
An OS-protected identity is local storage. P2P backup and recovery are still
planned.

## Contributing

Help is welcome. Start with [CONTRIBUTING.md](CONTRIBUTING.md). If you're using an AI agent, point it at [AGENTS.md](AGENTS.md) too.

## Security

Found a vulnerability? Please don't open a public issue. See [SECURITY.md](SECURITY.md) for how to report it privately.
