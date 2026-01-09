## 2024-05-23 - [Keyboard Scrolling]
**Learning:** `ScrollPane` does not support keyboard scrolling, but supports zooming via +/- keys which maps to scroll.
**Action:** Implemented `on_raw_key` in `ScrollPane` to handle arrow keys and PageUp/PageDown for vertical/horizontal scrolling.
