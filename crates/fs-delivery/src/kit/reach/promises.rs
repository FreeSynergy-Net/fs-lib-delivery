//! What each rule of the range read asks.
//!
//! Pattern: Specification – one pure question per promise, to the fixture only.

use std::num::NonZeroU32;

use super::ReachFixture;
use crate::loopback::VERSION;
use crate::{
    ByteRange, Credential, DataVersion, DeliveryCode, LoginNeed, RangeAnswer, RemoteAddress,
    RemoteRules, Secret, SecretHeader, SecretParam, SecretPlacement, SourceId, SourceKey, Terms,
};

/// A made-up secret.
const SECRET: &str = "kit-secret-7f3a";
const ASKED: u32 = 100;

struct Vault;

impl Credential for Vault {
    fn attach(&self, _to: &SourceId) -> Option<Secret> {
        Some(Secret::new(SECRET.into()))
    }
}

/// The three placements, each with the line of a request head that must hold the secret.
fn placements() -> Option<[(SecretPlacement, &'static str); 3]> {
    Some([
        (SecretPlacement::Bearer, "authorization: bearer "),
        (
            SecretPlacement::Header(SecretHeader::parse("X-Api-Key").ok()?),
            "x-api-key: ",
        ),
        (
            SecretPlacement::Query(SecretParam::parse("key").ok()?),
            "get /exact?key=",
        ),
    ])
}

async fn read(
    f: &ReachFixture,
    wire: &str,
    placement: Option<SecretPlacement>,
    expect: Option<&str>,
) -> Result<RangeAnswer, DeliveryCode> {
    let address = RemoteAddress::parse(wire, &RemoteRules::default()).map_err(|e| e.code())?;
    let range = NonZeroU32::new(ASKED)
        .and_then(|length| ByteRange::new(0, length).ok())
        .ok_or(DeliveryCode::Range)?;
    let key: Option<SourceKey> = match placement {
        Some(placement) => Terms::default()
            .with_login(LoginNeed::Required(placement))
            .key_for(&address.id(), &Vault)
            .map_err(|e| e.code())?,
        None => None,
    };
    let expect = expect.and_then(|v| DataVersion::parse(v).ok());
    f.probe
        .read(&address, range, key.as_ref(), expect.as_ref())
        .await
}

fn fails(answer: &Result<RangeAnswer, DeliveryCode>, code: DeliveryCode) -> bool {
    matches!(answer, Err(c) if *c == code)
}

fn exact(answer: &Result<RangeAnswer, DeliveryCode>) -> bool {
    matches!(answer, Ok(a) if a.as_bytes().len() == ASKED as usize)
}

pub(super) async fn never_more_bytes(f: &ReachFixture) -> bool {
    let good = read(f, &f.server.https("/exact"), None, None).await;
    let padded = read(f, &f.server.https("/padded"), None, None).await;
    exact(&good) && fails(&padded, DeliveryCode::TooManyBytes)
}

pub(super) async fn changed_data_is_told(f: &ReachFixture) -> bool {
    let url = f.server.https("/exact");
    let same = read(f, &url, None, Some(VERSION)).await;
    let other = read(f, &url, None, Some("\"v0\"")).await;
    let gone = read(f, &f.server.https("/gone"), None, None).await;
    exact(&same)
        && fails(&other, DeliveryCode::SourceModified)
        && fails(&gone, DeliveryCode::SourceModified)
}

pub(super) async fn whole_is_unsupported(f: &ReachFixture) -> bool {
    let whole = read(f, &f.server.https("/whole"), None, None).await;
    fails(&whole, DeliveryCode::RangeUnsupported)
}

pub(super) async fn secret_needs_tls(f: &ReachFixture) -> bool {
    let Some(placements) = placements() else {
        return false;
    };
    for (placement, _) in placements {
        let answer = read(f, &f.server.http("/exact"), Some(placement), None).await;
        if !fails(&answer, DeliveryCode::SecretNeedsTls) {
            return false;
        }
    }
    f.server.take().is_empty()
}

pub(super) async fn secret_goes_where_placed(f: &ReachFixture) -> bool {
    let Some(placements) = placements() else {
        return false;
    };
    for (placement, line) in placements {
        let answer = read(f, &f.server.https("/exact"), Some(placement), None).await;
        let seen = f.server.take();
        let [head] = seen.as_slice() else {
            return false;
        };
        let holding: Vec<_> = head.lines().filter(|l| l.contains(SECRET)).collect();
        let placed = matches!(holding.as_slice(), [l] if l.to_ascii_lowercase().starts_with(line));
        if !exact(&answer) || !placed {
            return false;
        }
    }
    true
}

pub(super) async fn redirect_takes_no_secret(f: &ReachFixture) -> bool {
    let Some(placements) = placements() else {
        return false;
    };
    for (placement, _) in placements {
        // On the same host it is followed; a query secret is not on the new address.
        if matches!(placement, SecretPlacement::Query(_)) {
            let answer = read(f, &f.server.https("/moved"), Some(placement.clone()), None).await;
            let seen = f.server.take();
            if !exact(&answer) || seen.len() != 2 || seen[1].contains(SECRET) {
                return false;
            }
        }
        // To another host or off TLS it is not followed: nothing arrives there.
        for path in ["/away", "/plain"] {
            let answer = read(f, &f.server.https(path), Some(placement.clone()), None).await;
            if !fails(&answer, DeliveryCode::Redirect) || f.server.take().len() != 1 {
                return false;
            }
        }
    }
    true
}

pub(super) async fn key_fits_its_source_only(f: &ReachFixture) -> bool {
    let rules = RemoteRules::default();
    let address = |path| RemoteAddress::parse(&f.server.https(path), &rules).ok();
    let (Some(placements), Some(own), Some(other)) =
        (placements(), address("/gone"), address("/exact"))
    else {
        return false;
    };
    let Some(range) = NonZeroU32::new(ASKED).and_then(|n| ByteRange::new(0, n).ok()) else {
        return false;
    };
    for (placement, _) in placements {
        let terms = Terms::default().with_login(LoginNeed::Required(placement));
        let Ok(Some(key)) = terms.key_for(&own.id(), &Vault) else {
            return false;
        };
        let answer = f.probe.read(&other, range, Some(&key), None).await;
        if !fails(&answer, DeliveryCode::KeyForOtherSource) {
            return false;
        }
    }
    f.server.take().is_empty()
}
