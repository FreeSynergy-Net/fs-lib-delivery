//! The conformance kit of [`Sourced`] and of the range read, on the shared frame `fs-conformance`. Feature `conformance`; test equipment,
//! never in a shipped program.
//!
//! Pattern: Strategy – one rule object per promise of the trait; every implementor runs it, and mutants prove that
//! each rule can fail.

mod chain;
mod code;
mod credits;
mod dimension;
#[cfg(feature = "http")]
mod reach;
mod record;
mod sourced;

pub use chain::{Ask, ChainFixture, ChainSubject, ChainSuite, Reply, Scripted, Spec, check_chain};
pub use code::DeliveryKitCode;
pub use credits::{CreditsFixture, CreditsSuite, check_credit_surface};
pub use dimension::{DimensionFixture, DimensionSuite, check_dimension};
#[cfg(feature = "http")]
pub use reach::{ReachFixture, ReachSuite, check_reach};
pub use record::{RecordCase, RecordFixture, RecordSuite, check_source_record};
pub use sourced::{SourcedFixture, SourcedSuite, check_sourced};
