## 2024-05-23 - [Safe Lifetime Extension for RefCell Guards]
**Vulnerability:** Use-After-Free risk due to `unsafe` `mem::transmute` being used to extend the lifetime of `RefMut` guards obtained from `Rc<RefCell<T>>`. This was done to collect references in a `Vec` for later processing within the same function.
**Learning:** `RefCell` guards (`RefMut`) are tied to the lifetime of the borrow, which in turn is tied to the `Rc`. Iterating over `Rc`s and borrowing them creates temporary guards that cannot be stored if the `Rc` is temporary (e.g. from an iterator returning clones). Transmuting the reference to `'static` is a dangerous workaround that bypasses the borrow checker's ability to prevent invalid access if the `RefCell` is dropped or mutably borrowed again.
**Prevention:** Use a multi-stage collection pattern:
1. Collect clones of `Rc<RefCell<T>>` into a `Vec` (e.g., `visible_entities`) to keep them alive.
2. Iterate over the `Rc` vector and collect `RefMut` guards into a second `Vec` (e.g., `guards`).
3. Iterate over the `guards` vector to collect references (e.g., `&T`) into the final `to_draw` `Vec`.
This ensures that the `Rc`s outlive the guards, and the guards outlive the references, satisfying the borrow checker without `unsafe`.
