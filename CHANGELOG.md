# Changelog

## Unreleased

- Changed (AI-assisted by Claude Sonnet 5.5): the address of our crate repository is the sparse index (`.cargo/config.toml` and the source lines of `Cargo.lock`, nothing else; R5 window).
- Changed (breaking, pre-V1 working version, only lightly tested, may change): minimums raised to the latest 0.8 patch line: fs-kernel-types and its conformance kit 0.2.5, fs-kernel-decision, fs-kernel-registry and fs-kernel-license 0.8.6; the dev-dependency fs-settings 0.15.1 (the lock holds one generation of the types crate).

## 0.0.2 - 23.12.2026

- Changed: the kernel family is the 0.8 one (`fs-kernel-types` 0.2.1, decision and registry 0.8.1, license 0.8.0; pin only).

## 0.0.1 - 15.12.2026

Working version, only lightly tested, may change.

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
- RH-1 K1 (host-supplied records): `SourceRecord::host_supplied(kind, name, endpoint, terms)`: licence `Licence::NotStated` (an explicit
  object, never a made-up licence), no `Checked`, `Enabled` at once, `Origin::HostSupplied`; `verified` leaves it unchanged, `age`
  never disables it, `enable` only asks for a key slot where a key is needed; the credit is the one in `terms` or none (no
  public-domain shortcut). `Origin` (closed set of two: a State with its decision inside its methods), `Licence`; TOML
  `origin = "host-supplied"` (a supplied file must carry no licence and no check). Kit row `record.host-supplied-claims-nothing`
  (11 rows); the rows that need a licence or a check apply to catalogued records only.
- Changed: `SourceRecord::licence()` returns `&Licence` (`.name()` gives the `LicenseName`, if one is stated), not `&LicenseName`.
