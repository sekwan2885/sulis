## 2024-10-23 - [Path Traversal in Editor]
**Vulnerability:** `AreaModel::set_filename` accepted raw user input, allowing path traversal (e.g., `../etc/passwd`) via the `save` function which uses `format!("{}/{}.yml", prefix, filename)`.
**Learning:** File path construction using unsanitized user input is a critical risk, even in editor tools, as they might be run with higher privileges or used to overwrite sensitive configuration.
**Prevention:** Always sanitize filenames from user input using an allowlist (e.g., alphanumeric only) before using them in file operations.
