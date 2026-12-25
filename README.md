# fs-core-registry

Three small layer-0 crates, std only, no dependency: `fs-core-registry` (the registry pattern), `fs-core-code` (stable codes with typed parameters) and `fs-core-time` (the instant `Utc`).

The ONE registry pattern of the FreeSynergy core, layer 0 (std only, no dependency).

1. `Registry<T>`: key -> object behind one trait (`Keyed`). A list has a revision, an entry log (who registered or removed what, and when) and a write rule that is data of the list, not code.
2. `Graph<S>`: the one generic kind graph (several parents, no cycles, bounds as data).
3. `live`: `LiveView<T>` and `ViewSet<K, T>`. A part that needs another owner's object holds a view of it, never a copy: the view follows the owner's positioned updates, refuses a read while it is behind, and tells its subscribers when it changes.

The words `serve` and `start/stop` of a registry are not here: they belong to the connector's serve crate and to the host of each type.

Written with AI help (Claude Sonnet 5.5), named openly. Licence: MIT OR Apache-2.0.
