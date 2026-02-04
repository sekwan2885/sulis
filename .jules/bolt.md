## 2024-05-22 - Flat Vec vs HashSet for Grid Pathfinding
**Learning:** Replacing `HashSet<i32>`/`HashMap<i32, i32>` with flat `Vec`s (indexed by grid coordinate) and using `ptr::write_bytes` for fast bulk resetting resulted in a ~2.4x performance improvement (812us to 339us per path) in `PathFinder`.
**Action:** For fixed-size grid algorithms, prefer flat `Vec`s with `ptr::write_bytes` resets over `HashSet`/`HashMap`, especially when resets happen frequently (e.g. per path search).
