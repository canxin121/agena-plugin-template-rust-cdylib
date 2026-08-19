# Agena cdylib Plugin Template

Production-ready Agena cdylib plugin repository template and release fixture.

## Develop

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
agena-plugin validate .
```

`agena-plugin.toml` is the release source of truth. Its `version = "cargo"`
reads the version from `Cargo.toml`, so release metadata cannot drift from the
compiled plugin.

The generated repository pins the Agena SDK and reusable workflows to one
verified Agena revision and commits `Cargo.lock`. When updating the Agena
baseline, update the SDK `rev`, both workflow `uses`/`agena_ref` values, and
regenerate `Cargo.lock` together.

## Release

Push a tag matching the Cargo version, such as `v0.1.0`. The generated GitHub
workflow calls Agena's reusable release workflow, builds every supported target,
packages immutable assets, verifies every SHA-256 digest, and publishes
`agena-plugin-release.json` beside the archives.

Install the latest release directly from GitHub:

```bash
agena plugin install canxin121/agena-plugin-template-rust-cdylib
```

Or submit the release manifest to an Agena marketplace repository so users can
install it by plugin id.
