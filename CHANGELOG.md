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
- Source record, interfaces only (SC-2, bodies `todo!()` until SC-3): `SourceRecord` (extends `Sourced` through `Recorded`),
  `EndpointTemplate`, `CredentialSlot`, `PlacementsOffered`, `Checked`, `SourcePages`, `StaleLimit`, `Status`, `Cells`,
  `Credits` and the port `CreditSurface`; kit `check_source_record` and `check_credit_surface`; new codes; settings
  `fs.delivery.record.*` (the stale limits as data).
