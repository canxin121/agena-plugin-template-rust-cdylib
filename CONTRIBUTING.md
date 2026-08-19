# Contributing

1. Create a focused branch.
2. Run `cargo fmt --all -- --check`.
3. Run `cargo clippy --all-targets --all-features -- -D warnings`.
4. Run `cargo test --all-features` and `agena-plugin validate .`.
5. Keep settings, operations, tools, permissions, and services in the typed Agena SDK contracts.
