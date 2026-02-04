## 2024-10-24 - Tooltip Pattern in Sulis UI
**Learning:** Sulis UI buttons do not have a built-in `set_tooltip` method. Tooltips are implemented via the theme system by adding a `custom: { tooltip: "#tooltip#" }` property to the widget style and then populating the `#tooltip#` placeholder via `widget.state.add_text_arg("tooltip", "text")` in Rust.
**Action:** Apply this pattern to any other icon-only buttons found in the future.
