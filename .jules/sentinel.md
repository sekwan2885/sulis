# Sentinel Journal

## 2025-02-18 - [Unsafe Lifetime Extension in Rendering Loop]
**Vulnerability:** A use-after-free pattern where `unsafe { mem::transmute }` was used to extend the lifetime of a `RefMut` borrow (via `&EntityState`) to `'static`. This was done to store references in a temporary `Vec` for sorting/rendering, but the underlying `Rc` was dropped at the end of the loop iteration, invalidating the borrow immediately.
**Learning:** In complex graph structures like `Rc<RefCell<Entity>>`, naive iteration often leads to borrow checker conflicts. The temptation to use `unsafe` to silence lifetime errors masks critical memory safety bugs.
**Prevention:** Use a multi-pass approach: 1. Collect `Rc`s into a `Vec` to ensure ownership/liveness. 2. Iterate the collected `Rc`s to create `RefMut` guards and store them in a second `Vec`. 3. Build the final reference collection from the stored guards. This guarantees that the borrowed data outlives its usage without requiring `unsafe`.
