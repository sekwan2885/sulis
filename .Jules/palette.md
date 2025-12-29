## 2024-05-23 - [Button Tooltip Override]
**Learning:** `Button` widgets in `sulis_core` rely on themes for tooltips, which makes dynamic feedback (like explaining why a button is disabled) difficult. Adding a programmatic `tooltip_override` allows for context-sensitive help without breaking the theme system.
**Action:** When users need to know *why* an action is unavailable, implement `set_tooltip` logic that conditionally overrides the default tooltip.
