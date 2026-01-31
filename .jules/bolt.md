## 2024-05-22 - [Vec vs HashSet in PathFinder]
**Learning:** Replacing `HashSet` with `Vec` for grid-based pathfinding exposed critical off-by-one errors and bounds check omissions in legacy code that were previously masked or silent. Specifically, `top > 0` excluded row 0, and `right` neighbor calculation lacked upper bound checks, causing panics at the grid end.
**Action:** When optimizing collections to flat arrays, always audit index calculations for strict bounds, as `Vec` indexing is unforgiving compared to `HashSet::contains`.
