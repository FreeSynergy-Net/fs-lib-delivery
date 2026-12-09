//! The secret rules that are not seen on the wire: errors, logs, `Debug`, id and cache key.
//!
//! Pattern: Test Double (Spy) – a logger that keeps every line.

use std::num::NonZeroU32;
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use rustls::crypto::CryptoProvider;

use super::*;
use crate::loopback::Loopback;
use crate::{
    Credential, LoginNeed, PlainHttp, RemoteRuleValues, RemoteRules, Secret, SecretHeader,
    SecretParam, SourceId, Terms, UserAgent,
};

const SECRET: &str = "unit-secret-91c4";

struct Vault;

impl Credential for Vault {
    fn attach(&self, _to: &SourceId) -> Option<Secret> {
        Some(Secret::new(SECRET.into()))
    }
}

struct Spy(Mutex<Vec<String>>);

impl log::Log for Spy {
    fn enabled(&self, _: &log::Metadata<'_>) -> bool {
        true
    }
    fn log(&self, record: &log::Record<'_>) {
        let line = format!("{} {}", record.target(), record.args());
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(line);
    }
    fn flush(&self) {}
}

static SPY: Spy = Spy(Mutex::new(Vec::new()));

fn placements() -> [SecretPlacement; 3] {
    [
        SecretPlacement::Bearer,
        SecretPlacement::Header(SecretHeader::parse("X-Api-Key").unwrap()),
        SecretPlacement::Query(SecretParam::parse("key").unwrap()),
    ]
}

fn key(placement: SecretPlacement, id: &SourceId) -> SourceKey {
    Terms::default()
        .with_login(LoginNeed::Required(placement))
        .key_for(id, &Vault)
        .unwrap()
        .unwrap()
}

fn range() -> ByteRange {
    ByteRange::new(0, NonZeroU32::new(10).unwrap()).unwrap()
}

#[tokio::test]
async fn no_error_log_debug_id_or_cache_key_holds_the_secret() {
    log::set_logger(&SPY).unwrap();
    log::set_max_level(log::LevelFilter::Trace);
    let server = Loopback::start();
    let reach = server.reach();
    let rules = RemoteRules::default();
    let paths = [
        "/exact", "/padded", "/gone", "/whole", "/moved", "/away", "/plain", "/missing",
    ];
    for placement in placements() {
        let mut urls: Vec<_> = paths.iter().map(|p| server.https(p)).collect();
        // Nobody listens there, and the plain one is refused before it is asked.
        urls.push("https://127.0.0.1:1/never".into());
        urls.push(server.http("/exact"));
        for url in urls {
            let address = RemoteAddress::parse(&url, &rules).unwrap();
            let (id, filed) = (address.id(), address.id().cache_key());
            let key = key(placement.clone(), &id);
            let answer = reach.range(&address, range(), Some(&key), None).await;
            let said = format!("{answer:?} {address:?} {key:?} {id} {reach:?} {placement:?}");
            assert!(!said.contains(SECRET), "{said}");
            if let Err(error) = answer {
                let error = format!("{error:?}");
                assert!(!error.contains("127.0.0.1"), "{error}");
            }
            assert_eq!(address.id().cache_key(), filed);
            assert_eq!(address.id(), id);
        }
    }
    // The requests did go out: the silence above is not for lack of traffic.
    assert_ne!(server.take(), Vec::<String>::new());
    log::trace!("the spy hears");
    let heard = SPY.0.lock().unwrap_or_else(PoisonError::into_inner);
    assert!(heard.iter().any(|l| l.ends_with("the spy hears")));
    assert!(heard.iter().all(|l| !l.contains(SECRET)), "{heard:#?}");
}

#[tokio::test]
async fn a_header_with_a_secret_is_marked_sensitive() {
    let server = Loopback::start();
    let address = RemoteAddress::parse(&server.https("/exact"), &RemoteRules::default()).unwrap();
    for placement in placements().into_iter().take(2) {
        let key = key(placement, &address.id());
        let request = server
            .reach()
            .request(&address, range(), Some(&key))
            .unwrap();
        assert!(request.headers().values().any(HeaderValue::is_sensitive));
        assert!(!format!("{:?}", request.headers()).contains(SECRET));
    }
}

#[tokio::test]
async fn the_rules_of_the_client_are_asked_again_and_no_process_provider_is_set() {
    let loose = RemoteRules::default();
    let address = RemoteAddress::parse("http://127.0.0.1:1/a", &loose).unwrap();
    let strict = RemoteRules::within_ceilings(RemoteRuleValues {
        connect: Duration::from_secs(5),
        read: Duration::from_secs(5),
        request: Duration::from_secs(5),
        redirects: 0,
        plain_http: PlainHttp::Refused,
        forbidden_hosts: Vec::new(),
        generic_agents: Vec::new(),
    })
    .unwrap();
    let agent = UserAgent::parse("FreeSynergy-test/0.1", &strict).unwrap();
    let reach = HttpReach::new(&strict, &agent).unwrap();
    let error = reach
        .range(&address, range(), None, None)
        .await
        .unwrap_err();
    assert_eq!(error.code(), DeliveryCode::PlainHttp);
    // The client brought its own provider and chose none for the process.
    assert!(CryptoProvider::get_default().is_none());
}
