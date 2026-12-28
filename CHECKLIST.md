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
- [ ] 21.12. Build the repository-handler base in the delivery library on the reviewed signatures · scope dimensions, typed request, source record with kind and scope, ordered chain with next-or-final answers per kind, named refusals, chain order as data
- [ ] 21.12. Generic delivery source record · Endpoint template, terms, licence, credential slot, checked date and provenance live in one generic source record; the tile record extends it in the tiles library; weather and holiday sources use the same row
- [ ] 21.12. HTTP client pulls C code · The rustls path of the HTTP client pulls in C code (aws-lc-sys), as the old program did; decide whether accepted (decision needed)
- [ ] 21.12. Install and clone cells of Terms · Both refused until the cell exists
- [ ] 21.12. Kit rows for the generic chain · ten rows: profile order, out-of-scope sources never asked, terms and reach refusals, status refusals, next goes on and final stops, fallback flag, every source listed when none serves, unknown coverage counts as no, no vault calls; plus three added rows (wrong value type counts as no, kind mismatch never asked, fallback counts from first usable source)
- [ ] 21.12. Local format handler reuses scope and chain order · a local handler has no endpoint, terms or reach; the format kind reuses scope and order without remote fields
- [ ] 21.12. Mirrors: endpoints() beside endpoint()
- [ ] 21.12. Parallel mirror racing for package downloads, only if ever needed · evaluate the download crate "down" behind the package reader, not inside the chooser
- [ ] 21.12. Partial coverage is not in the first slice · the coverage answer is marked non-exhaustive now; a partial answer is a later additive step with its own kit row (decided in review, implementation open)
- [ ] 21.12. Public LicenseName::keys() from the interfaces repo · Needed by the library's open card
- [ ] 21.12. Request method and secret placement undefined · The cut gives the HTTP reach no request method and does not say whether a secret goes in a header or a query string; blocks the next step (decision needed)
- [ ] 21.12. Source record gains kind and scope · added in the repository-handler step; if the source record step has not landed, add them there directly
- [ ] 21.12. T1 delivery 538f4c96 landed; next T1b (HttpReach::range + SecretPlacement) and K1 (one TLS provider ring per client) (started)
- [ ] 21.12. Terms have no minimum cache keep time · Terms have no minimum cache keep time
- [ ] 21.12. Texts for the new codes (SC-3)
- [ ] 21.12. Use enum becomes non-exhaustive in a breaking minor release · the purpose enum is plain, so adding install and clone breaks consumers; ship with a "Changed:" changelog line
- [ ] 28.12.2026 MOVE TO THE CORE LINE (card of the maps module move, fs-module-map CHECKLIST H0; ruled 28.12.2026): the maps module and the component `fs-components-map` move to the core family (`fs-core-value` and friends, no `fs-kernel-*` in new parts). This lib is a consumer of the kernel line: its terms and delivery types (today fs-kernel-types 0.2.5, fs-kernel-decision 0.8.6, fs-kernel-registry 0.8.6, fs-kernel-license 0.8.6). The place of the move is the Place of `fs-object-place` (its own small object: the `geo:` URI, RFC 5870; user correction 28.12.2026, not a value of `fs-core-value`); paging is the paging of the host's list read in `fs-core-object` (no domain object); `Zoom`, `Bounds`, `TileCount` and `SourceName` are built on the core `Place` and live in the map module's crate or a small core-family lib (decided in the map card H2), so this lib's types of that kind go there or are rebuilt on the core values in the same wave; no re-export of the old path, no adapter. Consumers to move in the same wave: fs-module-map, fs-components-map. Waits for the repository `fs-object-place`.

