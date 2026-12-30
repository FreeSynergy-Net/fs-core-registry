# Checklist of fs-core-registry

- [ ] The silence bound of a `LiveView` must be REQUIRED where a view guards rights: `max_silence_ms: None` means "never silent" today; make it a required value that comes from the host's data under a code ceiling (15 minutes), so a view that lost its owner stops serving.
- [ ] `ViewSet::add` gives a key to whoever adds it first: the owner of a key must come from the list's own owner of the kind, never from the first adder (a row on the side that holds the rights views).
- [ ] Identities: `Owner` and the actor strings of `register_as` / `remove_as` are bare strings. They become the door client's verified identity type when it exists. Until then a serving host sets the actor itself from the caller the door client verified, never from a name in the request.
- [ ] `register` and `insert` (no rule, actor `Root`) are start-up calls inside one process: a host that serves a registry over the connector exposes only `register_as` / `remove_as`, never the plain calls.
- [ ] The subscriber channels of a `LiveView` are unbounded: a subscriber that never reads grows memory. Bound them or merge events before many views are held.
- [ ] `fs-core-code`: the list of escaped Unicode format characters in the log text of a code is a hand-written list. It lacks the newer Cf characters U+0890-0891, U+13430-1343F and U+1BCA0-1BCA3; add them, or generate the list from the Unicode data when a crate with that data is already a dependency.
- [ ] The word dispatch that refuses a write word while the caller's writes are stopped lives with the connector's serve crate, on top of this registry.
- [ ] The 22 users of the older registry crate switch once, in their own waves; no adapter, no re-export of the old path.
- [ ] `fs-core-value`, left out (second piece or not pure): `Decimal`, `MathProblem`, `Measure`, `UnitRef` (they need `rust_decimal`, `num-*`; second piece); the kit (`kit::*`, needs the type description and rules registry); `Secret`, `SecretText`, `SecretId` (need `zeroize`; own piece); `Language`, `TimeZoneName`, `Zone` (need `oxilangtag`, `jiff-tzdb`; second piece).
- [ ] `fs-core-value`, left out because they carry a meaning of the stamp or the command, not of a plain name: `HostName`, `SeatKind`, `ParticipantName`. They stay with the connector contract (the command and answer names are in `fs-core-command`).
- [ ] `fs-core-value`, left out because it cannot work without foreign crates: `RecordAddress` (`idna` for the host, `percent-encoding`, and the provider name `ProviderName` and `UnsafeScheme`); the value kind traits `ValueKind`, `ValueKinds`, `BasicKind`, `WholeKind`, `Part`, `Choices` (need `TypeDescription`, the rules registry and `describe`). `Node` does not exist in the kernel types head.
- [ ] `fs-core-value`: the word table of `BasicType` is written by hand (the kernel schema `types.capnp` is the owner); a row against the schema must exist where the schema moves. `PERSON_ART_WORDS`/`PersonArt` of the kernel types head are the older twin of `PartyKind`; they are not taken.
- [ ] `fs-core-value`: `ObjectId::from_uuid(uuid::Uuid)` became `ObjectId::from_bytes([u8; 16])` (no `uuid` crate); every consumer switches in its own wave.
- [ ] `fs-core-value`: the only two foreign crates are `iri-string` (RFC 3987 parsing of an absolute IRI for `Reference`) and `unicode-normalization` (NFC composition for one clean line); both are foreign code that is never rebuilt here, taken at their minimum version (the lock keeps CI exact) with default features off, and followed upstream in the fixed rhythm.
- [ ] `fs-core-time`: the connector contract drops its own `BootId`, `Ticks`, `TicksSource` and every user imports them from here; the clock kind crate uses the same.  Every implementation of `TicksSource` implements `read` only; the real reader gets the id and the ticks from one consistent look.
- [ ] `fs-core-object`: its `ObjectId` switches to the one of `fs-core-value`, no conversion layer between the two.
- [ ] `fs-core-module`: drops its own `WorkflowName` wrapper and uses `ModuleName` of `fs-core-value`.
- [ ] `fs-core-value`: keep a row of `BasicType` against the kernel schema until the schema moves (the word table is written by hand).
- [ ] `fs-core-value` feature `serde`: `Reference` and the other values are read as text of the parser, so a spelling the parser takes (a braced or `urn:uuid:` object id) is also read; if a wire form must take one spelling only, a row and a stricter reader are needed. `ChangeOrigin` reads `""` of a part as not said (as `ChangeOrigin::new` does).
- [ ] `fs-core-value`: `ActivityKind` is the closed list of the `ActivityStreams` 2.0 words the catalogs use; a catalog reader parses its `activity` field through it, and the older twin in the kernel types head is not taken (a consumer switches in its own wave, no re-export).

Prepared with the help of an AI assistant (Claude).

