//! The no of this crate, in the decision standard.
//!
//! Pattern: Result Object – a verdict is a `Ruling` of `fs-kernel-decision`; the reason answers for itself.

use fs_kernel_decision::{ProblemKind, ReasonCode, Ruling, Status, Why};
use fs_kernel_registry::Keyed;
use fs_kernel_types::coded::ErrorCode;
use fs_kernel_types::contract_name::CheckedName;

use crate::DeliveryCode;

/// Pattern: Result Object – yes, or no with its [`Refusal`].
pub type Verdict = Ruling<(), Refusal>;

/// Pattern: Value object – why something is not allowed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Refusal(DeliveryCode);

impl Refusal {
    pub(crate) fn new(code: DeliveryCode) -> Self {
        Self(code)
    }

    /// The code of this crate, to fail with.
    #[must_use]
    pub fn delivery_code(self) -> DeliveryCode {
        self.0
    }
}

/// Pattern: Strategy – the one kind of problem a refusal is.
struct Forbidden;

impl Keyed for Forbidden {
    fn key(&self) -> &'static str {
        "forbidden"
    }
}

impl ProblemKind for Forbidden {
    fn status(&self) -> Status {
        const STATUS: Status = Status::fixed(403);
        STATUS
    }
}

/// Used only if a code name ever stopped being a dotted word; a test walks all codes.
const UNNAMED: ReasonCode = ReasonCode::fixed("delivery.refused");

impl Why for Refusal {
    fn kind(&self) -> &'static dyn ProblemKind {
        &Forbidden
    }

    fn code(&self) -> ReasonCode {
        ReasonCode::parse(&format!("delivery.{}", self.0.as_str())).unwrap_or(UNNAMED)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_code_is_a_reason_of_its_own() {
        for &code in DeliveryCode::ALL {
            let reason = Refusal::new(code).code();
            assert_eq!(reason.as_str(), format!("delivery.{}", code.as_str()));
        }
    }
}
