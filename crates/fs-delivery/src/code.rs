//! Why a source or a request is not taken, as codes (ADR 0057).
//!
//! Pattern: Value object – the catalog of this crate behind the shared `ErrorCode` of `fs-kernel-types`. No parameter ever
//! holds a text of an address: it may carry a token.

use fs_kernel_types::coded::ErrorCode;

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
    /// The terms of the source carry no cell that allows installing from it.
    TermsForbidInstall,
    /// The terms of the source carry no cell that allows cloning from it.
    TermsForbidClone,
    /// The source needs a login and there is no secret for it.
    LoginMissing,
    /// A secret would go over a connection without TLS.
    SecretNeedsTls,
    /// A header name that may not carry a secret.
    SecretHeader,
    /// A name that is no query parameter.
    SecretParam,
    /// The data of the source changed.
    SourceModified,
    /// The source does not answer with the asked part.
    RangeUnsupported,
    /// The source sent more than was asked.
    TooManyBytes,
    /// The request failed.
    Http,
    /// A byte range past the last number.
    Range,
    /// A key was shown to a source it was not asked for.
    KeyForOtherSource,
    /// A data version no header can hold.
    DataVersion,
    /// An endpoint template that is no address with named slots.
    EndpointTemplate,
    /// A key or token in the query of an endpoint template.
    EndpointSecret,
    /// A cell name that is empty or has a character a name must not have.
    RecordCell,
    /// A vault slot name that is no dotted name, or looks like a secret.
    CredentialSlot,
    /// A limit of zero days, or disabling before the warning.
    StaleLimit,
    /// A record with an open cell or without a check cannot be enabled.
    RecordUnverified,
    /// The check of a record is older than the disabling limit.
    RecordStale,
    /// A record without a complete terms row or a needed attribution.
    RecordIncomplete,
    /// A record text that has not the shape of a record.
    RecordWire,
    /// A licence reference that is not an SPDX expression or is unknown.
    LicenceName,
    /// A key placed in the URL query while the provider also takes a header.
    SecretInQuery,
    /// A source kind name that is no checked registry word.
    SourceKind,
    /// A dimension or reason name that is no checked word.
    ScopeName,
    /// A slot text that is no plain word (empty, too long, a sign of a path or query, or starting with a dot).
    SlotValue,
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
        Self::TermsForbidInstall,
        Self::TermsForbidClone,
        Self::LoginMissing,
        Self::SecretNeedsTls,
        Self::SecretHeader,
        Self::SecretParam,
        Self::SourceModified,
        Self::RangeUnsupported,
        Self::TooManyBytes,
        Self::Http,
        Self::Range,
        Self::KeyForOtherSource,
        Self::DataVersion,
        Self::EndpointTemplate,
        Self::EndpointSecret,
        Self::RecordCell,
        Self::CredentialSlot,
        Self::StaleLimit,
        Self::RecordUnverified,
        Self::RecordStale,
        Self::RecordIncomplete,
        Self::RecordWire,
        Self::LicenceName,
        Self::SecretInQuery,
        Self::SourceKind,
        Self::ScopeName,
        Self::SlotValue,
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
            Self::TermsForbidInstall => "terms-forbid-install",
            Self::TermsForbidClone => "terms-forbid-clone",
            Self::LoginMissing => "login-missing",
            Self::SecretNeedsTls => "secret-needs-tls",
            Self::SecretHeader => "secret-header",
            Self::SecretParam => "secret-param",
            Self::SourceModified => "source-modified",
            Self::RangeUnsupported => "range-unsupported",
            Self::TooManyBytes => "too-many-bytes",
            Self::Http => "http",
            Self::Range => "range",
            Self::KeyForOtherSource => "key-for-other-source",
            Self::DataVersion => "data-version",
            Self::EndpointTemplate => "endpoint-template",
            Self::EndpointSecret => "endpoint-secret",
            Self::RecordCell => "record-cell",
            Self::CredentialSlot => "credential-slot",
            Self::StaleLimit => "stale-limit",
            Self::RecordUnverified => "record-unverified",
            Self::RecordStale => "record-stale",
            Self::RecordIncomplete => "record-incomplete",
            Self::RecordWire => "record-wire",
            Self::LicenceName => "licence-name",
            Self::SecretInQuery => "secret-in-query",
            Self::SourceKind => "source-kind",
            Self::ScopeName => "scope-name",
            Self::SlotValue => "slot-value",
        }
    }
}
