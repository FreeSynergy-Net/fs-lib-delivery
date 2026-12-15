//! The questions a chain asks of a source before it asks the source for anything.
//!
//! Pattern: Specification – one gate per question (kind, status, scope, terms, reach); a new question is a new object,
//! the chain keeps its shape. A gate says yes, or no with the reason; it never fetches anything.

use fs_kernel_decision::Ruling;

use crate::{Covered, Reach, Recorded, RefusalReason, Status, Want};

/// Pattern: Specification – one question of the chain about one source.
pub(crate) trait Gate<S: Recorded + ?Sized>: Send + Sync {
    /// Whether `source` may serve `want`; if not, the reason.
    fn admits(&self, source: &S, want: &Want) -> Result<(), RefusalReason>;
}

struct KindGate;
struct StatusGate;
struct ScopeGate;
struct TermsGate;
struct ReachGate;

impl<S: Recorded + ?Sized> Gate<S> for KindGate {
    fn admits(&self, source: &S, want: &Want) -> Result<(), RefusalReason> {
        if source.kind() == *want.kind() {
            Ok(())
        } else {
            Err(RefusalReason::OtherKind)
        }
    }
}

impl<S: Recorded + ?Sized> Gate<S> for StatusGate {
    fn admits(&self, source: &S, _want: &Want) -> Result<(), RefusalReason> {
        match source.record().status() {
            Status::Enabled => Ok(()),
            Status::Unverified => Err(RefusalReason::Unverified),
            Status::Disabled => Err(RefusalReason::Disabled),
        }
    }
}

impl<S: Recorded + ?Sized> Gate<S> for ScopeGate {
    fn admits(&self, source: &S, want: &Want) -> Result<(), RefusalReason> {
        // Exhaustive here, inside the crate that owns `Covered`: a variant added later breaks this build, not a kind.
        match source.scope().covers(want) {
            Covered::Yes => Ok(()),
            Covered::No(reason) => Err(RefusalReason::NotCovered(reason)),
        }
    }
}

impl<S: Recorded + ?Sized> Gate<S> for TermsGate {
    fn admits(&self, source: &S, want: &Want) -> Result<(), RefusalReason> {
        match source.terms().allows(want.usage()) {
            Ruling::Yes(()) => Ok(()),
            _ => Err(RefusalReason::TermsForbid(want.usage())),
        }
    }
}

impl<S: Recorded + ?Sized> Gate<S> for ReachGate {
    fn admits(&self, source: &S, want: &Want) -> Result<(), RefusalReason> {
        let reach: Reach = source.reach();
        if reach <= want.reach_cap() {
            Ok(())
        } else {
            Err(RefusalReason::ReachCapped(reach))
        }
    }
}

/// The gates of every chain, in the order they are asked, each with the name of its question.
fn named<S: Recorded + ?Sized>() -> Vec<(&'static str, Box<dyn Gate<S>>)> {
    vec![
        ("kind", Box::new(KindGate)),
        ("status", Box::new(StatusGate)),
        ("scope", Box::new(ScopeGate)),
        ("terms", Box::new(TermsGate)),
        ("reach", Box::new(ReachGate)),
    ]
}

/// The gates of every chain, in the order they are asked.
pub(crate) fn all<S: Recorded + ?Sized>() -> Vec<Box<dyn Gate<S>>> {
    named().into_iter().map(|(_, gate)| gate).collect()
}

/// The gates of every chain but the one named `skip`: a chain with one question missing, for the kit's mutants.
#[cfg(all(test, feature = "conformance"))]
pub(crate) fn all_but<S: Recorded + ?Sized>(skip: &str) -> Vec<Box<dyn Gate<S>>> {
    named()
        .into_iter()
        .filter(|(name, _)| *name != skip)
        .map(|(_, gate)| gate)
        .collect()
}

/// A terms question that lets `Install` and `Clone` through like `Show`: the mistake the kit row must catch.
#[cfg(all(test, feature = "conformance"))]
struct LaxTermsGate;

#[cfg(all(test, feature = "conformance"))]
impl<S: Recorded + ?Sized> Gate<S> for LaxTermsGate {
    fn admits(&self, source: &S, want: &Want) -> Result<(), RefusalReason> {
        let lax = matches!(want.usage(), crate::Use::Install | crate::Use::Clone);
        let usage = if lax { crate::Use::Show } else { want.usage() };
        match source.terms().allows(usage) {
            Ruling::Yes(()) => Ok(()),
            _ => Err(RefusalReason::TermsForbid(want.usage())),
        }
    }
}

/// The gates of every chain, but with the lax terms question.
#[cfg(all(test, feature = "conformance"))]
pub(crate) fn lax_terms<S: Recorded + ?Sized>() -> Vec<Box<dyn Gate<S>>> {
    let mut gates = all_but("terms");
    gates.push(Box::new(LaxTermsGate));
    gates
}
