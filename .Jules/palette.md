## 2024-05-22 - [Placeholder Text in Custom Widgets]
**Learning:** Custom UI widgets like `InputField` lacked placeholder text support, making empty states ambiguous. Implementing placeholders requires modifying the `layout` pass to substitute text and dim opacity via `widget.state.text_params` *after* the base layout reset.
**Action:** Use `set_placeholder` on `InputField` widgets to provide context for empty fields. Ensure opacity logic runs after `do_base_layout` to avoid being overwritten.
