Sklad desktop application for Linux package cataloguing and safe removal.
Owns the Rust application crate, integration tests, website workspace, and release scripts.
Does not own generated build output, design system tokens, or package repository archives.

- `src/` - desktop application library and binary crate
- `tests/` - end-to-end, catalogue, UI window, and repository integration tests
- `site/src/` - Leptos WASM website built with Operator UI web components
- `scripts/` - icon import, packaging, site build, and release helper scripts
