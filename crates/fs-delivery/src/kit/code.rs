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
