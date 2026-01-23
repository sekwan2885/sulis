## 2024-05-22 - Unsafe Lifetime Extension
**Vulnerability:** Found `unsafe { mem::transmute }` used to extend `RefMut` lifetime to `'static` in `sulis_view`, causing potential use-after-free/aliasing UB.
**Learning:** Extending lifetimes via transmutation is dangerous and bypasses borrow checker safety.
**Prevention:** Use a separate `Vec` to hold `RefMut` guards alive while referencing their contents, avoiding `unsafe`.
