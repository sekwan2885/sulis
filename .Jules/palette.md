## 2024-05-22 - [Custom Widget Placeholder Pattern]
**Learning:** `sulis_core` widgets (like `InputField`) handle text rendering via a delegated `Label` or `add_text_arg`. To implement placeholders, one must intercept the `layout` pass, substitute the text arg if empty, and modify `text_params` (e.g., opacity) *after* `do_base_layout` resets the style.
**Action:** Use this pattern for other text-based widgets requiring empty states (e.g., `TextArea`).
