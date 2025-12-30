## 2024-05-23 - [Dynamic Tooltips for Accessibility]
**Learning:** The previous widget system in `sulis_core` relied entirely on static theme files for tooltips. This made it impossible to provide context-specific accessibility information (e.g., explaining why a specific "Previous" button changes hue vs. changing image).
**Action:** Implemented `tooltip_override` in the `Button` widget. Future micro-UX improvements should look for opportunities to use `Widget::kind_mut::<Button>(&widget).set_tooltip(...)` to clarify "mystery meat" navigation icons.
