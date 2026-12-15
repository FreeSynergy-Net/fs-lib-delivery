//! Test doubles of the chain kit: a source that is a record with its own scope, and a subject that can be spoiled one
//! way per row.
//!
//! Pattern: Test Double (mutant) – `Mutant` names the one thing the subject does wrong.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use super::{Ask, ChainSubject, Reply, Scripted, Spec};
use crate::kit::record::tests::good;
use crate::{
    Answered, Candidates, ChainOrder, Credential, Reach, Recorded, Refusals, Scope, Secret,
    SourceChain, SourceId, SourceKindName, SourceRecord, Sourced, Status, Terms,
};

/// A vault that counts how often it is asked.
#[derive(Default)]
pub(super) struct Vault(AtomicUsize);

impl Credential for Vault {
    fn attach(&self, _to: &SourceId) -> Option<Secret> {
        self.0.fetch_add(1, Ordering::SeqCst);
        None
    }
}

/// A source made from a spec; with `Mutant::Logs` it asks the vault when its reach is read.
pub(super) struct Fake {
    record: SourceRecord,
    id: SourceId,
    kind: SourceKindName,
    scope: Scope,
    terms: Terms,
    reach: Reach,
    vault: Option<Arc<Vault>>,
}

impl Sourced for Fake {
    fn id(&self) -> &SourceId {
        &self.id
    }

    fn terms(&self) -> &Terms {
        &self.terms
    }

    fn reach(&self) -> Reach {
        if let Some(vault) = &self.vault {
            let _ = vault.attach(&self.id);
        }
        self.reach
    }
}

impl Recorded for Fake {
    fn record(&self) -> &SourceRecord {
        &self.record
    }

    fn kind(&self) -> SourceKindName {
        self.kind.clone()
    }

    fn scope(&self) -> &Scope {
        &self.scope
    }
}

/// The record behind a source: enabled, disabled, or a draft that is `Unverified`.
fn record_in(status: Status) -> SourceRecord {
    let base = good();
    match status {
        Status::Enabled => base,
        Status::Disabled => {
            let mut record = base;
            record.disable();
            record
        }
        Status::Unverified => SourceRecord::draft(
            SourceKindName::parse("tile").unwrap(),
            base.name().clone(),
            base.endpoint().clone(),
            Terms::default(),
            base.licence().name().unwrap().clone(),
        ),
    }
}

/// The one thing a subject does wrong (or `None`: the real chain).
#[derive(Clone, Copy, Debug)]
pub(super) enum Mutant {
    /// The profile order is not applied.
    IgnoresOrder,
    /// The chain does not ask the question named.
    SkipsGate(&'static str),
    /// `Install` and `Clone` pass the terms question like `Show`.
    LaxInstall,
    /// A `Final` goes on like a `Next`.
    FinalGoesOn,
    /// The answer never says fallback.
    NeverFallback,
    /// A left-out source makes the answer a fallback.
    LeftOutMakesFallback,
    /// The refusals lose their last source.
    DropsOne,
    /// A source asks the vault when its reach is read.
    Logs,
}

pub(super) struct Subject {
    pub(super) vault: Arc<Vault>,
    pub(super) mutant: Option<Mutant>,
}

#[async_trait::async_trait(?Send)]
impl ChainSubject for Subject {
    type Source = Fake;

    fn make(&self, spec: Spec) -> Arc<Fake> {
        let vault = matches!(self.mutant, Some(Mutant::Logs)).then(|| Arc::clone(&self.vault));
        Arc::new(Fake {
            record: record_in(spec.status),
            id: spec.id,
            kind: spec.kind,
            scope: spec.scope,
            terms: spec.terms,
            reach: spec.reach,
            vault,
        })
    }

    fn vault_calls(&self) -> usize {
        self.vault.0.load(Ordering::SeqCst)
    }

    fn chain(&self, sources: Vec<Arc<Fake>>, order: ChainOrder) -> SourceChain<Fake> {
        match self.mutant {
            Some(Mutant::IgnoresOrder) => SourceChain::new(sources, ChainOrder::default()),
            Some(Mutant::LaxInstall) => SourceChain::with_lax_terms(sources, order),
            Some(Mutant::SkipsGate(name)) => SourceChain::without_gate(sources, order, name),
            _ => SourceChain::new(sources, order),
        }
    }

    async fn first(
        &self,
        candidates: Candidates<Fake>,
        mut ask: Ask<Fake>,
    ) -> Result<Answered<Reply>, Refusals> {
        let left_out = !candidates.left_out().is_empty();
        match self.mutant {
            Some(Mutant::FinalGoesOn) => {
                let softened: Ask<Fake> = Box::new(move |source| {
                    let answer = ask(source);
                    Box::pin(async move { answer.await.map_err(|_| Scripted::Next) })
                });
                candidates.first(softened).await
            }
            Some(Mutant::NeverFallback) => candidates.first(ask).await.map(|mut a| {
                a.fallback = false;
                a
            }),
            Some(Mutant::LeftOutMakesFallback) => candidates.first(ask).await.map(|mut a| {
                a.fallback |= left_out;
                a
            }),
            Some(Mutant::DropsOne) => candidates.first(ask).await.map_err(Refusals::without_last),
            _ => candidates.first(ask).await,
        }
    }
}
