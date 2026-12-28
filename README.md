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

## Contributing

Help is welcome. Start with [CONTRIBUTING.md](CONTRIBUTING.md). If you're using an AI agent, point it at [AGENTS.md](AGENTS.md) too.

## Security

Found a vulnerability? Please don't open a public issue. See [SECURITY.md](SECURITY.md) for how to report it privately.
