## 2024-10-24 - [Grid-Based Pathfinding Optimization]
**Learning:** Replacing `HashSet`/`HashMap` with flat `Vec`s indexed by grid coordinates in hot pathfinding loops significantly reduces overhead (approx 3x speedup). Using `ptr::write_bytes` (memset) for bulk resetting these vectors is critical for performance.
**Action:** When implementing grid-based algorithms, prefer flat `Vec`s over hash-based collections if the grid size is manageable and fixed. Ensure `ptr::write_bytes` uses element count, not byte count.
