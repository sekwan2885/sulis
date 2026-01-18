## 2024-05-23 - [Grid Pathfinding Optimization]
**Learning:** In fixed-grid pathfinding algorithms (like A* on a tile map), replacing `HashSet` and `HashMap` with pre-allocated flat `Vec`s (indexed by grid coordinate) dramatically reduces overhead. Using `unsafe { ptr::write_bytes(ptr, val, count) }` for bulk resetting these vectors between runs avoids O(n) iteration costs, yielding a ~3x speedup.
**Action:** Prefer flat `Vec`s over hash-based collections for grid-based algorithms where the domain size is known and fixed. Use safe wrappers or carefully vetted `unsafe` blocks for bulk resets.
