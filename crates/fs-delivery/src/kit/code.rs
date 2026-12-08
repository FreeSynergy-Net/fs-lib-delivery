//! What a rule of the kit reports (ADR 0057).
//!
//! Pattern: Value object – the catalog of the kit behind `ErrorCode`.

use fs_conformance::{Coded, ErrorCode, Verdict};

/// The promise that was broken.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum DeliveryKitCode {
    /// The shown id holds a sign of a user, a query or a fragment.
    Shown,
    /// Two calls gave two answers.
    Unstable,
}

impl ErrorCode for DeliveryKitCode {
    const PREFIX: &'static str = "delivery-kit-error-";

    const ALL: &'static [Self] = &[Self::Shown, Self::Unstable];

    fn as_str(self) -> &'static str {
        match self {
            Self::Shown => "shown",
            Self::Unstable => "unstable",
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
