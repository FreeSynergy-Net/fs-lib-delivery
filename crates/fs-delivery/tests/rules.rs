//! The public promises: ceilings and floors hold, credentials never show, the shipped catalog is a catalog.
//!
//! Pattern: Specification – each test is one public promise.

use std::time::Duration;

use fs_delivery::{
    Attribution, DeliveryCode, Permission, PlainHttp, Rate, RemoteAddress, RemoteRuleValues,
    RemoteRules, Secret, SourceId, Terms, Use, UserAgent,
};
use fs_kernel_decision::Ruling;

fn values() -> RemoteRuleValues {
    RemoteRuleValues {
        connect: Duration::from_secs(5),
        read: Duration::from_secs(15),
        request: Duration::from_secs(30),
        redirects: 5,
        plain_http: PlainHttp::Allowed,
        forbidden_hosts: Vec::new(),
        generic_agents: Vec::new(),
    }
}

#[test]
fn the_shipped_catalog_is_read_by_the_settings_reader_and_gives_the_default() {
    let text = include_str!("../catalog/settings.toml");
    fs_settings::CatalogFile::parse(text, "fs-delivery").unwrap();
    assert_eq!(
        RemoteRules::default(),
        RemoteRules::within_ceilings(values()).unwrap()
    );
}

#[test]
fn nothing_goes_past_a_ceiling() {
    let past: [fn(&mut RemoteRuleValues); 6] = [
        |v| v.connect = Duration::from_secs(61),
        |v| v.read = Duration::from_secs(121),
        |v| v.request = Duration::from_secs(301),
        |v| v.connect = Duration::ZERO,
        |v| v.redirects = 6,
        |v| v.forbidden_hosts = vec!["not a host".into()],
    ];
    for change in past {
        let mut v = values();
        change(&mut v);
        let error = RemoteRules::within_ceilings(v).unwrap_err();
        assert_eq!(error.code(), DeliveryCode::RulesOutOfRange);
    }
}

#[test]
fn a_profile_adds_to_the_floors_and_never_removes_them() {
    let mut v = values();
    v.forbidden_hosts = vec!["Example.NET.".into()];
    v.generic_agents = vec!["Wget".into()];
    v.plain_http = PlainHttp::Refused;
    let strict = RemoteRules::within_ceilings(v).unwrap();
    let code = |url| RemoteAddress::parse(url, &strict).unwrap_err().code();
    assert_eq!(code("https://a.example.net/x"), DeliveryCode::ForbiddenHost);
    assert_eq!(code("https://tile.osm.org/x"), DeliveryCode::ForbiddenHost);
    assert_eq!(code("http://example.org/x"), DeliveryCode::PlainHttp);
    for agent in ["Wget/1.2", "curl/8.0"] {
        assert!(UserAgent::parse(agent, &strict).is_err(), "{agent}");
    }
    let loose = RemoteAddress::parse("http://example.net/x", &RemoteRules::default()).unwrap();
    assert!(matches!(strict.admit(&loose), Ruling::No(_)));
    assert_eq!(RemoteRules::default().admit(&loose), Ruling::Yes(()));
}

#[test]
fn a_token_shows_nowhere_and_still_tells_two_sources_apart() {
    let rules = RemoteRules::default();
    let one = RemoteAddress::parse("https://example.org/a?token=hunter2", &rules).unwrap();
    let two = RemoteAddress::parse("https://example.org/a?token=other", &rules).unwrap();
    assert_eq!(one.id().to_string(), two.id().to_string());
    assert_ne!(one.id().cache_key(), two.id().cache_key());
    let away = RemoteAddress::parse("https://example.com/a?token=hunter2", &rules).unwrap();
    let refused = rules.follows(&one, &away);
    let broken = RemoteAddress::parse("https://hunter2@example.org/a", &rules).unwrap_err();
    let local = SourceId::local("https://example.org/a?token=hunter2").unwrap_err();
    let secret = Secret::new("hunter2".into());
    let all = format!(
        "{one:?} {:?} {:?} {refused:?} {broken:?} {local:?} {secret:?}",
        one.id(),
        one.id().cache_key()
    );
    assert!(!all.contains("hunter2"), "{all}");
    assert_eq!(format!("{secret:?}"), "***");
}

#[test]
fn terms_allow_only_what_they_say() {
    let terms = Terms::default();
    assert_eq!(terms.allows(Use::Show), Ruling::Yes(()));
    for use_ in [Use::Cache, Use::Offline, Use::Prefetch] {
        assert!(matches!(terms.allows(use_), Ruling::No(_)), "{use_:?}");
    }
    let cache = Terms::new(
        Permission::Allowed,
        Permission::Forbidden,
        Permission::Forbidden,
    )
    .with_attribution(Attribution::new("© someone").unwrap());
    assert_eq!(cache.allows(Use::Cache), Ruling::Yes(()));
    assert!(matches!(cache.allows(Use::Offline), Ruling::No(_)));
    assert_eq!(cache.attribution().unwrap().to_string(), "© someone");
    assert!(Attribution::new(" ").is_err());
    assert!(Rate::new(0, Duration::from_secs(1)).is_err());
    let rate = Rate::new(2, Duration::from_secs(1)).unwrap();
    assert_eq!(rate.pause(), Duration::from_millis(500));
}

#[test]
fn a_keep_time_is_what_the_record_says_and_allows_nothing() {
    assert_eq!(Terms::default().min_keep(), None);
    let week = Duration::from_hours(168);
    let terms = Terms::default().with_min_keep(week);
    assert_eq!(terms.min_keep(), Some(week));
    assert!(matches!(terms.allows(Use::Cache), Ruling::No(_)));
}
