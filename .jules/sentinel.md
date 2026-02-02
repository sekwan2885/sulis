# Sentinel Journal

## 2024-05-23 - [Owner Vector Pattern for RefMut Lifetime Extension]
**Vulnerability:** Use-after-free risk when storing references to `RefMut` contents in a vector that outlives the `RefMut`. The original code used `unsafe { mem::transmute }` to extend the lifetime to `'static`, which is undefined behavior and dangerous.
**Learning:** `RefMut`s are tied to the lifetime of the borrow from their source `RefCell`. If the source `RefCell` is owned by an `Rc` that is temporary (e.g. returned by `mgr.entity()`), dropping the `Rc` invalidates the `RefMut` if it was the last owner. Furthermore, references to `RefMut` contents cannot outlive the `RefMut` itself.
**Prevention:** Use the "Owner Vector" pattern:
1. Create a `Vec<Rc<RefCell<T>>>` (`visible_entities`) to keep the `RefCell`s alive.
2. Create a `Vec<RefMut<T>>` (`guards`) to keep the mutable borrows alive.
3. Populate `visible_entities` first (to avoid invalidating references due to reallocation).
4. Populate `guards` by borrowing from `visible_entities`.
5. Finally, populate the target vector (`to_draw`) with references from `guards`.
This sequence satisfies the borrow checker without `unsafe`.
