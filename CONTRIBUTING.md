# Contributing to CapsLockLayout

Thank you for your interest in CapsLockLayout! This document provides guidelines for contributing.

## Getting Started

1. Fork the repository
2. Clone your fork: `git clone https://github.com/<username>/CapsLockLayout.git`
3. Create a feature branch: `git checkout -b feature/my-feature`

## Development

- **Target:** Windows only (`#![cfg(windows)]`)
- **Toolchain:** Rust stable
- **Build:** `cargo build --release`
- **Check:** `cargo check`

## Coding Standards

- Follow `rustfmt` defaults
- No unnecessary dependencies — this project targets minimalism
- Add comments only when the *why* isn't obvious from the code
- Keep the binary small and focused

## Commit Messages

- Use the project's existing style (concise, imperative mood)
- One line subject, body only if needed
- Match the tone of recent commits

## Pull Requests

- Keep PRs focused on a single concern
- Include a brief description of what changed and why
- Update README if you change user-visible behavior

## License

By contributing, you agree that your contributions will be licensed under the MIT License.
