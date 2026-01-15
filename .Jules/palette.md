## 2024-05-22 - [Widget Implementation Access]
**Learning:** Accessing specific widget implementation methods (like `set_tooltip`) from a generic `Rc<RefCell<Widget>>` requires using the associated function `Widget::kind_mut::<T>(&widget_rc)` rather than a method call on the borrowed widget, as the `Widget` struct holds the implementation in a `Box<dyn WidgetKind>`.
**Action:** When adding programmatic configuration to widgets (e.g., setting tooltips dynamically), always use `Widget::kind_mut::<T>(&widget)`.
