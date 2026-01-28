## 2024-05-21 - [Unsafe Transmute for Lifetime Extension]
**Vulnerability:** Found `unsafe { mem::transmute }` used to extend `RefMut` lifetime to `'static` in `AreaView::draw_entities_props`, leading to potential Use-After-Free.
**Learning:** Storing references to temporary `RefMut` guards in a long-lived vector requires extending the `RefMut` lifetime, which is unsafe.
**Prevention:** Use the "Owner Vector" pattern: Store `Rc`s in one vector, `RefMut` guards in a second vector (referencing the first), and then references in the final vector.
