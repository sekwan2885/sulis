## 2024-05-23 - Placeholder Implementation Pattern in Sulis
**Learning:** In Sulis's custom UI system, implementing placeholder text involves intercepting the text during `layout` and modifying the `widget.state.text_params.color` opacity (e.g., alpha * 0.5) when the placeholder is active. This avoids needing a separate `Label` for the placeholder.
**Action:** Use this pattern for other text-based widgets that might need hint text (e.g., TextArea).
