Integration and end-to-end tests for Sklad.
Owns fixture-driven catalogue tests, kittest window tests, localisation checks, and repository hygiene tests.
Does not own unit tests colocated inside `src/`.

- `debian_catalogue.rs` - verifies dpkg catalogue scanning and apt removal planning
- `loose_files.rs` - verifies discovery of loose programs, `/opt` folders, and user launchers
- `no_package_system.rs` - verifies catalogue assembly when no distribution package manager is detected
- `one_catalogue.rs` - verifies all UI strings come from `src/i18n` with no untranslated leaks
- `readme_pictures.rs` - ignored test generating README screenshots from a synthetic catalogue
- `real_system.rs` - ignored read-only checks against the live host system
- `repository.rs` - verifies repository hygiene with no machine-local paths or stray secrets
- `window.rs` - drives the full eframe UI through pointer interactions with a fake backend
