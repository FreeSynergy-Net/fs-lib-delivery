//! Records that break a promise, made only for tests: the type cannot make them any other way.
//!
//! Pattern: Test Double (mutant) – each function spoils one field of a good record so the kit row on it can be shown to
//! fail.

use super::{CredentialSlot, EndpointTemplate, SourceKindName, SourceRecord};

/// The record holds an endpoint that skipped `parse`.
pub(crate) fn raw_endpoint(mut record: SourceRecord, wire: &str) -> SourceRecord {
    record.endpoint = EndpointTemplate::unchecked(wire, record.id.clone());
    record
}

/// The record holds a credential that is no slot name.
pub(crate) fn raw_credential(mut record: SourceRecord, text: &str) -> SourceRecord {
    record.credential = Some(CredentialSlot::unchecked(text));
    record
}

/// The record says a kind that is no checked name.
pub(crate) fn raw_kind(mut record: SourceRecord, text: &str) -> SourceRecord {
    record.kind = SourceKindName::unchecked(text);
    record
}

/// The record without its check.
pub(crate) fn without_check(mut record: SourceRecord) -> SourceRecord {
    record.checked = None;
    record
}

/// The record without the slot it needs.
pub(crate) fn without_credential(mut record: SourceRecord) -> SourceRecord {
    record.credential = None;
    record
}

/// The record says it was supplied by the host while it still claims a licence and a check (the old, false way).
pub(crate) fn marked_host_supplied(mut record: SourceRecord) -> SourceRecord {
    record.origin = super::Origin::HostSupplied;
    record
}
