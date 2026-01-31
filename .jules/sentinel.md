## 2024-05-23 - Unsafe Transmute for Lifetime Extension
**Vulnerability:** Found `unsafe { mem::transmute::<&EntityState, &'static EntityState>(&*entity) }` in `sulis_view/src/area_view.rs`. This extended a temporary `RefMut` borrow to `'static`, creating a Use-After-Free risk. The reference was pushed to a vector while the `RefMut` guard was dropped at the end of the loop iteration.
**Learning:** This anti-pattern attempted to bypass borrow checker restrictions when collecting references from temporary guards. It highlights the danger of using `transmute` to solve lifetime errors; often the compiler is preventing a real memory safety issue.
**Prevention:** Use the "Owner Vector" pattern:
1. Store the source owners (e.g., `Rc`s) in a vector (`visible_entities`).
2. Iterate sources to create guards (`RefMut`) and store them in a second vector (`guards`).
3. Iterate `guards` to populate the final vector of references (`to_draw`).
This ensures guards live exactly as long as needed, satisfying the borrow checker safely.
