## 2024-05-22 - Path Traversal in AreaModel

**Vulnerability:** User input in `AreaModel::set_filename` was used directly to construct file paths, allowing path traversal attacks via characters like `../`.
**Learning:** `AreaModel` assumed inputs were safe leaf filenames but enforced no validation.
**Prevention:** Sanitize all filename inputs by stripping or replacing directory separators (`/`, `\`) before storage or use.
