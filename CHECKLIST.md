# Checklist: fs-lib-delivery

What is left to complete this repo.

## Source record (SC-2 interfaces landed on this branch; SC-3 bodies)

- [x] SC-3 (level 2): bodies of `SourceRecord` (`draft`, `with_*`, `verified`, `enable`, `disable`, `age`, `import`, `export`: TOML in and out, an `enabled` record with open cells is refused at import), `Cell`/`Cells`, `Checked::staleness`, `StaleLimit::from_values` and `shipped` (reads `fs.delivery.record.recheck-after-days` / `disable-after-days` from `catalog/settings.toml`), `EndpointTemplate` (parse, slots, `address`), `Placeholder`, `Filling`, `CredentialSlot::parse` (refuses secret shapes), `PlacementsOffered`, `Credits::of`. (2026-12-15, branch unreviewed/sc3-bodies)
- [x] SC-3: kit rows of `check_source_record` (nine: endpoint-has-no-secret, terms-complete, attribution-present, licence-resolves, credential-is-slot, forbidden-host-floor, unverified-not-enabled, stale, secret-not-in-query) with a mutant per rule that makes it fail. (2026-12-15: ten rows incl. kind-is-checked-name, a hostile fixture each in `src/kit/record/tests.rs`)
- [x] SC-3: kit row `credits.never-hidden` of `check_credit_surface` (the attribution floor) with its mutant. (2026-12-15: `src/kit/credits/tests.rs`)
- [ ] SC-3: texts of the new codes (de/en) for the catalog the host shows.
- [ ] The licence of a record resolves by `fs-kernel-license::KnownPolicies`, but `LicenseName` has no public way to list the keys of an expression: ask the interfaces repo for a public `LicenseName::keys()` (or the check parses simple names only until then).
- [x] DEV dependency: `fs-kernel-license` is a git dependency on the interfaces rev 25fb5d99 (it is not served by the registry yet): replace by the registry pin `version = "0.7.0", registry = "freesynergy"` when it is served. (2026-12-15, registry 0.7.1 pin, commit 04c84fd)
- [ ] Mirrors later (advisor N1): keep ONE `endpoint()` now; add an ordered `endpoints()` with `endpoint()` = the first (additive).
- [x] DO NOT land on main while `fs-kernel-license` is a git source (gate row: no git source on main): wait until the interfaces 0.7.1 registry release serves it, then pin it from the registry. (2026-12-15, interfaces 0.7.1 serves it, pinned from the registry)
- [x] RH-1: `Want`, `SourceChain`, `Candidates`, `ChainOrder`, `NextOrFinal`, `Use::Install`/`Clone` (non-exhaustive); `Scope::covers` takes a `&Want`; kit `check_chain` (12 rows) and `check_dimension` (2 rows), a hostile fixture each. (2026-12-15, branch unreviewed/rh1-chain)
- [ ] RH-1: each kind's kit runs `check_dimension` on its dimensions (a value it cannot read is `No`) and reads a `Covered` through `is_yes` or a `match` with a wildcard arm that says no (advisor row 9 moved to the kinds: fs-tiles first).
- [ ] RH-1: the terms row has no cell for `Use::Install` and `Use::Clone`: both are REFUSED until the cell exists (`terms-forbid-install` / `terms-forbid-clone`; kit row `chain.install-clone-refused`). Add `install` / `clone` permissions to `Terms` (data of a package or git-host record) when such a kind comes.
- [ ] RH-1: the gates of the chain (kind, status, scope, terms, reach) are private; open the `Gate` trait if a kind needs a question of its own.
- [ ] RH-1: the note of `ChainOrder` (ids that name no source) is only read from `SourceChain::ignored()`; the host writes it to its log.
- [ ] RH-2: fs-lib-tiles moves `TileChain` onto `SourceChain` + `Candidates::first` (its `InvalidTile` is `Final`); it must also adapt to `SourceRecord::draft(kind, ..)`.
- [ ] The row `licence-resolves` reads simple names only (`LicenseKey::parse` of the whole text) until `LicenseName::keys()` is public.
- [ ] `attribution-present` knows `CC0-1.0` and `Unlicense` as "no credit asked" in code (an SPDX fact); move to the licence table when `fs-kernel-license` serves a "requires attribution" fact.
- [ ] `KEY_PREFIXES` (secret shapes of a slot name) becomes data (settings), the code list stays as the floor (stricter yes, weaker never).
- [ ] `secret_shaped` checks the key prefixes per segment of the name, not only at the start of the whole name.
- [ ] "CC0 / Unlicense ask no credit" belongs to the licence object (`LicenseName` answers whether attribution is required), not to a list in this crate.
- [x] host-supplied record flavour: `SourceRecord::host_supplied`, `Origin`, `Licence::NotStated`, kit row `record.host-supplied-claims-nothing` with a hostile fixture (2026-12-15, branch unreviewed/rh1-chain-c). A link takes terms and reach from the record through `Sourced::terms()` / `Sourced::reach()` (`with_reach` sets it).
- [ ] FULL review + mutation tests of fs-delivery (TLS, credentials, secrets) before V1 (advisor b9, 15.12.).
