Leptos client-side WASM source for the Sklad website.
Owns the page component layout and multilingual website copy.
Does not own HTML entrypoints, Trunk configuration, or CSS layout rules.

- `main.rs` - Leptos `Page` component, theme/language switches, and WASM mount entrypoint
- `text.rs` - website copy in English, Ukrainian, French, and Russian
