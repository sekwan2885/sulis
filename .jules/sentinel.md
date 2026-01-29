## 2026-01-29 - Unsafe Transmute for Lifetime Extension
**Vulnerability:** Usage of `unsafe { mem::transmute }` to extend the lifetime of a reference derived from a `RefMut` to `'static`, in order to store it in a temporary vector. This creates a risk of Use-After-Free/Undefined Behavior if the reference outlives the `RefMut` guard (which it did in the original loop scope).
**Learning:** `RefMut` guards must be kept alive as long as references to their contents are needed. The "Owner Vector" pattern allows collecting guards in a separate `Vec` to extend their scope safely within a function.
**Prevention:** Avoid `mem::transmute` for lifetime manipulation. Use a secondary `Vec` to hold ownership of RAII guards (like `RefMut` or `MutexGuard`) for the duration they are needed.
