//! How a failure of one source is read.
//!
//! Pattern: Strategy – each kind says, for ITS error type, whether the next source may try or the chain stops.

use crate::{Reach, ScopeReason, Use};

/// Why a source did not serve, as the person and the log see it. One reason per source. `#[non_exhaustive]`: a new
/// reason is a minor release.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum RefusalReason {
    /// Its scope does not cover the request, for this reason.
    NotCovered(ScopeReason),
    /// Its terms forbid this use.
    TermsForbid(Use),
    /// It is reached farther than the request allows.
    ReachCapped(Reach),
    /// Its record is not verified yet.
    Unverified,
    /// Its record is disabled.
    Disabled,
    /// It needs a login and there is no secret for it.
    LoginMissing,
    /// It did not answer.
    Down,
    /// It answered that it has not the thing.
    NotFound,
    /// It answered something the kind cannot use: a final answer of the kind.
    Invalid,
    /// It is a source of another kind than the one asked for.
    OtherKind,
    /// An earlier source gave a final answer, so this one was not asked.
    Stopped,
}

/// Pattern: Strategy (closed set) – the two things a chain does with a failure. Matched once, in the ask loop.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NextOrFinal {
    /// This source failed; the next one may try.
    Next(RefusalReason),
    /// The answer holds for every source (e.g. the tile is broken): stop.
    Final(RefusalReason),
}

/// Pattern: Strategy – how ONE kind reads a failure of ONE source: try the next one, or stop. Implemented by the
/// error type of each kind.
pub trait Failure {
    /// What the chain does with this failure.
    fn verdict(&self) -> NextOrFinal;
}
