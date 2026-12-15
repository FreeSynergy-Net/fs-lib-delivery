//! Where the secret of a source goes in a request.
//!
//! Pattern: Value object – data of the source record, checked once (parse, don't validate); the floors are code.

use std::fmt;

use fs_kernel_types::coded::Coded;

use crate::{DeliveryCode, Secret, SourceId};

/// Header names a secret never takes, whatever a source record says.
const FORBIDDEN_HEADERS: &[&str] = &[
    "host",
    "cookie",
    "range",
    "referer",
    "user-agent",
    "content-length",
    "transfer-encoding",
    "connection",
    "forwarded",
];

/// Beginnings of header names a secret never takes.
const FORBIDDEN_PREFIXES: &[&str] = &["proxy-", "sec-", "x-forwarded-"];

/// The longest name of a query parameter.
const PARAM_LENGTH: usize = 64;

/// How a source wants its secret. Decided in one place: `HttpReach::range`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum SecretPlacement {
    /// `Authorization: Bearer <secret>`.
    #[default]
    Bearer,
    /// A named header, e.g. `X-Api-Key`.
    Header(SecretHeader),
    /// `?name=<secret>`, only for sources that accept nothing else.
    Query(SecretParam),
}

/// Pattern: Value object – the name of a header that may carry a secret.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SecretHeader(String);

impl SecretHeader {
    /// Reads a header name (an RFC 9110 token).
    ///
    /// # Errors
    /// `secret-header`: no token, or a name that steers the request itself.
    pub fn parse(wire: &str) -> Result<Self, Coded<DeliveryCode>> {
        let token = |b: u8| b.is_ascii_alphanumeric() || b"!#$%&'*+-.^_`|~".contains(&b);
        let name = wire.to_ascii_lowercase();
        if name.is_empty()
            || !name.bytes().all(token)
            || FORBIDDEN_HEADERS.contains(&name.as_str())
            || FORBIDDEN_PREFIXES.iter().any(|p| name.starts_with(p))
        {
            return Err(Coded::new(DeliveryCode::SecretHeader));
        }
        Ok(Self(name))
    }

    #[cfg(feature = "http")]
    pub(crate) fn as_str(&self) -> &str {
        &self.0
    }
}

/// Pattern: Value object – the name of a query parameter that carries a secret.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SecretParam(String);

impl SecretParam {
    /// Reads a parameter name.
    ///
    /// # Errors
    /// `secret-param`: not 1 to 64 characters of `A-Z a-z 0-9 _ . -`.
    pub fn parse(wire: &str) -> Result<Self, Coded<DeliveryCode>> {
        let plain = |b: u8| b.is_ascii_alphanumeric() || b"_.-".contains(&b);
        if wire.is_empty() || wire.len() > PARAM_LENGTH || !wire.bytes().all(plain) {
            return Err(Coded::new(DeliveryCode::SecretParam));
        }
        Ok(Self(wire.to_owned()))
    }

    #[cfg(feature = "http")]
    pub(crate) fn as_str(&self) -> &str {
        &self.0
    }
}

/// Pattern: Value object – a secret together with where it goes. Made only by [`crate::Terms::key_for`], read only by
/// `HttpReach`.
pub struct SourceKey {
    #[cfg_attr(not(feature = "http"), expect(dead_code))]
    source: SourceId,
    #[cfg_attr(not(feature = "http"), expect(dead_code))]
    secret: Secret,
    #[cfg_attr(not(feature = "http"), expect(dead_code))]
    placement: SecretPlacement,
}

impl SourceKey {
    pub(crate) fn new(source: SourceId, secret: Secret, placement: SecretPlacement) -> Self {
        Self {
            source,
            secret,
            placement,
        }
    }

    /// The source this key was asked for: it goes nowhere else.
    #[cfg(feature = "http")]
    pub(crate) fn source(&self) -> &SourceId {
        &self.source
    }

    #[cfg(feature = "http")]
    pub(crate) fn secret(&self) -> &Secret {
        &self.secret
    }

    #[cfg(feature = "http")]
    pub(crate) fn placement(&self) -> &SecretPlacement {
        &self.placement
    }
}

impl fmt::Debug for SourceKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SourceKey(***)")
    }
}
