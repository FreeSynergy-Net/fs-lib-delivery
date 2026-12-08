//! The conformance kit of [`Sourced`], on the shared frame `fs-conformance`. Feature `conformance`; test equipment,
//! never in a shipped program.
//!
//! Pattern: Strategy – one rule object per promise of the trait; every implementor runs it, and mutants prove that
//! each rule can fail.

mod code;
mod sourced;

pub use code::DeliveryKitCode;
pub use sourced::{SourcedFixture, SourcedSuite, check_sourced};
