//! A record the host supplies claims nothing it has not got.
//!
//! Pattern: Specification – each test is one public promise of `SourceRecord::host_supplied`.

use fs_delivery::{
    Attribution, Cells, Checked, Credits, Licence, Origin, RemoteRules, SourceKindName,
    SourceRecord, Sourced, StaleLimit, Status, Terms,
};
use fs_kernel_types::{BasicValue, Date, ObjectName, Reference, Text, TextObject, Translated};

fn supplied(terms: Terms) -> SourceRecord {
    let name = TextObject::new(
        ObjectName::parse("source.my-tiles").unwrap(),
        Translated::plain(Text::parse("My tiles").unwrap()),
    );
    let endpoint = fs_delivery::EndpointTemplate::parse(
        "https://tiles.example.net/{z}/{x}/{y}.png",
        &RemoteRules::default(),
    )
    .unwrap();
    SourceRecord::host_supplied(
        SourceKindName::parse("tile").unwrap(),
        name,
        endpoint,
        terms,
    )
}

#[test]
fn it_states_no_licence_has_no_check_and_is_usable_at_once() {
    let record = supplied(Terms::default());
    assert_eq!(record.origin(), Origin::HostSupplied);
    assert_eq!(record.licence(), &Licence::NotStated);
    assert!(!record.licence_is_public_domain());
    assert!(record.checked().is_none());
    assert_eq!(record.status(), Status::Enabled);
}

#[test]
fn nobody_can_make_it_look_verified_or_stale() {
    let check = Checked::new(
        Date::parse("2026-12-15").unwrap(),
        Reference::parse("https://example.org/r#1").unwrap(),
    );
    let mut record = supplied(Terms::default()).verified(check, &Cells::none());
    assert!(record.checked().is_none());
    let today = Date::parse("2035-01-01").unwrap();
    assert_eq!(record.age(&today, &StaleLimit::shipped()), Status::Enabled);
    record.disable();
    assert!(record.enable(&today, &StaleLimit::shipped()).is_ok());
}

#[test]
fn the_credit_is_the_one_the_host_gave_and_none_otherwise() {
    let none = supplied(Terms::default());
    assert!(Credits::of(&[&none as &dyn Sourced]).is_empty());
    let given = supplied(Terms::default().with_attribution(Attribution::new("© Me").unwrap()));
    let credits = Credits::of(&[&given as &dyn Sourced]);
    assert_eq!(credits.lines().count(), 1);
}

#[test]
fn it_survives_export_and_import_and_a_file_that_claims_a_licence_is_refused() {
    let record = supplied(Terms::default());
    let wire = record.export();
    assert!(wire.contains("host-supplied") && !wire.contains("licence"));
    let back = SourceRecord::import(&wire, &RemoteRules::default()).unwrap();
    assert_eq!(back.origin(), Origin::HostSupplied);
    assert_eq!(back.status(), Status::Enabled);
    let lying = format!("licence = \"CC0-1.0\"\n{wire}");
    assert!(SourceRecord::import(&lying, &RemoteRules::default()).is_err());
}
