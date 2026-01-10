## 2024-05-22 - [Path Traversal in Editor Save]
**Vulnerability:** The `SaveWindow` in `sulis_editor` allowed users to input arbitrary filenames (e.g., `../../etc/passwd`), which were then concatenated with a base path and used to save files. This created a path traversal vulnerability.
**Learning:** Even client-side tools like editors should validate user inputs for file operations to prevent accidental or malicious file overwrites outside the intended directory. In this codebase, the `filename` field in `AreaModel` was the injection point.
**Prevention:** Sanitized the filename input in `AreaModel::set_filename` by replacing directory separators (`/`, `\`) with underscores. Implemented unit tests to verify sanitization.
