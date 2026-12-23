Scanners for programming language package managers and environments.
Owns discovery for npm, pnpm, pip, pipx, uv, rustup, pyenv, conda, mamba, and virtualenvwrapper.
Does not own distribution package databases or container runtimes.

- `environments.rs` - discovers Python environments across pyenv, conda, mamba, uv, and virtualenvwrapper
- `mod.rs` - coordinates language scans and collects owned paths and items
- `node.rs` - parses `package.json` and builds items for npm and pnpm global packages
- `python.rs` - parses Python package metadata for pip, pipx, and uv installations
- `rust.rs` - reads rustup settings and manifests for installed Rust toolchains
