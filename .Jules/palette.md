## 2026-01-16 - [Input Placeholders]
**Learning:** `InputField` widgets in `sulis_core` lacked placeholder support, forcing users to rely on external labels or guess the input format. This is a common pattern in custom UI frameworks where "obvious" features must be manually implemented.
**Action:** When working with custom UI widgets, check for standard HTML5-equivalent attributes (placeholder, required, pattern) as they are often missing.
