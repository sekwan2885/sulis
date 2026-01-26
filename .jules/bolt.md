# Bolt's Journal

## 2024-05-22 - [Performance Pattern: Vec vs HashMap]
**Learning:** In `sulis_module::area::path_finder`, replacing `HashMap` with flat `Vec` indexed by coordinates yielded ~3.5x speedup.
**Action:** Look for other grid-based systems using `HashMap<(i32, i32), T>` that could be `Vec<T>` with flat indexing.

## 2024-05-22 - [Performance Pattern: Squared Distance]
**Learning:** Using `dist_sq` instead of `dist` (sqrt) improved proximity checks by ~26% in `sulis_state`.
**Action:** Audit codebase for unnecessary `sqrt`, `hypot`, or `distance` calls in hot loops.
