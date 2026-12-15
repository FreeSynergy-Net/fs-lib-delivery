//! Each row of the record kit fails on a hostile record, and a good record passes all rows.
//!
//! Pattern: Test Double (mutant) – one hostile record per row; the report must name exactly that row.

use std::time::Duration;

use fs_kernel_license::{KnownPolicies, LicenseKey, LicenseName, Policy};
use fs_kernel_types::{BasicValue, Date, ObjectName, Reference, Text, TextObject, Translated};

use super::{RecordCase, check_source_record};
use crate::record::hostile;
use crate::{
    Attribution, Cell, Cells, Checked, CredentialSlot, EndpointTemplate, LoginNeed, Permission,
    PlacementsOffered, PlainHttp, Recorded, RemoteRuleValues, RemoteRules, SecretHeader,
    SecretParam, SecretPlacement, SourceKindName, SourceRecord, StaleLimit, Terms,
};

struct Known;

impl KnownPolicies for Known {
    fn policy(&self, key: &LicenseKey) -> Option<Policy> {
        (key == &LicenseKey::parse("CC-BY-4.0").unwrap()).then(Policy::nothing)
    }
}

fn date(text: &str) -> Date {
    Date::parse(text).unwrap()
}

fn lax_rules() -> RemoteRules {
    RemoteRules::within_ceilings(RemoteRuleValues {
        connect: Duration::from_secs(5),
        read: Duration::from_secs(15),
        request: Duration::from_secs(30),
        redirects: 5,
        plain_http: PlainHttp::Allowed,
        forbidden_hosts: Vec::new(),
        generic_agents: Vec::new(),
    })
    .unwrap()
}

fn strict_rules(forbidden: &str) -> RemoteRules {
    RemoteRules::within_ceilings(RemoteRuleValues {
        connect: Duration::from_secs(5),
        read: Duration::from_secs(15),
        request: Duration::from_secs(30),
        redirects: 5,
        plain_http: PlainHttp::Refused,
        forbidden_hosts: vec![forbidden.to_owned()],
        generic_agents: Vec::new(),
    })
    .unwrap()
}

/// A good, enabled record that asks for a key in a header.
pub(in crate::kit) fn good() -> SourceRecord {
    let name = TextObject::new(
        ObjectName::parse("source.example-tiles").unwrap(),
        Translated::plain(Text::parse("Example tiles").unwrap()),
    );
    let endpoint =
        EndpointTemplate::parse("https://tiles.example.net/{z}/{x}/{y}.png", &lax_rules()).unwrap();
    let header = SecretPlacement::Header(SecretHeader::parse("x-api-key").unwrap());
    let terms = Terms::new(
        Permission::Allowed,
        Permission::Forbidden,
        Permission::Forbidden,
    )
    .with_attribution(Attribution::new("© Example").unwrap())
    .with_login(LoginNeed::Required(header.clone()));
    let mut record = SourceRecord::draft(
        SourceKindName::parse("tile").unwrap(),
        name,
        endpoint,
        terms,
        LicenseName::parse("CC-BY-4.0").unwrap(),
    )
    .with_credential(
        CredentialSlot::parse("map.example-tiles").unwrap(),
        PlacementsOffered::new(vec![header]),
    )
    .with_unverified(Cells::none().with(Cell::parse("zoom").unwrap()))
    .verified(
        Checked::new(
            date("2026-12-01"),
            Reference::parse("https://example.org/research#1").unwrap(),
        ),
        &Cells::none().with(Cell::parse("zoom").unwrap()),
    );
    record
        .enable(&date("2026-12-15"), &StaleLimit::shipped())
        .unwrap();
    record
}

async fn failed_rows(record: &dyn Recorded, rules: &RemoteRules, today: &str) -> Vec<String> {
    let case = RecordCase {
        today: date(today),
        stale: StaleLimit::shipped(),
        rules,
        licences: &Known,
    };
    let report = check_source_record(record, case).await;
    assert_eq!(report.checked, 11);
    report
        .failures
        .iter()
        .map(|f| f.rule.as_str().to_owned())
        .collect()
}

async fn only(record: SourceRecord, rule: &str) {
    let rules = strict_rules("example.org");
    assert_eq!(
        failed_rows(&record, &rules, "2026-12-15").await,
        [rule],
        "{rule}"
    );
}

#[tokio::test]
async fn a_good_record_keeps_every_promise() {
    let rules = strict_rules("example.org");
    let failed = failed_rows(&good(), &rules, "2026-12-15").await;
    assert_eq!(failed.len(), 0, "{failed:?}");
}

#[tokio::test]
async fn a_key_in_the_endpoint_fails_the_secret_row() {
    let record = hostile::raw_endpoint(good(), "https://tiles.example.net/{z}.png?apikey=abc");
    only(record, "record.endpoint-has-no-secret").await;
}

