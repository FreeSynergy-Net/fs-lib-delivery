//! The chain itself.
//!
//! Pattern: Chain of Responsibility – the generic part. It never fetches, never logs in, never caches, never asks the
//! vault.

use std::sync::Arc;

use super::gate::{self, Gate};
use crate::{Candidates, ChainOrder, Recorded, Refusals, SourceId, Want};

/// Pattern: Chain of Responsibility – the sources of ONE kind, in the order of a chain profile.
pub struct SourceChain<S: Recorded + ?Sized> {
    links: Vec<Arc<S>>,
    order: ChainOrder,
    ignored: Vec<SourceId>,
    gates: Vec<Box<dyn Gate<S>>>,
}

impl<S: Recorded + ?Sized> SourceChain<S> {
    /// A chain of `sources`, in `order` (the ids it names first, the others after by id).
    #[must_use]
    pub fn new(sources: Vec<Arc<S>>, order: ChainOrder) -> Self {
        Self::with_gates(sources, order, gate::all())
    }

    /// The same chain with other gates: a chain with a question missing, for the kit's mutants.
    #[cfg(all(test, feature = "conformance"))]
    pub(crate) fn without_gate(sources: Vec<Arc<S>>, order: ChainOrder, skip: &str) -> Self {
        Self::with_gates(sources, order, gate::all_but(skip))
    }

    /// A chain whose terms question lets `Install` and `Clone` through, for the kit's mutants.
    #[cfg(all(test, feature = "conformance"))]
    pub(crate) fn with_lax_terms(sources: Vec<Arc<S>>, order: ChainOrder) -> Self {
        Self::with_gates(sources, order, gate::lax_terms())
    }

    fn with_gates(sources: Vec<Arc<S>>, order: ChainOrder, gates: Vec<Box<dyn Gate<S>>>) -> Self {
        let (links, ignored) = order.arrange(sources);
        Self {
            links,
            order,
            ignored,
            gates,
        }
    }

    /// The order this chain was made with.
    #[must_use]
    pub fn order(&self) -> &ChainOrder {
        &self.order
    }

    /// The ids of the order that name no source of this chain: the note that they were ignored.
    #[must_use]
    pub fn ignored(&self) -> &[SourceId] {
        &self.ignored
    }

    /// The sources that may serve `want`, in order, and why every other one may not (kind, status, scope, terms,
    /// reach).
    #[must_use]
    pub fn candidates(&self, want: &Want) -> Candidates<S> {
        let mut usable = Vec::new();
        let mut left_out = Refusals::default();
        for link in &self.links {
            let refused = self
                .gates
                .iter()
                .find_map(|gate| gate.admits(link, want).err());
            match refused {
                Some(reason) => left_out.push(link.id().clone(), reason),
                None => usable.push(Arc::clone(link)),
            }
        }
        Candidates::new(usable, left_out)
    }
}
