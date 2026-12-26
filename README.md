# fs-core-registry

Five small crates: `fs-core-registry` (the registry pattern), `fs-core-code` (stable codes with typed parameters) and `fs-core-time` (the instant `Utc`, the calendar values `WallTime` (local date and time without a zone), `Zone` (a checked IANA zone name, rules not inside) and `Span` (nominal days plus exact seconds), `Weekday` (Monday to Sunday, also from `Date` and `WallTime`), and the boot-time facts `BootId`, `Ticks` and the port `TicksSource` with its one method `read`, boot id and ticks from one look), all layer 0 (std only, no dependency); `fs-core-command` (the command as a pure value: mode, target, sorted text parameters, the names `FrontendName`, `ParamName`, `WorkflowName`, and the canonical bytes `fs-command/1`, the answer of a call with its bytes `fs-command-answer/1` (`CommandAnswer`, `Refusal`, `RefusalCode`, the generic `AnswerValue`, `CodeWord`), `FormatName` and `AnswerError`; depends on `fs-core-value` only); and `fs-core-value` (the pure values: checked names (kind, command word, module, program, permit profile, object), object id, reference, revision, media type, person reference, change origin, file reference, basic type, value kind name, the closed activity word list `ActivityKind`, the context reference `ContextRef` of a workflow run (with `InputName`, `StepName`, `FieldPath`), the decision outcome `Outcome` (with `Reason`, `Pending`), with `ValueProblem` as stable codes; depends on `fs-core-code`, `iri-string` and `unicode-normalization`; the optional feature `serde`, off by default, adds hand-written `Serialize`/`Deserialize` of the checked values that read through their own parsers).

The ONE registry pattern of the FreeSynergy core, layer 0 (std only, no dependency).

1. `Registry<T>`: key -> object behind one trait (`Keyed`). A list has a revision, an entry log (who registered or removed what, and when) and a write rule that is data of the list, not code.
2. `Graph<S>`: the one generic kind graph (several parents, no cycles, bounds as data).
3. `live`: `LiveView<T>` and `ViewSet<K, T>`. A part that needs another owner's object holds a view of it, never a copy: the view follows the owner's positioned updates, refuses a read while it is behind, and tells its subscribers when it changes.

The words `serve` and `start/stop` of a registry are not here: they belong to the connector's serve crate and to the host of each type.

Written with AI help (Claude Sonnet 5.5), named openly. Licence: MIT OR Apache-2.0.
