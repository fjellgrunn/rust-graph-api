# Querying an Item snapshot

Supply a trusted [schema](../fixtures/schema.json), an ordered iterable of validated Items
and a per-request visibility function. Accept only the [query](../fixtures/query.json)
from the client. Bound the request body and authenticate it in the host. Never take the
schema, visibility function or source selection from a query.

- Declare each source by key type, with `parents` nearest first. Declare up to 64
  scalar fields. Managed keys, events, aggregates and references stay out of this list.
  An optional `filters` subset controls which fields support exact equality.
- Declare each edge as `children`, `parent` or `ref`. Containment uses one immediate
  step and all ancestor IDs. A reference uses the named entry in `refs` and the
  target's own policy. Unavailable references and denied parents give empty edges.
  A missing or denied root gives JSON null.
- Select a unique list of fields on each node. Use an empty list for identity only.
  Every node returns `key`, `fields` and `edges`. Each edge contains `nodes`
  and `nextOffset`. Selected values must exist and be scalar. Null is an explicit value.
- Only child lists accept `where`, `limit` (1–50, default 10) and `offset` (0–1,000,000).
  Each predicate is null, boolean, a JavaScript safe integer or a nonempty string of
  up to 256 Unicode scalar values. All predicates must match. Boolean true differs
  from numeric one. Apply authorization and filters before paging each parent in input
  order. Sort once by a stable unique key before constructing a snapshot.
- Validate the full request before invoking the policy. Depth defaults to 5 (0–10),
  worst-case work to 500 (1–10,000). Count one root, then each possible parent times
  its edge width. Child lists cost one lookahead row per parent. Single edges cost one.
  Scanning denied and filtered candidates also has an independent per-query ceiling.
  The scan ceiling counts examined keys, including repeated visits and skipped offsets.
  Keep authorization deterministic throughout a query. Cache decisions only for that query.

Read [the expected response](../fixtures/result.json). This is a bounded projection,
not a replacement for a full Item. Preserve the original snapshot when performing writes.
Apply your own timeouts, log redaction, data access policies and payload limits.
Directly loading arbitrary backend rows before authorizing them is unsafe.
