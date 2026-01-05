## 2024-05-23 - [Programmatic Tooltip Overrides]
**Learning:** The custom widget system (`sulis_core`) relied heavily on themes for tooltips, which made it difficult to add context-specific or dynamic tooltips (like "Close" or "Save Area") to generic buttons without creating many specific theme entries.
**Action:** Implemented `tooltip_override` and `set_tooltip` in the `Button` widget to allow programmatic overrides that take precedence over theme defaults. This pattern should be considered for other widgets (e.g., `Label`, `InputField`) where dynamic tooltips would improve UX.
