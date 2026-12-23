Operator UI design system ported to egui.
Owns design tokens, state machine, motion curves, icons, and every interactive and layout widget.
Does not own Sklad domain state or catalogue business logic.

- `button.rs` - `ActionButton`, `IconButton`, and shared button fill and content painting
- `checkbox_group.rs` - synchronous `CheckboxGroup` filter tiles with counters and skeletons
- `code.rs` - `CodeBlock` with built-in shell syntax highlighting and copy action
- `collapsible.rs` - `Collapsible` expandable section header and skeleton placeholder
- `combobox.rs` - `Combobox` text input with filterable option popup
- `content.rs` - `Avatar`, `Chip`, `PropertyList`, and synchronous `AsyncCheckbox` widgets
- `data_table.rs` - sortable virtualised `DataTable` with sticky header and single selection
- `dialog.rs` - modal `Dialog` shell with header, scrolling body, and confirm action row
- `feedback.rs` - `LinearProgress`, `Banner`, `EmptyState`, `Skeleton`, and overlay shadows
- `icon.rs` - Material Symbols Sharp and source logo SVG rasterisation and painting
- `layout.rs` - `Header`, `Toolbar`, `Counter`, `Divider`, and section heading helpers
- `mod.rs` - module exports for the Operator UI egui component library
- `motion.rs` - cubic Bezier easing curves matching the design system motion spec
- `row_place.rs` - scroll anchor tracker keeping visible rows stable across list changes
- `search_field.rs` - debounced `SearchField` with hint and clear behaviour
- `segmented.rs` - synchronous `SegmentedControl` widget and width calculation
- `split_pane.rs` - side-by-side `SplitPane` with resizable divider
- `state.rs` - interactive control states, async request lifecycle, ripples, spinners, and focus rings
- `terminal.rs` - `ConsoleTerminal` rendering command output with xterm SGR colours
- `text.rs` - single-line, truncated, and wrapped text layout and painting helpers
- `theme_toggle.rs` - animated day/night SVG `ThemeToggle` switch
- `toast.rs` - self-dismissing corner `Toast` notifications
- `tokens.rs` - egui palette, Design Unit conversion, typography scale, and colour helpers
