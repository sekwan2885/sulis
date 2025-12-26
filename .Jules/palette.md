## 2024-05-22 - InputField Placeholder Pattern
**Learning:** In Sulis UI, transient text states (like placeholders) must be injected during the `layout` phase by modifying `widget.state` before `do_base_layout()`. Crucially, layout invalidation must be triggered in `update()` when focus changes, otherwise the visual state won't refresh until the next event.
**Action:** Use the `update` loop to track focus state changes and call `invalidate_layout()` whenever a transient UI element needs to appear/disappear based on focus.
