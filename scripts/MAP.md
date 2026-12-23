Build, icon import, packaging, and release automation scripts.
Owns shell and Python scripts run locally and in CI.
Does not own Rust application or website source code.

- `apt_repository.sh` - builds a signed flat apt repository from `.deb` packages
- `build_deb.sh` - packages the compiled binary into a `.deb` archive
- `build_site.sh` - builds all four language pages of the website via Trunk
- `import_icons.py` - imports and checks Material Symbols and Simple Icons SVGs from `icons.toml`
- `previous_releases.sh` - downloads assets from earlier GitHub releases to preserve package repos
