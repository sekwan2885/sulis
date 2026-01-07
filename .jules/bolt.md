## 2024-05-21 - [Optimizing Euclidean Distance Checks]
**Learning:** In Rust (and generally), `f32::hypot` (sqrt) is significantly slower than simple multiplication. When checking if a distance is within a threshold, comparing squared distance `(dx*dx + dy*dy) <= (limit*limit)` avoids the expensive square root operation.
**Action:** Always prefer squared distance comparisons for proximity checks.
