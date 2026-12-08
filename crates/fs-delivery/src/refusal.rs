//! The no of this crate, in the decision standard.
//!
//! Pattern: Result Object – a verdict is a `Ruling` of `fs-kernel-decision`; the reason answers for itself.

use fs_kernel_decision::{ProblemKind, ReasonCode, Ruling, Status, Why};
use fs_kernel_registry::Keyed;

use crate::DeliveryCode;

/// Pattern: Result Object – yes, or no with its [`Refusal`].
pub type Verdict = Ruling<(), Refusal>;

/// Pattern: Value object – why something is not allowed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Refusal(DeliveryCode);

impl Refusal {
    /// The code of this crate, to fail with.
    #[must_use]
    pub fn delivery_code(self) -> DeliveryCode {
        self.0
    }
}

impl Why for Refusal {
    fn kind(&self) -> &'static dyn ProblemKind {
        todo!()
    }

    fn code(&self) -> ReasonCode {
        todo!()
    }
}
