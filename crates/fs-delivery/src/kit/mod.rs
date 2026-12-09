//! The conformance kit of [`Sourced`] and of the range read, on the shared frame `fs-conformance`. Feature `conformance`; test equipment,
//! never in a shipped program.
//!
//! Pattern: Strategy – one rule object per promise of the trait; every implementor runs it, and mutants prove that
//! each rule can fail.

mod code;
#[cfg(feature = "http")]
mod reach;
mod sourced;

pub use code::DeliveryKitCode;
#[cfg(feature = "http")]
pub use reach::{ReachFixture, ReachSuite, check_reach};
pub use sourced::{SourcedFixture, SourcedSuite, check_sourced};
