# Codespaces

Open this repository in GitHub Codespaces and use the preinstalled stable Rust toolchain. The container installs the project’s system build dependencies at creation time; no prebuild is configured.

Verify changes with:

```sh
cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings
```

Codespaces are for development and checks. Do not store release credentials here.
