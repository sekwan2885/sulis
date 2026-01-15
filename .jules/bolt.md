## 2025-05-15 - [Squared Distance Optimization]
**Learning:** Optimizing `is_within` proximity checks by replacing expensive `hypot` (square root) calculation with squared distance comparisons resulted in a ~26% performance improvement (971ms to 714ms).
**Action:** When implementing distance thresholds, prefer squared distance checks (`dist_sq <= max * max`) over Euclidean distance.
