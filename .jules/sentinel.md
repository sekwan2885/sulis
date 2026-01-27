## 2024-05-23 - [Unsafe Transmute for Lifetime Extension]
**Vulnerability:** Extensive use of `unsafe { mem::transmute }` to cast references to `'static` lifetime, specifically to store `RefMut` contents in vectors or structures that outlive the borrow scope.
**Learning:** This pattern was used to work around borrow checker limitations when rendering lists of entities or widgets, but it creates a high risk of use-after-free if the `RefMut` is dropped while the reference is still in use.
**Prevention:** Replace with the "Owner Vector" pattern: store the `RefMut` guards in a separate `Vec` that outlives the references (e.g., `guards` vector), ensuring the borrow remains valid for the required scope without `unsafe`.
