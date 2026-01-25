## 2024-05-22 - [Keyboard Navigation Gap]
**Learning:** `ScrollPane` widgets completely lacked keyboard navigation (Arrow keys, PageUp/Down, Home/End), relying solely on mouse scroll or drag. This is a significant accessibility barrier for keyboard-only users.
**Action:** When auditing custom UI frameworks, check if basic containers map raw key events to navigation actions, not just mouse events.
