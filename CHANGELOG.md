# Changelog

## 0.0.1 (not released)

- `fs-delivery`, base part: `SourceId` (redacted, with a private cache key), `RemoteAddress`, `Terms`, `Sourced`,
  `RemoteRules` (profile data under `fs.delivery.remote.*`, ceilings and floors in code), `UserAgent`, `Credential`,
  `Secret`, `HttpReach` (feature `http`), conformance kit (feature `conformance`). Usage policy and http client moved
  from fs-maps.
- `HttpReach::range` with `ByteRange`, `RangeAnswer`, `DataVersion` (range read moved from fs-maps); the secret of a
  source: `SecretPlacement`, `SecretHeader`, `SecretParam`, `SourceKey`, `Terms::key_for`,
  `LoginNeed::Required(placement)`; kit `check_reach`.
- TLS with `aws-lc-rs` only, configured per client.
- A `SourceKey` fits the source it was asked for only (`key-for-other-source`); a refused redirect is `redirect`.
- `RangeAnswer::within` (never more bytes than asked, from any transport), `DataVersion::parse` / `as_wire`, code
  `data-version`; a server version that cannot be kept is no version.
- `Terms::with_min_keep` / `min_keep`: the least time a source asks a cached copy to be kept (additive).
- Source record (SC-2 interfaces, SC-3 bodies): `SourceRecord` (extends `Sourced` through `Recorded`),
  `EndpointTemplate`, `CredentialSlot`, `PlacementsOffered`, `Checked`, `SourcePages`, `StaleLimit`, `Status`, `Cells`,
  `Credits` and the port `CreditSurface`; kit `check_source_record` and `check_credit_surface`; new codes; settings
  `fs.delivery.record.*` (the stale limits as data).
- SC-3: bodies of the record, `Cells`, `Checked::staleness`, `StaleLimit` (read from `catalog/settings.toml`), `EndpointTemplate`
  (parse, fill, `probe`, `is_clean`; refuses a key in the query), `Credits::of`, TOML `import` / `export`; the slot value is an
  object, `SlotValue` (a number or a checked text), `Filling::with(slot, SlotValue)` (changed from `u32`); `Rate::requests` /
  `per`; kit rows `record.kind-is-checked-name` and the ten rows of `check_source_record` and the row of
  `check_credit_surface` with a hostile fixture each.
- `Recorded::kind()` and `Recorded::scope()` (default-less); `SourceKindName`, `Scope`, `Dimension`, `DimensionName`, `Covered`,
  `ScopeReason`, `Facet`, `FacetValue` (`Want` and the chain come with RH-1); `SourceRecord::draft` takes the kind first; codes
  `source-kind`, `scope-name`.
- RH-1 (repository handler, chain): `Want` (kind, facets, usage, reach cap told by the caller), `Scope::covers(&Want)`,
  `SourceChain<S: Recorded + ?Sized>` (new, `candidates`, `ignored`), `Candidates` (`first`, the one async ask loop;
  `usable`, `left_out`), `Failure` and `NextOrFinal`, `Answered` (`fallback` counts from the first usable source),
  `Refusals` (every source named), `RefusalReason` (non-exhaustive), `ChainOrder` (unknown ids ignored with a note,
  unnamed sources after, by id); `Facet::downcast`, `Covered::is_yes`; kit `check_chain` (12 rows) and `check_dimension`
  (2 rows: a value a dimension cannot read is `No`). The chain never fetches, logs in, caches or asks the vault.
- Changed: `Use` is `#[non_exhaustive]` and has two new variants, `Install` and `Clone`, which `Terms::allows` REFUSES until a terms cell for them exists (codes `terms-forbid-install`, `terms-forbid-clone`; kit row `chain.install-clone-refused`, now 12 rows) (breaking minor: a `match` over `Use`
  outside this crate needs a wildcard arm). `Scope::covers` takes a `&Want` instead of `&[Facet]`.
