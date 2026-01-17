## 2024-05-23 - [Grid Pathfinding Collection Optimization]
**Learning:** In grid-based algorithms (like A*), using flat `Vec`s indexed by `y * width + x` instead of `HashSet`/`HashMap` (sparse storage) provides a massive performance boost (observed ~3x speedup). This is due to O(1) access and better memory locality.
**Action:** When working with fixed-size grids, prefer dense `Vec` storage over sparse hashing. Efficiently reset these vectors using `ptr::write_bytes` or `slice::fill` between iterations.
