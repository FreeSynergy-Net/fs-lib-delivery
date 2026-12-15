//! The shape of the source record: what the compiler and the names promise before any body exists (SC-2).
//!
//! Pattern: Specification – each test is one promise of the interface; none calls a `todo!()` body.

use std::collections::HashSet;

use fs_delivery::{
    Cells, Checked, CreditSurface, Credits, DeliveryCode, Recorded, SourceRecord, Sourced,
    StaleLimitValues, Staleness, Status,
};
use fs_kernel_types::coded::ErrorCode;

fn send_sync<T: Send + Sync>() {}

#[test]
fn the_record_and_its_ports_are_object_safe_and_thread_safe() {
    send_sync::<SourceRecord>();
    send_sync::<Checked>();
    send_sync::<Credits>();
    send_sync::<Cells>();
    let _: Option<&dyn Recorded> = None;
    let _: Option<&dyn CreditSurface> = None;
    // A record is a source: it can stand wherever a `Sourced` is asked for.
    let _: Option<&dyn Sourced> = None::<&SourceRecord>.map(|r| r as &dyn Sourced);
}

#[test]
fn a_new_record_is_unverified_and_the_stale_values_are_plain_data() {
    assert_eq!(Status::default(), Status::Unverified);
    let values = StaleLimitValues {
        warn_after: 365,
        disable_after: 456,
    };
    assert!(values.warn_after < values.disable_after);
    assert_ne!(Staleness::Fresh, Staleness::Expired);
}

#[test]
fn every_code_has_a_name_of_its_own() {
    let names: Vec<_> = DeliveryCode::ALL.iter().map(|c| c.as_str()).collect();
    assert_eq!(names.len(), names.iter().collect::<HashSet<_>>().len());
    for name in [
        "record-unverified",
        "record-stale",
        "secret-in-query",
        "credential-slot",
        "endpoint-secret",
    ] {
        assert!(names.contains(&name), "{name}");
    }
}

#[cfg(feature = "conformance")]
#[test]
fn the_kit_names_every_rule_of_the_cut() {
    use fs_delivery::kit::{DeliveryKitCode, check_credit_surface, check_source_record};
    let names: Vec<_> = DeliveryKitCode::ALL.iter().map(|c| c.as_str()).collect();
    assert_eq!(names.len(), names.iter().collect::<HashSet<_>>().len());
    // The entry points exist with their shapes.
    let _ = check_source_record;
    let _ = check_credit_surface;
}

#[cfg(feature = "conformance")]
#[test]
fn the_record_suite_has_the_rows_of_the_cut() {
    use fs_delivery::kit::{CreditsSuite, RecordSuite};
    use fs_kernel_types_conformance::Suite;
    let ids: Vec<_> = Suite::<fs_delivery::kit::RecordFixture<'_>>::rules(&RecordSuite)
        .iter()
        .map(|rule| {
            assert!(rule.id().is_well_formed());
            rule.id().as_str()
        })
        .collect();
    for row in [
        "record.endpoint-has-no-secret",
        "record.terms-complete",
        "record.attribution-present",
        "record.licence-resolves",
        "record.credential-is-slot",
        "record.forbidden-host-floor",
        "record.unverified-not-enabled",
        "record.stale",
        "record.secret-not-in-query",
        "record.kind-is-checked-name",
        "record.host-supplied-claims-nothing",
    ] {
        assert!(ids.contains(&row), "{row}");
    }
    let credits: Vec<_> = Suite::<fs_delivery::kit::CreditsFixture<'_>>::rules(&CreditsSuite)
        .iter()
        .map(|rule| {
            assert!(rule.id().is_well_formed());
            rule.id().as_str()
        })
        .collect();
    assert_eq!(credits, ["credits.never-hidden"]);
}
