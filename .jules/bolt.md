## 2024-05-23 - [Vec lookup vs HashSet hashing]
**Learning:** Replacing `HashSet<i32>` and `HashMap<i32, i32>` with pre-allocated flat `Vec<bool>` and `Vec<i32>` (using grid index) yielded a 4x performance improvement (830ms -> 207ms) in A* pathfinding.
**Action:** When dealing with grid-based algorithms where the key space is dense and bounded (0..width*height), always prefer flat Vectors over HashMaps/Sets. Use `unsafe { ptr::write_bytes }` for bulk resetting if the buffer is reused.
