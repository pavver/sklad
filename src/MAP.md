Core library and binary entrypoint for Sklad.
Owns the domain model, removal planning, command execution, icon decoding, and top-level modules.
Does not own source-specific scanners, interface widgets, or translation tables.

- `i18n/` - localised interface strings in Ukrainian, English, French, and Russian
- `scan/` - system scanners that assemble the installed catalogue
- `ui/` - egui desktop interface and Operator UI component port
- `icons.rs` - theme icon lookup, SVG/bitmap decoding, and window icon rendering
- `launch.rs` - builds launch specifications to start a program from its card
- `lib.rs` - public library root re-exporting core modules
- `main.rs` - native binary entrypoint launching the eframe window
- `model.rs` - catalogue data types for items, sources, sections, and package systems
- `plan.rs` - dependency graph analysis to compute safe removal plans
- `remove.rs` - builds and runs removal commands and parses apt simulations
