## 2024-05-23 - Safe Lifetime Extension
**Vulnerability:** Use of `unsafe` and `mem::transmute` to artificially extend the lifetime of a `RefMut` guard to `'static` in `sulis_view/src/area_view.rs`. This creates a potential Use-After-Free if the underlying data is dropped or if the `RefMut` scope logic is flawed.
**Learning:** `RefMut` guards are strictly tied to the lifetime of the `RefCell` borrow. Attempting to bypass this with `transmute` is unsound. The borrow checker correctly identifies that the `RefMut` cannot outlive the loop iteration where the `Rc` it borrows from is temporary.
**Prevention:** Use a multi-stage collection pattern:
1. Collect the owners (`Rc<RefCell<T>>`) in a vector (`rcs`) to keep the memory alive.
2. Iterate `rcs` to create `RefMut` guards and store them in a second vector (`guards`).
3. Iterate `guards` to take references for the final processing (`to_draw`).
All vectors must live in the same scope, ensuring correct destruction order (references -> guards -> Rcs).
