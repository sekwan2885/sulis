## 2024-05-23 - [Accessing Widget Specifics]
**Learning:** In `sulis_core`, widgets are wrapped in `Rc<RefCell<Widget>>`. To access methods specific to a widget implementation (like `set_placeholder` on `InputField`), you must use the static helper `Widget::kind_mut::<T>(&widget_rc)`.
**Action:** Always check if the feature is exposed via `Widget` state/theme or if it requires specific implementation access. Use `Widget::kind_mut` when specific API access is needed.
