# Engineering rules for coding agents

- Never implement custom cryptographic primitives.
- Prefer established, reviewed cryptographic protocols and libraries.
- Never introduce silent security downgrades.
- Never log plaintext messages, passwords, private keys or session secrets.
- Never implement plaintext network fallbacks.
- Security-critical operations must fail closed.
- Treat all external network input as untrusted.
- Avoid unsafe Rust unless explicitly reviewed and approved.
- Do not introduce circular dependencies.
- Keep security boundaries explicit.
- Add tests for implemented security-sensitive behavior.
- Document security-related architectural decisions.
- Never claim that Ghost is unhackable, anonymous or production-ready without supporting evidence.
- Do not expand the current task beyond its approved scope.
- Preserve existing user modifications.
