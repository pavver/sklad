System scanners that build and refresh the installed item catalogue.
Owns readers for distribution package databases, Flatpak, Steam, Docker, launchers, and manual files.
Does not own removal execution or user interface rendering.

- `langs/` - scanners for Node.js, Python, and Rust language packages and environments
- `appstream.rs` - parses AppStream metainfo XML for descriptions, licences, and links
- `catalog.rs` - `Catalog` container and in-place update reconciliation across scans
- `desktop.rs` - parses `.desktop` launcher files and maps categories to sections
- `docker.rs` - reads Docker containers, images, and volumes from `docker system df -v`
- `dpkg.rs` - reads Debian/Ubuntu dpkg status, extended states, priorities, and file lists
- `flatpak.rs` - parses Flatpak application and runtime listings
- `loose.rs` - discovers hand-installed files, directories, launchers, and Cargo crates
- `manual.rs` - builds catalogue items for manually installed programs outside package managers
- `mod.rs` - orchestrates the background scan across all sources into a `Catalog`
- `package.rs` - shared package representation, file classification, and dependency nodes
- `pacman.rs` - reads the local Arch Linux pacman database and repository listings
- `sources.rs` - converts distribution, Flatpak, Steam, and Cargo records into catalogue items
- `steam.rs` - discovers Steam libraries and parses game manifests
- `system.rs` - detects the host distribution package system from system files
- `usage.rs` - reads KDE Plasma launch history and currently running process names
