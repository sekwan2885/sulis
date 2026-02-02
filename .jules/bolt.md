## 2024-05-23 - [Allocation in Hot Path]
**Learning:** `calculate_los` in `sulis_state` was allocating a new `HashSet` on every call, which happens frequently during entity movement.
**Action:** Replaced with a scratch buffer pattern. Added `scratch_props_vis` to the owner struct (`AreaState`) and passed a mutable reference to `calculate_los`, clearing it before use. This eliminates the allocation overhead.
