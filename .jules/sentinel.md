# Sentinel Journal

This journal documents critical security learnings and vulnerability patterns found in the codebase.

## Format
## YYYY-MM-DD - [Title]
**Vulnerability:** [What you found]
**Learning:** [Why it existed]
**Prevention:** [How to avoid next time]

## 2024-05-22 - Unsafe Transmute Use-After-Free
**Vulnerability:** `unsafe { mem::transmute::<&EntityState, &'static EntityState>(&*entity) }` was used to extend the lifetime of a temporary `RefMut` borrow. This is Undefined Behavior and a Use-After-Free risk because the `RefMut` guard was dropped at the end of the loop iteration, invalidating the reference stored in `to_draw`.
**Learning:** Developers sometimes use `transmute` to bypass lifetime checker errors when storing references to temporary objects. In this case, `RefMut` guards needed to be kept alive for the duration of the `to_draw` vector's usage.
**Prevention:** Avoid `unsafe` for lifetime extension. Instead, extend the lifetime of the owner/guard. Here, we collected `Rc`s and then `RefMut` guards into vectors (`entity_rcs`, `entity_guards`) that lived as long as the referencing `to_draw` vector.
