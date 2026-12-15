# fs-lib-delivery

Outside sources and what they allow, for FreeSynergy programs. Built with help from Claude (AI).

## Deutsch

Eine kleine Bibliothek: wer eine Quelle ist (ohne Zugangsdaten), was sie erlaubt (zwischenspeichern, offline,
vorausladen), und die Regeln für Anfragen ins Netz. Noch nicht veröffentlicht.

## English

A small library: who a source is (without credentials), what it allows (cache, offline, prefetch), and the rules
of a remote request. Not released yet.

## For developers

- Crate `fs-delivery`. Licence: MIT OR Apache-2.0.
- Feature `http`: `HttpReach` and its range read. A secret goes only over `https`, only where the source record says
  (bearer, a named header, a query parameter), and never into an id, cache key, error, `Debug` or log line.

## TLS

One crypto provider, `aws-lc-rs`, set on each client; the crate never sets a process-wide default. This is a named
exception to "pure Rust" (ADR 0032): `aws-lc-sys` is a C library and needs cmake or a C toolchain for every target.
Why this one: it is the provider rustls supports (`ring` is marked deprecated since 0.23.48) and it offers a
post-quantum key exchange (X25519MLKEM768), first in the list. iOS is not built by us yet. To be swapped for a
pure-Rust provider when one is audited and has ML-KEM.

## Secrets in memory

Wiped when dropped: our `Secret` and the bearer text we build. Not wiped: the copies of the transport (the header
value, the address with a query secret, the buffers of the http and TLS libraries).

## The chain of sources

`SourceChain` is the generic part every kind of source shares (tiles, icon sets, packages, git hosts, formats, text
packs): `candidates(&want)` names the sources that may serve a `Want` (kind, enabled, scope, terms, reach cap) and why
every other one may not; `Candidates::first(ask)` is the one ask loop (the kind hands its async read; `Next` goes on,
`Final` stops). The chain never fetches, logs in, caches or asks the vault. `Answered::fallback` is true only when an
earlier USABLE source failed; a source left out by scope, terms, reach or status does not make a fallback. Kits:
`fs_delivery::kit::check_chain` (feature `conformance`) and `check_dimension`.
