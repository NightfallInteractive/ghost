# Contributing

Thanks for wanting to help. Ghost is early, so things will move around.

## Before you start

Small fixes can go straight to a pull request. For anything bigger, especially crypto, identity or networking, open an issue first so we can talk it through.

Found a security problem? Don't open an issue. See [SECURITY.md](SECURITY.md).

## Setup

You'll need [Rust](https://rustup.rs). Then run:

    cargo build

Before you push, make sure these pass:

    cargo fmt --all --check
    cargo clippy --workspace --all-targets -- -D warnings
    cargo test --workspace

## Pull requests

Keep each one to a single change, and say what it does and why. Add tests if you're changing how something works.

Don't write your own crypto. Use well-reviewed libraries.

## Comments

Explain why, not what. If the code already says it, skip the comment.

## Using AI

That's fine, but you're responsible for what you submit. Read it, test it and be ready to explain it. Point your agent at [AGENTS.md](AGENTS.md).

## License

By contributing, you agree your work is licensed under [GPL-3.0](LICENSE).
