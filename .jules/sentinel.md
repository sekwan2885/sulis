## 2024-05-22 - [Safe Slice Filling]
**Vulnerability:** Use of `unsafe { ptr::write_bytes(...) }` to zero out boolean vectors bypasses compiler checks and bounds checking.
**Learning:** `unsafe` was used for performance (mimicking memset) before `slice::fill` was stabilized or widely known.
**Prevention:** Use `slice::fill` (stabilized in Rust 1.50) which is safe, idiomatic, and optimizes to memset.
