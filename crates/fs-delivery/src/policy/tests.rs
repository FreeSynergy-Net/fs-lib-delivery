//! The checks of the source repo (fs-maps), against the default rules.
//!
//! Pattern: Table-driven test – one case per rule of the redirect and host policy.

use super::*;

fn checked(url: &str) -> Result<Url, DeliveryCode> {
    check_url(url, &RemoteRules::default())
}

fn followed(from: &Url, to: &Url) -> bool {
    redirect_allowed(from, to, &RemoteRules::default())
}

#[test]
fn a_trailing_dot_is_the_same_host() {
    assert!(checked("https://tile.openstreetmap.org./x.pmtiles").is_err());
    assert!(checked("https://a.tile.osm.org../x.pmtiles").is_err());
    assert!(checked("https://example.org./x.pmtiles").is_ok());
}

#[test]
fn only_a_redirect_on_the_same_host_passes() {
    let url = |u: &str| Url::parse(u).unwrap();
    let from = url("https://example.org/a.pmtiles");
    assert!(followed(&from, &url("https://example.org/b.pmtiles")));
    assert!(followed(&from, &url("https://EXAMPLE.org./b.pmtiles")));
    assert!(!followed(&from, &url("https://other.org/a.pmtiles")));
    assert!(
        !followed(&from, &url("http://example.org/a.pmtiles")),
        "lost TLS"
    );
    let plain = url("http://example.org/a.pmtiles");
    assert!(followed(&plain, &url("https://example.org/a.pmtiles")));
    let other_port = "https://example.org:8443/a.pmtiles";
    assert!(!followed(&from, &url(other_port)));
    assert!(!followed(&plain, &url(other_port)), "not 80 to 443");
    assert!(!followed(&plain, &url("http://example.org:8080/a")));
    let plain_8080 = url("http://example.org:8080/a");
    assert!(!followed(&plain_8080, &url("https://example.org/a")));
    assert!(!followed(&from, &url("https://me:x@example.org/a")));
    let osm = url("https://tile.openstreetmap.org/a");
    assert!(!followed(&osm, &url("https://tile.openstreetmap.org/b")));
}

#[test]
fn a_user_in_the_url_is_refused_without_repeating_it() {
    for url in [
        "https://me:secret@example.org/a",
        "https://secret@example.org/a",
    ] {
        assert_eq!(checked(url).unwrap_err(), DeliveryCode::Userinfo);
    }
    assert!(checked("https://example.org/a?token=secret").is_ok());
}

#[test]
fn what_is_shown_holds_no_credentials() {
    let url = Url::parse("https://me:secret@example.org/a.pmtiles?key=secret#x").unwrap();
    assert_eq!(public_id(&url), "https://example.org/a.pmtiles");
}

#[test]
fn user_agent_rules() {
    let rules = RemoteRules::default();
    for bad in ["", "reqwest/0.13", "curl/8.0", "Fine/1.0\r\nX: y"] {
        assert!(check_user_agent(bad, &rules).is_err(), "{bad:?}");
    }
    assert!(check_user_agent("FreeSynergy-Maps/0.1 (+https://example.org)", &rules).is_ok());
}

#[test]
fn urls() {
    assert!(checked("https://tile.openstreetmap.org/0/0/0.png").is_err());
    assert!(checked("https://a.tile.openstreetmap.org/x").is_err());
    assert!(checked("ftp://example.org/a.pmtiles").is_err());
    assert!(checked("https://example.org/a.pmtiles").is_ok());
}
