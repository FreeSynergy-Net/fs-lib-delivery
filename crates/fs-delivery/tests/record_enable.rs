//! Enabling and aging a record: the record is told, and it refuses.
//!
//! Pattern: Specification – each test is one public promise of the record.

use fs_delivery::{
    Cell, Cells, Checked, DeliveryCode, RemoteRules, SourceRecord, StaleLimit, Status,
};
use fs_kernel_types::{BasicValue, Date, Reference};

fn date(text: &str) -> Date {
    Date::parse(text).unwrap()
}

fn code<T>(result: Result<T, fs_kernel_types::coded::Coded<DeliveryCode>>) -> DeliveryCode {
    match result {
        Ok(_) => panic!("expected a refusal"),
        Err(refused) => refused.code(),
    }
}

const RECORD: &str = r#"
kind = "tile"
endpoint = "https://tiles.example.net/{z}/{x}/{y}.png?lang={lang}"
licence = "CC-BY-4.0"
status = "enabled"
reach = "provider"
credential = "map.example-tiles"
offered = ["header:x-api-key"]
unverified = []

[name]
object = "source.example-tiles"
untagged = "Example tiles"

[name.languages]
de = "Beispielkacheln"

[terms]
cache = "allowed"
offline = "forbidden"
prefetch = "forbidden"
attribution = "© Example"
login = "header:x-api-key"
rate-requests = 2
rate-per-seconds = 1
min-keep-seconds = 604800

[checked]
on = "2026-12-01"
research = "https://example.org/research#1"

[[pages]]
page = "https://example.org/terms"
read-on = "2026-12-01"
"#;

#[test]
fn enabling_is_told_to_the_record_and_it_refuses() {
    let rules = RemoteRules::default();
    let limit = StaleLimit::shipped();
    let open = RECORD
        .replace("status = \"enabled\"", "status = \"unverified\"")
        .replace("unverified = []", "unverified = [\"zoom\"]");
    let mut record = SourceRecord::import(&open, &rules).unwrap();
    assert_eq!(
        code(record.enable(&date("2026-12-15"), &limit)),
        DeliveryCode::RecordUnverified
    );
    assert_eq!(record.status(), Status::Unverified);
    let mut record = record.verified(
        Checked::new(
            date("2026-12-01"),
            Reference::parse("https://example.org/r").unwrap(),
        ),
        &Cells::none().with(Cell::parse("zoom").unwrap()),
    );
    assert_eq!(
        code(record.enable(&date("2029-01-01"), &limit)),
        DeliveryCode::RecordStale
    );
    record.enable(&date("2026-12-15"), &limit).unwrap();
    assert_eq!(record.status(), Status::Enabled);
    assert_eq!(record.age(&date("2026-12-20"), &limit), Status::Enabled);
    assert_eq!(record.age(&date("2029-01-01"), &limit), Status::Disabled);
    record.disable();
    assert_eq!(record.status(), Status::Disabled);
}

#[test]
fn a_record_without_a_credit_or_a_needed_key_slot_is_incomplete() {
    let rules = RemoteRules::default();
    let limit = StaleLimit::shipped();
    let base = RECORD.replace("status = \"enabled\"", "status = \"disabled\"");
    let no_credit = base.replace("attribution = \"© Example\"", "");
    let mut record = SourceRecord::import(&no_credit, &rules).unwrap();
    assert_eq!(
        code(record.enable(&date("2026-12-15"), &limit)),
        DeliveryCode::RecordIncomplete
    );
    let no_slot = base.replace("credential = \"map.example-tiles\"", "");
    let mut record = SourceRecord::import(&no_slot, &rules).unwrap();
    assert_eq!(
        code(record.enable(&date("2026-12-15"), &limit)),
        DeliveryCode::RecordIncomplete
    );
}