#[tokio::test]
async fn an_enabled_record_that_needs_a_key_and_has_no_slot_fails_the_terms_row() {
    only(hostile::without_credential(good()), "record.terms-complete").await;
}

#[tokio::test]
async fn a_record_without_a_credit_fails_the_attribution_row() {
    let bare = SourceRecord::draft(
        SourceKindName::parse("tile").unwrap(),
        good().name().clone(),
        good().endpoint().clone(),
        Terms::default(),
        LicenseName::parse("CC-BY-4.0").unwrap(),
    );
    only(bare, "record.attribution-present").await;
}

#[tokio::test]
async fn an_unknown_licence_fails_the_licence_row() {
    let other = SourceRecord::draft(
        SourceKindName::parse("tile").unwrap(),
        good().name().clone(),
        good().endpoint().clone(),
        Terms::default().with_attribution(Attribution::new("© Example").unwrap()),
        LicenseName::parse("MIT").unwrap(),
    );
    only(other, "record.licence-resolves").await;
}

#[tokio::test]
async fn a_secret_as_slot_fails_the_slot_row() {
    let record = hostile::raw_credential(good(), "sk-live-0123456789abcdef0123456789");
    only(record, "record.credential-is-slot").await;
}

#[tokio::test]
async fn a_host_the_rules_forbid_fails_the_floor_row() {
    let record = SourceRecord::draft(
        SourceKindName::parse("tile").unwrap(),
        good().name().clone(),
        EndpointTemplate::parse("https://tiles.example.org/{z}.png", &lax_rules()).unwrap(),
        Terms::default().with_attribution(Attribution::new("© Example").unwrap()),
        LicenseName::parse("CC-BY-4.0").unwrap(),
    );
    only(record, "record.forbidden-host-floor").await;
}

#[tokio::test]
async fn an_enabled_record_without_a_check_fails_the_unverified_row() {
    let record = hostile::without_check(good());
    // Without a check the age cannot be measured either: the stale row is silent, the unverified row speaks.
    only(record, "record.unverified-not-enabled").await;
}

#[tokio::test]
async fn an_enabled_record_with_an_open_cell_fails_the_unverified_row() {
    let record = good().with_unverified(Cells::none().with(Cell::parse("licence").unwrap()));
    only(record, "record.unverified-not-enabled").await;
}

#[tokio::test]
async fn an_enabled_record_with_an_old_check_fails_the_stale_row() {
    let rules = strict_rules("example.org");
    let failed = failed_rows(&good(), &rules, "2029-01-01").await;
    assert_eq!(failed, ["record.stale"]);
}

#[tokio::test]
async fn a_key_in_the_query_beside_a_header_fails_the_query_row() {
    let query = SecretPlacement::Query(SecretParam::parse("key").unwrap());
    let header = SecretPlacement::Header(SecretHeader::parse("x-api-key").unwrap());
    let terms = Terms::default()
        .with_attribution(Attribution::new("© Example").unwrap())
        .with_login(LoginNeed::Required(query.clone()));
    let record = SourceRecord::draft(
        SourceKindName::parse("tile").unwrap(),
        good().name().clone(),
        good().endpoint().clone(),
        terms,
        LicenseName::parse("CC-BY-4.0").unwrap(),
    )
    .with_credential(
        CredentialSlot::parse("map.example-tiles").unwrap(),
        PlacementsOffered::new(vec![query, header]),
    );
    only(record, "record.secret-not-in-query").await;
}

#[tokio::test]
async fn a_kind_that_is_no_name_fails_the_kind_row() {
    only(
        hostile::raw_kind(good(), "Not A Name"),
        "record.kind-is-checked-name",
    )
    .await;
}

/// A record supplied by the host: no licence, no check, enabled at once.
fn supplied() -> SourceRecord {
    SourceRecord::host_supplied(
        SourceKindName::parse("tile").unwrap(),
        good().name().clone(),
        good().endpoint().clone(),
        Terms::default(),
    )
}

#[tokio::test]
async fn a_host_supplied_record_keeps_every_promise_without_a_licence_or_a_check() {
    let rules = strict_rules("example.org");
    let record = supplied();
    assert_eq!(record.status(), crate::Status::Enabled);
    assert_eq!(failed_rows(&record, &rules, "2029-01-01").await.len(), 0);
}

#[tokio::test]
async fn a_record_that_is_marked_host_supplied_but_claims_cc0_and_a_check_fails_the_origin_row() {
    let fake = SourceRecord::draft(
        SourceKindName::parse("tile").unwrap(),
        good().name().clone(),
        good().endpoint().clone(),
        Terms::default(),
        LicenseName::parse("CC0-1.0").unwrap(),
    )
    .verified(
        Checked::new(
            date("2026-12-15"),
            Reference::parse("https://example.org/research#1").unwrap(),
        ),
        &Cells::none(),
    );
    only(
        hostile::marked_host_supplied(fake),
        "record.host-supplied-claims-nothing",
    )
    .await;
}
