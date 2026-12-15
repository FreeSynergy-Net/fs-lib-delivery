//! The rules of a [`SourceChain`] (cut `CUT-repository-handler.md`, RH-1; rows of the advisor review RH-0).
//!
//! Pattern: Strategy – each rule is one promise of the chain; every kind runs the same rules with its own sources,
//! made by a [`ChainSubject`]. The ask of the rules is the kit's own (a scripted answer per source): what is checked
//! is the generic part, the candidates, the order, the refusals and the ONE ask loop, never a kind's reader. A
//! mutant per row (`chain/tests.rs`) proves each row can fail.

/// A row from its id and its scenario.
macro_rules! row {
    ($id:literal, $scenario:path) => {
        Box::new($crate::kit::chain::Row {
            id: RuleId::new($id),
            holds: |subject| Box::pin($scenario(subject)),
        })
    };
}

mod fixture;
mod rows;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_fake;

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use async_trait::async_trait;
use fs_kernel_types_conformance::{
    Cx, Options, Report, Rule, RuleId, Suite, SuiteId, Verdict, run,
};

pub use fixture::{Reply, Scripted, Spec};

use super::DeliveryKitCode;
use crate::{Answered, Candidates, ChainOrder, Recorded, Refusals, SourceChain};

/// The ask the rules hand to the loop: the scripted read of one source.
pub type Ask<S> = Box<dyn FnMut(Arc<S>) -> Pin<Box<dyn Future<Output = Result<Reply, Scripted>>>>>;

/// Pattern: Abstract Factory – how a kind makes its sources for the rules, and which chain code runs. The defaults
/// are the real chain; a mutant overrides one of them to show that a row can fail.
#[async_trait(?Send)]
pub trait ChainSubject: 'static {
    /// The source type of the kind (`dyn Recorded`, or the kind's own trait object).
    type Source: Recorded + ?Sized + 'static;

    /// A source that is exactly `spec`: its id, kind, scope, terms, reach and status (`record().status()`).
    fn make(&self, spec: Spec) -> Arc<Self::Source>;

    /// How often the chain or a source it was asked about called the vault (the `Credential` fake of the kind). The
    /// rules expect zero: the chain never logs in.
    fn vault_calls(&self) -> usize;

    /// The chain of `sources` in `order`.
    fn chain(
        &self,
        sources: Vec<Arc<Self::Source>>,
        order: ChainOrder,
    ) -> SourceChain<Self::Source> {
        SourceChain::new(sources, order)
    }

    /// The ask loop over `candidates`.
    async fn first(
        &self,
        candidates: Candidates<Self::Source>,
        ask: Ask<Self::Source>,
    ) -> Result<Answered<Reply>, Refusals> {
        candidates.first(ask).await
    }
}

/// What the suite runs on.
pub struct ChainFixture<'a, C: ChainSubject> {
    /// The kind's way to make sources.
    pub subject: &'a C,
}

/// The suite every chain of every kind runs.
#[derive(Clone, Copy, Debug, Default)]
pub struct ChainSuite;

/// Runs [`ChainSuite`] on the sources `subject` makes. The rules:
/// - `chain.order-respected`: the order of the profile first, the others after by id; an unknown id is told, not used;
/// - `chain.other-kind-not-asked`: a source of another kind is never asked;
/// - `chain.not-enabled-not-asked`: an unverified or disabled source is never asked;
/// - `chain.scope-no-not-asked`: a source whose scope says no is never asked;
/// - `chain.terms-forbid-not-asked`: a source whose terms forbid the use is never asked;
/// - `chain.reach-capped-not-asked`: a source reached farther than the cap is never asked;
/// - `chain.install-clone-refused`: a source whose terms carry no install or clone cell is never asked for `Install` or `Clone`;
/// - `chain.next-goes-on-final-stops`: `Next` goes on, `Final` stops at once;
/// - `chain.fallback-exact`: a fallback exactly when the answering source is not the first usable one;
/// - `chain.fallback-from-first-usable`: a source left out before the asking does not make a fallback;
/// - `chain.every-source-named`: every source is named in the refusals when nothing serves;
/// - `chain.vault-untouched`: the vault is never asked.
///
/// A kind that brings dimensions also runs [`super::check_dimension`] on each (the failed downcast is `No`).
pub async fn check_chain<C: ChainSubject>(subject: &C) -> Report {
    let mut fixture = ChainFixture { subject };
    run(&ChainSuite, &mut fixture, &Options::default()).await
}

/// One promise: an async scenario that answers whether it held.
struct Row<C: ChainSubject> {
    id: RuleId,
    holds: for<'a> fn(&'a C) -> Pin<Box<dyn Future<Output = bool> + 'a>>,
}

#[async_trait(?Send)]
impl<'a, C: ChainSubject> Rule<ChainFixture<'a, C>> for Row<C> {
    fn id(&self) -> RuleId {
        self.id
    }

    async fn check(&self, fixture: &mut ChainFixture<'a, C>, _cx: &Cx) -> Verdict {
        DeliveryKitCode::Chain.unless((self.holds)(fixture.subject).await)
    }
}

impl<'a, C: ChainSubject> Suite<ChainFixture<'a, C>> for ChainSuite {
    fn id(&self) -> SuiteId {
        SuiteId::new("delivery.chain")
    }

    fn rules(&self) -> Vec<Box<dyn Rule<ChainFixture<'a, C>>>> {
        rows::all()
    }
}
