## 2024-05-23 - [Accessible Disabled States]
**Learning:** Disabled buttons without explanation confuse users. Added a pattern to programmatically set tooltips on disabled buttons to explain *why* they are disabled.
**Action:** Use `widget.set_tooltip("Reason")` when disabling a button programmatically. Ensure to clear it when enabling.
