Desktop user interface composed from Operator UI components.
Owns application state, header, sidebar, catalogue table, detail card, removal dialog, and view model.
Does not own primitive Operator UI component implementations or system scanning.

- `operator/` - egui implementation of Operator UI design system components and tokens
- `catalogue.rs` - lays out the filter toolbar, item list, and selected item detail card
- `detail.rs` - renders the detail card with metadata, actions, and removal trigger
- `dialog.rs` - modal removal dialog showing the plan, execution output, and result
- `format.rs` - human-readable formatting for byte sizes, dates, and relative launch times
- `header.rs` - top bar with refresh button, title, centred search, and language/theme switches
- `list.rs` - adapts `Catalog` and `View` rows to the sortable `DataTable` component
- `mod.rs` - `App` state, background scan wiring, and top-level window frame update
- `pictures.rs` - asynchronous icon decoding cache for visible rows and cards
- `side_bar.rs` - facet filter sidebar for sections, sources, and origins
- `view.rs` - pure filtering, sorting, and facet counting logic over catalogue items
