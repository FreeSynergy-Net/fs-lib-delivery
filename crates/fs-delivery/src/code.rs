//! Why a source or a request is not taken, as codes (ADR 0057).
//!
//! Pattern: Value object – the catalog of this crate behind the shared `ErrorCode` of `fs-types`. No parameter ever
//! holds a text of an address: it may carry a token.

use fs_types::coded::ErrorCode;

/// What is wrong.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum DeliveryCode {
    /// Not an address.
    BadAddress,
    /// A user or a password in the address.
    Userinfo,
    /// Neither `https` nor `http`.
    Scheme,
    /// `http` while the rules ask for TLS.
    PlainHttp,
    /// A host whose usage terms forbid us.
    ForbiddenHost,
    /// A redirect the rules do not follow.
    Redirect,
    /// An empty or library-default User-Agent, or one no header can hold.
    UserAgent,
    /// A rule value past its ceiling.
    RulesOutOfRange,
    /// A local source name that is empty or an address.
    SourceName,
    /// An attribution that is empty or holds control characters.
    Attribution,
    /// A rate of no requests or of no time.
    Rate,
    /// The http client could not be built.
    Client,
    /// The terms of the source forbid keeping a copy.
    TermsForbidCache,
    /// The terms of the source forbid offline use.
    TermsForbidOffline,
    /// The terms of the source forbid loading ahead.
    TermsForbidPrefetch,
}

impl ErrorCode for DeliveryCode {
    const PREFIX: &'static str = "delivery-error-";

    const ALL: &'static [Self] = &[
        Self::BadAddress,
        Self::Userinfo,
        Self::Scheme,
        Self::PlainHttp,
        Self::ForbiddenHost,
        Self::Redirect,
        Self::UserAgent,
        Self::RulesOutOfRange,
        Self::SourceName,
        Self::Attribution,
        Self::Rate,
        Self::Client,
        Self::TermsForbidCache,
        Self::TermsForbidOffline,
        Self::TermsForbidPrefetch,
    ];

    fn as_str(self) -> &'static str {
        match self {
            Self::BadAddress => "bad-address",
            Self::Userinfo => "userinfo",
            Self::Scheme => "scheme",
            Self::PlainHttp => "plain-http",
            Self::ForbiddenHost => "forbidden-host",
            Self::Redirect => "redirect",
            Self::UserAgent => "user-agent",
            Self::RulesOutOfRange => "rules-out-of-range",
            Self::SourceName => "source-name",
            Self::Attribution => "attribution",
            Self::Rate => "rate",
            Self::Client => "client",
            Self::TermsForbidCache => "terms-forbid-cache",
            Self::TermsForbidOffline => "terms-forbid-offline",
            Self::TermsForbidPrefetch => "terms-forbid-prefetch",
        }
    }
}
