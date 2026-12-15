//! The bodies of the source record: what each object answers, and what it refuses at the edge.
//!
//! Pattern: Specification – each test is one public promise of the record.

use fs_delivery::{
    Cell, Cells, Checked, CredentialSlot, DeliveryCode, EndpointTemplate, Filling, Placeholder,
    PlacementsOffered, RemoteRules, SecretHeader, SecretParam, SecretPlacement, SlotValue,
    SourceRecord, StaleLimit, StaleLimitValues, Staleness, Status,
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
fn the_shipped_limit_is_read_from_the_settings_declaration() {
    let limit = StaleLimit::shipped();
    let values = StaleLimitValues {
        warn_after: 365,
        disable_after: 456,
    };
    assert_eq!(limit, StaleLimit::from_values(values).unwrap());
}

#[test]
fn a_limit_refuses_zero_and_disabling_before_the_warning() {
    for (warn_after, disable_after) in [(0, 5), (5, 0), (10, 5)] {
        let values = StaleLimitValues {
            warn_after,
            disable_after,
        };
        assert_eq!(
            code(StaleLimit::from_values(values)),
            DeliveryCode::StaleLimit
        );
    }
}

#[test]
fn a_check_knows_its_age() {
    let checked = Checked::new(
        date("2026-01-01"),
        Reference::parse("https://example.org/r").unwrap(),
    );
    let limit = StaleLimit::shipped();
    assert_eq!(
        checked.staleness(&date("2026-06-01"), &limit),
        Staleness::Fresh
    );
    assert_eq!(
        checked.staleness(&date("2027-03-01"), &limit),
        Staleness::Recheck
    );
    assert_eq!(
        checked.staleness(&date("2028-01-01"), &limit),
        Staleness::Expired
    );
    assert_eq!(
        checked.staleness(&date("2025-01-01"), &limit),
        Staleness::Expired
    );
}

#[test]
fn cells_are_names_and_a_set() {
    assert!(Cell::parse("zoom").is_ok());
    for bad in ["", "Zoom", "a b", "-a"] {
        assert_eq!(code(Cell::parse(bad)), DeliveryCode::RecordCell);
    }
    let zoom = Cell::parse("zoom").unwrap();
    let cells = Cells::none().with(zoom.clone()).with(zoom.clone());
    assert_eq!(cells.open().count(), 1);
    assert!(!cells.is_complete());
    assert!(cells.verified(&zoom).is_complete());
}

#[test]
fn an_endpoint_is_parsed_once_and_filled_by_slots() {
    let rules = RemoteRules::default();
    let template =
        EndpointTemplate::parse("https://tiles.example.net/{lang}/{z}.png", &rules).unwrap();
    assert_eq!(template.slots().len(), 2);
    let filling = Filling::empty()
        .with(
            Placeholder::parse("lang").unwrap(),
            SlotValue::text("de").unwrap(),
        )
        .with(Placeholder::parse("z").unwrap(), SlotValue::number(7));
    assert!(template.address(&filling, &rules).is_ok());
    let missing = Filling::empty().with(Placeholder::parse("z").unwrap(), SlotValue::number(7));
    assert_eq!(
        code(template.address(&missing, &rules)),
        DeliveryCode::EndpointTemplate
    );
    let extra = filling.with(Placeholder::parse("y").unwrap(), SlotValue::number(1));
    assert_eq!(
        code(template.address(&extra, &rules)),
        DeliveryCode::EndpointTemplate
    );
    assert!(SlotValue::text("a/b").is_err());
    assert!(SlotValue::text("a?b").is_err());
}

#[test]
fn a_template_that_is_no_template_or_holds_a_key_is_refused() {
    let rules = RemoteRules::default();
    let refused = [
        (
            "https://tiles.example.net/{z",
            DeliveryCode::EndpointTemplate,
        ),
        (
            "https://tiles.example.net/z}",
            DeliveryCode::EndpointTemplate,
        ),
        (
            "https://tiles.example.net/{z}/{z}",
            DeliveryCode::EndpointTemplate,
        ),
        (
            "https://{s}.example.net/{z}",
            DeliveryCode::EndpointTemplate,
        ),
        (
            "https://tiles.example.net/{Z}",
            DeliveryCode::EndpointTemplate,
        ),
        (
            "https://tiles.example.net/{z}?apikey=abc",
            DeliveryCode::EndpointSecret,
        ),
        (
            "https://tiles.example.net/{z}?a=1&Token=abc",
            DeliveryCode::EndpointSecret,
        ),
        (
            "https://tiles.example.net/{z}?v=Zk39dkQ0aa81xx7Pq2LmN4",
            DeliveryCode::EndpointSecret,
        ),
        ("https://u:p@tiles.example.net/{z}", DeliveryCode::Userinfo),
        (
            "https://tile.openstreetmap.org/{z}",
            DeliveryCode::ForbiddenHost,
        ),
    ];
    for (wire, expected) in refused {
        assert_eq!(
            code(EndpointTemplate::parse(wire, &rules)),
            expected,
            "{wire}"
        );
    }
}

#[test]
fn a_credential_is_a_name_never_a_secret() {
    assert!(CredentialSlot::parse("map.ign-fr").is_ok());
    for bad in [
        "sk-live-0123456789abcdef",
        "ghp_0123456789abcdef.x",
        "0123456789abcdef0123456789abcdef",
        "map",
        "Map.Key",
        "map.0123456789abcdef0123456789",
        "map.deadbeefdeadbeef",
    ] {
        assert_eq!(
            code(CredentialSlot::parse(bad)),
            DeliveryCode::CredentialSlot,
            "{bad}"
        );
    }
}

#[test]
fn a_query_is_refused_while_the_provider_offers_a_header() {
    let query = SecretPlacement::Query(SecretParam::parse("key").unwrap());
    let header = SecretPlacement::Header(SecretHeader::parse("x-api-key").unwrap());
    let both = PlacementsOffered::new(vec![query.clone(), header.clone()]);
    assert!(both.offers_header());
    assert!(!both.admits(&query));
    assert!(both.admits(&header));
    let only = PlacementsOffered::new(vec![query.clone()]);
    assert!(only.admits(&query));
    assert!(!only.admits(&SecretPlacement::Bearer));
}

#[test]
fn a_record_is_read_from_toml_and_written_back_the_same() {
    let rules = RemoteRules::default();
    let record = SourceRecord::import(RECORD, &rules).unwrap();
    assert_eq!(record.status(), Status::Enabled);
    let written = record.export();
    assert!(!written.contains("sk-"));
    let again = SourceRecord::import(&written, &rules).unwrap();
    assert_eq!(again.export(), written);
}

#[test]
fn a_record_that_says_enabled_with_an_open_cell_is_refused() {
    let rules = RemoteRules::default();
    let open = RECORD.replace("unverified = []", "unverified = [\"zoom\"]");
    assert_eq!(
        code(SourceRecord::import(&open, &rules)),
        DeliveryCode::RecordUnverified
    );
    let unchecked = RECORD.replace("[checked]", "[not-checked]");
    assert_eq!(
        code(SourceRecord::import(&unchecked, &rules)),
        DeliveryCode::RecordUnverified
    );
    let key = RECORD
        .replace("[terms]", "[terms]\nnote = 1\n")
        .replace("login = \"header:x-api-key\"", "login = \"query:key=abc\"");
    assert_eq!(
        code(SourceRecord::import(&key, &rules)),
        DeliveryCode::RecordWire
    );
    assert_eq!(
        code(SourceRecord::import("kind = ", &rules)),
        DeliveryCode::RecordWire
    );
}

#[test]
fn a_filled_path_keeps_every_literal_segment_of_the_template() {
    let rules = RemoteRules::default();
    let template =
        EndpointTemplate::parse("https://tiles.example.net/v1/{lang}/tiles", &rules).unwrap();
    let slot = || Placeholder::parse("lang").unwrap();
    for hostile in ["..", ".", ".hidden", "%2e%2e", "%2E", "a/b", "..%2f"] {
        assert_eq!(
            code(SlotValue::text(hostile)),
            DeliveryCode::SlotValue,
            "{hostile}"
        );
    }
    let good = Filling::empty().with(slot(), SlotValue::text("a..b").unwrap());
    let shown = template.address(&good, &rules).unwrap().id().to_string();
    assert!(shown.ends_with("/v1/a..b/tiles"), "{shown}");
    let de = Filling::empty().with(slot(), SlotValue::text("de").unwrap());
    let shown = template.address(&de, &rules).unwrap().id().to_string();
    assert!(shown.ends_with("/v1/de/tiles"), "{shown}");
}
