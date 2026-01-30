## 2024-05-23 - Unsafe Transmute for Lifetime Extension
**Vulnerability:** Found `unsafe { mem::transmute }` casting a temporary `RefMut` borrow to `'static` to store it in a vector. This bypasses lifetime checks and causes potential Use-After-Free (UAF) if the guard is dropped before the reference is used.
**Learning:** This is a common anti-pattern when developers struggle with storing `RefMut` contents. The borrow checker correctly prevented the code, but `unsafe` was used to suppress it.
**Prevention:** Use the "Owner Vector" pattern: Create a `Vec<RefMut<T>>` to hold the guards alive. Declare it *before* the vector that will hold references to the contents (`Vec<&T>`), leveraging Rust's reverse-declaration drop order to ensure safety.
