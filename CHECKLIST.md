# Checklist of fs-core-registry

- [ ] The silence bound of a `LiveView` must be REQUIRED where a view guards rights: `max_silence_ms: None` means "never silent" today; make it a required value that comes from the host's data under a code ceiling (15 minutes), so a view that lost its owner stops serving.
- [ ] `ViewSet::add` gives a key to whoever adds it first: the owner of a key must come from the list's own owner of the kind, never from the first adder (a row on the side that holds the rights views).
- [ ] Identities: `Owner` and the actor strings of `register_as` / `remove_as` are bare strings. They become the door client's verified identity type when it exists. Until then a serving host sets the actor itself from the caller the door client verified, never from a name in the request.
- [ ] `register` and `insert` (no rule, actor `Root`) are start-up calls inside one process: a host that serves a registry over the connector exposes only `register_as` / `remove_as`, never the plain calls.
- [ ] The subscriber channels of a `LiveView` are unbounded: a subscriber that never reads grows memory. Bound them or merge events before many views are held.
- [ ] The word dispatch that refuses a write word while the caller's writes are stopped lives with the connector's serve crate, on top of this registry.
- [ ] The 22 users of the older registry crate switch once, in their own waves; no adapter, no re-export of the old path.

Prepared with the help of an AI assistant (Claude).
