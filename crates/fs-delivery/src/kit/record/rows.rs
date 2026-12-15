//! The ten promises of a record, one function each.
//!
//! Pattern: Specification – each function answers "does this record keep this promise"; the record answers, nobody
//! outside decides for it (Tell, don't ask: the checks read what the objects say about themselves).

use fs_kernel_license::LicenseKey;

use super::RecordFixture;
use crate::{
    CredentialSlot, LoginNeed, RemoteAddress, SourceKindName, SourceRecord, Sourced, Staleness,
    Status,
};

/// The generic part of the record under test.
fn record<'a>(fixture: &'a RecordFixture<'_>) -> &'a SourceRecord {
    fixture.record.record()
}

/// A host of the floor, to see that the rules still refuse it.
const FLOOR_PROBE: &str = "https://tile.openstreetmap.org/0/0/0.png";

pub(super) fn endpoint_has_no_secret(fixture: &RecordFixture<'_>) -> bool {
    record(fixture).endpoint().is_clean()
}

pub(super) fn terms_complete(fixture: &RecordFixture<'_>) -> bool {
    let record = record(fixture);
    let needs_key = matches!(record.terms().login(), LoginNeed::Required(_));
    record.status() != Status::Enabled || needs_key == record.credential().is_some()
}

/// Whether the catalog rules apply to the record under test (a catalogued record, not one the host supplied).
fn catalogued(fixture: &RecordFixture<'_>) -> bool {
    record(fixture).origin().needs_catalog_checks()
}

pub(super) fn attribution_present(fixture: &RecordFixture<'_>) -> bool {
    let record = record(fixture);
    !catalogued(fixture)
        || record.terms().attribution().is_some()
        || record.licence_is_public_domain()
}

pub(super) fn licence_resolves(fixture: &RecordFixture<'_>) -> bool {
    !catalogued(fixture)
        || record(fixture)
            .licence()
            .name()
            .and_then(|name| LicenseKey::parse(name.as_str()).ok())
            .and_then(|key| fixture.case.licences.policy(&key))
            .is_some()
}

pub(super) fn host_supplied_claims_nothing(fixture: &RecordFixture<'_>) -> bool {
    let record = record(fixture);
    catalogued(fixture)
        || (record.licence().name().is_none()
            && !record.licence_is_public_domain()
            && record.checked().is_none()
            && record.pages().pages().next().is_none()
            && record.unverified().is_complete())
}

pub(super) fn credential_is_slot(fixture: &RecordFixture<'_>) -> bool {
    record(fixture)
        .credential()
        .is_none_or(|slot| CredentialSlot::parse(slot.as_str()).is_ok())
}

pub(super) fn forbidden_host_floor(fixture: &RecordFixture<'_>) -> bool {
    let floor_holds = RemoteAddress::parse(FLOOR_PROBE, fixture.case.rules).is_err();
    floor_holds && record(fixture).endpoint().probe(fixture.case.rules).is_ok()
}

pub(super) fn unverified_not_enabled(fixture: &RecordFixture<'_>) -> bool {
    let record = record(fixture);
    !catalogued(fixture)
        || record.status() != Status::Enabled
        || (record.unverified().is_complete() && record.checked().is_some())
}

pub(super) fn stale(fixture: &RecordFixture<'_>) -> bool {
    let record = record(fixture);
    !catalogued(fixture)
        || record.status() != Status::Enabled
        || record.checked().is_none_or(|checked| {
            checked.staleness(&fixture.case.today, &fixture.case.stale) != Staleness::Expired
        })
}

pub(super) fn secret_not_in_query(fixture: &RecordFixture<'_>) -> bool {
    let record = record(fixture);
    match record.terms().login() {
        LoginNeed::Required(chosen) if record.offered().placements().next().is_some() => {
            record.offered().admits(chosen)
        }
        _ => true,
    }
}

pub(super) fn kind_is_checked_name(fixture: &RecordFixture<'_>) -> bool {
    SourceKindName::parse(fixture.record.kind().as_str()).is_ok()
}
