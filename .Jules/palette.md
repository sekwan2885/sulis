## 2024-03-24 - [Tooltip Pattern]
**Learning:** The codebase consistently implements tooltips by instantiating a new `TextArea` widget inside `on_mouse_move` handler for each frame of mouse movement.
**Action:** While suboptimal for performance, new tooltip implementations (like in `InputField`) should follow this pattern for consistency unless a broader refactoring of the tooltip system is undertaken. Using `ui::theme` module requires aliasing to avoid shadowing in widget layout methods.
