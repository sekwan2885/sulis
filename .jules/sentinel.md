## 2025-05-18 - Unsafe Lifetime Extension in Rendering Loop
**Vulnerability:** `unsafe { mem::transmute }` was used to extend the lifetime of a `RefMut` borrow to `'static` to store it in a temporary vector, bypassing the borrow checker. This created a potential Use-After-Free if the `RefCell` was borrowed mutably again or if the underlying data was invalidated while the "static" reference existed.
**Learning:** The developer likely used `transmute` because they couldn't figure out how to store temporary borrows in a collection while iterating.
**Prevention:** Use a "guard" vector in the outer scope to hold the `RefMut` guards alive, allowing references derived from them to live long enough for the operation, without needing `unsafe`.
