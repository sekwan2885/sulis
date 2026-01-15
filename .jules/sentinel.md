## 2026-01-15 - Path Traversal in Editor Save
**Vulnerability:** User input for filenames in the editor was used directly to construct file paths, allowing traversal out of the intended directory (e.g. `../../file`).
**Learning:** `AreaModel::set_filename` was a simple setter without validation. In editor tools, even if "internal", user input should be sanitized to prevent accidental or malicious file overwrites outside the project structure.
**Prevention:** Implemented `sanitize_filename` helper to replace directory separators with underscores, neutralizing traversal attempts.
