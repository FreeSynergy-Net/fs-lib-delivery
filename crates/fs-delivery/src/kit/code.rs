//! What a rule of the kit reports (ADR 0057).
//!
//! Pattern: Value object – the catalog of the kit behind `ErrorCode`.

use fs_kernel_types_conformance::{Coded, ErrorCode, Verdict};

/// The promise that was broken.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum DeliveryKitCode {
    /// The shown id holds a sign of a user, a query or a fragment.
    Shown,
    /// Two calls gave two answers.
    Unstable,
    /// More bytes than asked, or not the asked ones.
    Bytes,
    /// A bad answer of a server was not told as what it is.
    Answer,
    /// A secret went without TLS.
    Tls,
    /// A secret was not where the source wants it, or also elsewhere.
    Placement,
    /// A redirect took a secret along.
    Redirect,
    /// An endpoint holds a secret or an address the rules refuse.
    Endpoint,
    /// A terms row is incomplete on a record that is enabled.
    Terms,
    /// An attribution is missing on a record, or a viewer hides one.
    Credit,
    /// A licence reference that does not resolve.
    Licence,
    /// A credential that is not a slot name.
    Slot,
    /// A record or a profile edit got past a forbidden-host floor.
    Floor,
    /// A record with open cells is enabled.
    Unverified,
    /// A record whose check is past the limit is still enabled.
    Stale,
    /// A key goes in the URL query while a header is offered.
    Query,
    /// The kind of a record is no checked registry name.
    Kind,
    /// A chain asked a source it must not ask, asked in the wrong order, or dropped a refusal.
    Chain,
    /// A dimension said yes to a value it cannot read.
    Dimension,
    /// A record the host supplied reports a licence or a check it does not have.
    Origin,
}

impl ErrorCode for DeliveryKitCode {
    const PREFIX: &'static str = "delivery-kit-error-";

    const ALL: &'static [Self] = &[
        Self::Shown,
        Self::Unstable,
        Self::Bytes,
        Self::Answer,
        Self::Tls,
        Self::Placement,
        Self::Redirect,
        Self::Endpoint,
        Self::Terms,
        Self::Credit,
        Self::Licence,
        Self::Slot,
        Self::Floor,
        Self::Unverified,
        Self::Stale,
        Self::Query,
        Self::Kind,
        Self::Chain,
        Self::Dimension,
        Self::Origin,
    ];

    fn as_str(self) -> &'static str {
        match self {
            Self::Shown => "shown",
            Self::Unstable => "unstable",
            Self::Bytes => "bytes",
            Self::Answer => "answer",
            Self::Tls => "tls",
            Self::Placement => "placement",
            Self::Redirect => "redirect",
            Self::Endpoint => "endpoint",
            Self::Terms => "terms",
            Self::Credit => "credit",
            Self::Licence => "licence",
            Self::Slot => "slot",
            Self::Floor => "floor",
            Self::Unverified => "unverified",
            Self::Stale => "stale",
            Self::Query => "query",
            Self::Kind => "kind",
            Self::Chain => "chain",
            Self::Dimension => "dimension",
            Self::Origin => "origin",
        }
    }
}

impl DeliveryKitCode {
    /// Pass when the promise holds, else this code.
    pub(super) fn unless(self, holds: bool) -> Verdict {
        if holds {
            Verdict::Pass
        } else {
            Verdict::Fail(Coded::new(self).erase())
        }
    }
}
