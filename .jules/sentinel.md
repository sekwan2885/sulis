## 2026-02-05 - Unsafe Transmute for Lifetime Extension
**Vulnerability:** Usage of `unsafe { mem::transmute }` to extend the lifetime of a reference derived from a `RefMut` guard (e.g., from `RefCell::borrow_mut`) to `'static` or an arbitrary lifetime. This creates a Use-After-Free risk because the `RefMut` guard is dropped at the end of the scope, releasing the borrow lock and potentially invalidating the reference, while the transmuted reference remains in use.
**Learning:** This pattern often arises when trying to store references to `RefCell` contents in a collection that lives longer than the borrow scope. It fundamentally violates Rust's ownership model by decoupling the reference from its guard.
**Prevention:** Use the 'Owner Vector' pattern:
1. Store the ownership (e.g., `Rc`) in a vector (e.g., `visible_entities`).
2. Store the guards (e.g., `RefMut`) in a second vector (`guards`) that borrows from the first.
3. Store the references in the final vector (`to_draw`) that borrows from the guards.
This ensures strict lifetime nesting verified by the borrow checker without unsafe code.
