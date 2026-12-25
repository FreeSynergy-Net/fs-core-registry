# Changelog

Version = tag.

## Unreleased

- `fs-core-code`: `ErrorCode`, `Coded<C>`, `Code`, `Param`, `message_key`: what went wrong as a stable code with typed parameters, never a sentence. Rows CD-1 to CD-7. No dependency.
- `fs-core-time`: `Utc`, the instant (UTC milliseconds), its canonical text for the years 0 to 9999. Rows UT-1 to UT-4. No dependency.

First head. The one registry pattern, kept from the older kernel registry crate and extended; nothing is wrapped or re-exported from it.

- `Keyed`, `Registry`, `Refused`: key -> object behind one trait; a new variant is one object plus one `register` call. The composition root fills the list with `register` / `insert`.
- `Graph`, `Bounds`, `GraphRefused`: the one generic kind graph (several parents, no cycles, bounds as data, pure queries).
- A list revision (`revision()`, raised by every change) and `view(key)` (the variant with the revision at which it was added).
- An entry log (`log()`, `log_dropped()`, `with_log_bound`): who registered or removed what and when, bounded; dropped lines are counted.
- The write rule as DATA of the list (`WriteRule`, `with_rule`, `rule()`): runtime writers use `register_as` / `remove_as`; the default rule lets nobody write. `Refused::NotAllowed`, `Refused::Unknown`. Rows RL-1 to RL-6.
- Module `live`: `LiveView<T>` (a view of an owner's object: owner-only feed, exact next position and higher revision, refuse while behind, silence bound, gone, subscribers; a snapshot older than what the view holds, or with a lower revision, is never taken) and `ViewSet<K, T>` (one view per key and owner). Rows LV-1 to LV-12, VS-1 to VS-3.
