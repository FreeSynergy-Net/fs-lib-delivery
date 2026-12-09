//! The floors of a secret that need no network.
//!
//! Pattern: Specification – each test is one floor.

use std::num::NonZeroU32;

use fs_delivery::{
    ByteRange, Credential, DeliveryCode, LoginNeed, Secret, SecretHeader, SecretParam,
    SecretPlacement, SourceId, Terms,
};

struct Vault(Option<&'static str>);

impl Credential for Vault {
    fn attach(&self, _to: &SourceId) -> Option<Secret> {
        self.0.map(|s| Secret::new(s.into()))
    }
}

#[test]
fn a_header_that_steers_the_request_never_carries_a_secret() {
    let refused = [
        "Host",
        "cookie",
        "Range",
        "Referer",
        "User-Agent",
        "Content-Length",
        "Transfer-Encoding",
        "CONNECTION",
        "Proxy-Authorization",
        "Sec-Fetch-Mode",
        "Forwarded",
        "X-Forwarded-For",
        "",
        "X Key",
        "X-Key:",
        "X-Key\r\nHost",
        "schlüssel",
    ];
    for name in refused {
        let error = SecretHeader::parse(name).unwrap_err();
        assert_eq!(error.code(), DeliveryCode::SecretHeader, "{name:?}");
    }
    for name in ["X-Api-Key", "Authorization", "apikey"] {
        assert!(SecretHeader::parse(name).is_ok(), "{name}");
    }
}

#[test]
fn a_parameter_name_is_short_and_plain() {
    for name in ["", "a b", "a=b", "a&b", "a#", &"k".repeat(65)] {
        let error = SecretParam::parse(name).unwrap_err();
        assert_eq!(error.code(), DeliveryCode::SecretParam, "{name:?}");
    }
    for name in ["key", "access_token", "v.1-a", &"k".repeat(64)] {
        assert!(SecretParam::parse(name).is_ok(), "{name}");
    }
}

#[test]
fn only_a_source_that_asks_gets_a_key_and_a_missing_one_is_told() {
    let id = SourceId::local("tiles").unwrap();
    let anonymous = Terms::default();
    assert!(anonymous.key_for(&id, &Vault(Some("s"))).unwrap().is_none());

    let asks = Terms::default().with_login(LoginNeed::Required(SecretPlacement::default()));
    assert_eq!(asks.login(), &LoginNeed::Required(SecretPlacement::Bearer));
    let error = asks.key_for(&id, &Vault(None)).unwrap_err();
    assert_eq!(error.code(), DeliveryCode::LoginMissing);

    let key = asks.key_for(&id, &Vault(Some("hidden-value"))).unwrap();
    assert!(!format!("{key:?}").contains("hidden"));
}

#[test]
fn a_range_ends_within_the_numbers() {
    let two = NonZeroU32::new(2).unwrap();
    assert!(ByteRange::new(u64::MAX - 1, two).is_ok());
    let error = ByteRange::new(u64::MAX, two).unwrap_err();
    assert_eq!(error.code(), DeliveryCode::Range);
}
