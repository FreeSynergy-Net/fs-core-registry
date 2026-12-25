# Changelog

Version = tag.

## 0.1.0

- `fs-core-command`: `FormatName` (the first part of a `<format>-syntax` refusal code) and `AnswerError` (`BadName`, `DetailTooLong`, `UnknownTag`, `BadPresence`, `Read(CommandError)`) move here from the connector contract, so a format crate refuses without the contract. Messages and meanings are unchanged. Rows AN-1 to AN-3. `CommandAnswer`, `Refusal`, `RefusalCode` and the bytes `fs-command-answer/1` stay in the contract for now: they name a window state and a door code, which do not belong here. The old path in the contract is deleted in its own wave, no re-export.
- `fs-core-command`: `FieldReader` and `write_field` are public: the one reading and writing of length-prefixed fields, so another canonical form on the same layout uses this code and these reasons instead of a copy. `FieldReader::tag` takes the version byte as an argument. `CommandError::DetailTooLong` is gone (only the answer of a call had it; it moves to the answer's own error in its crate). Every other reason, every message and the bytes of `fs-command/1` are unchanged. Rows FR-1 to FR-6.
- `fs-core-command`: the command as a pure value on `fs-core-value`: `Command`, `Mode`, `Target` (word, object, program, workflow), the names `FrontendName`, `ParamName`, `WorkflowName` (dotted, 1 to 8 kebab segments, at most 128 bytes) and the canonical bytes `fs-command/1` (`encode`, `decode`, `CommandError`). The bytes are byte-identical to the shape they replace (the golden vectors are unchanged). Rows CM-1 to CM-13, CR-1 to CR-10, WN-1 to WN-4. No foreign crate. The older shape lives in `fs-core-contract`; its consumers switch in their own wave, no re-export of the old path.
- `fs-core-value` breaking against the shape it replaces: the `ValueProblem` codes are `value-problem-<name>` (the replaced shape had `problem.uri.bad`-style names), and `ObjectId::from_uuid(uuid::Uuid)` became `ObjectId::from_bytes([u8; 16])` (no `uuid` crate). Consumers switch in their own wave.
- `fs-core-value`: the two foreign crates are taken at their minimum version (`iri-string 0.7.16`, `unicode-normalization 0.1.26`, the lock keeps CI exact) with default features off (`iri-string` keeps `alloc`).
- `fs-core-value`: the pure values of the core. Names `CheckedName`, `KindName`, `CommandWord`, `ModuleName`, `ProgramName` (short form, `of_installed`, reserved words) and the kebab rule `check_kebab`; `ObjectId` (UUID version 7, no `uuid` crate), `Reference`, `Revision`, `MediaType`, `FileRef`; `PartyKind`, `PersonRef`, `ChangeOrigin`; `BasicType` (33 numbers and words), `BasicValue`, `ValueKindName`, `StandardName`, `Count`, `Written`, `Canonical`; `ValueProblem` with stable codes (`value-problem-<name>`, an `ErrorCode` of `fs-core-code`). Rows NM-1 to NM-4, ID-1 to ID-5, PR-1, BT-1, VK-1, SN-1, CN-1, FR-1, RM-1 to RM-6, CO-1 to CO-4, RP-1 to RP-10, PN-1 to PN-3. Foreign crates: `iri-string` (RFC 3987 for `Reference`), `unicode-normalization` (NFC for one clean line).
- `fs-core-code`: `ErrorCode`, `Coded<C>`, `Code`, `Param`, `message_key`: what went wrong as a stable code with typed parameters, never a sentence. Rows CD-1 to CD-7. No dependency.
- `fs-core-time`: `Utc`, the instant (UTC milliseconds), its canonical text for the years 0 to 9999. Rows UT-1 to UT-4. No dependency.

First head. The one registry pattern, kept from the older kernel registry crate and extended; nothing is wrapped or re-exported from it.

- `Keyed`, `Registry`, `Refused`: key -> object behind one trait; a new variant is one object plus one `register` call. The composition root fills the list with `register` / `insert`.
- `Graph`, `Bounds`, `GraphRefused`: the one generic kind graph (several parents, no cycles, bounds as data, pure queries).
- A list revision (`revision()`, raised by every change) and `view(key)` (the variant with the revision at which it was added).
- An entry log (`log()`, `log_dropped()`, `with_log_bound`): who registered or removed what and when, bounded; dropped lines are counted.
- The write rule as DATA of the list (`WriteRule`, `with_rule`, `rule()`): runtime writers use `register_as` / `remove_as`; the default rule lets nobody write. `Refused::NotAllowed`, `Refused::Unknown`. Rows RL-1 to RL-6.
- Module `live`: `LiveView<T>` (a view of an owner's object: owner-only feed, exact next position and higher revision, refuse while behind, silence bound, gone, subscribers; a snapshot older than what the view holds, or with a lower revision, is never taken) and `ViewSet<K, T>` (one view per key and owner). Rows LV-1 to LV-12, VS-1 to VS-3.
