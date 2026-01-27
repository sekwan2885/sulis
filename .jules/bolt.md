## 2024-05-23 - [Wasteful Cloning in Save Logic]
**Learning:** `AreaSaveState` creation logic was cloning a potentially large `Vec<bool>` (`pc_explored`) just to iterate over it for bit-packing.
**Action:** When serializing large collections, always iterate over references (`&collection`) instead of cloning, even if the collection contains `Copy` types like `bool`.
