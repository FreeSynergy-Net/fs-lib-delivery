//! What the rules of the chain kit are made of: specs of sources, a kit-owned dimension, and the scripted ask.
//!
//! Pattern: Builder – a [`Spec`] is built up by what is wrong or right with the source; the kit's ask answers as the
//! script says, so only the generic part of the chain is under test.

use crate::{
    Covered, Dimension, DimensionName, Facet, FacetValue, Failure, NextOrFinal, Permission, Reach,
    RefusalReason, Scope, ScopeReason, SourceId, SourceKindName, Status, Terms, Use, Want,
};

/// Pattern: Builder – one source the kit asks a kind to make.
pub struct Spec {
    /// Who it is.
    pub id: SourceId,
    /// What sort it is (`tile` unless a row says another).
    pub kind: SourceKindName,
    /// What it serves: everything, or a scope that says no to the kit's facet.
    pub scope: Scope,
    /// What it allows: showing and caching, unless a row says it forbids.
    pub terms: Terms,
    /// How far a request to it travels.
    pub reach: Reach,
    /// Whether it may be used.
    pub status: Status,
}

impl Spec {
    /// An enabled source of kind `tile` named `name`, that serves everything, allows showing and caching, and is
    /// reached on the device.
    ///
    /// # Panics
    /// If `name` is no source name or kind word (the kit's own rows only use letters).
    #[must_use]
    pub fn new(name: &str) -> Self {
        Self {
            id: SourceId::local(name).unwrap_or_else(|_| unreachable!("a plain name")),
            kind: kind("tile"),
            scope: Scope::everything(),
            terms: Terms::new(
                Permission::Allowed,
                Permission::Forbidden,
                Permission::Forbidden,
            ),
            reach: Reach::Device,
            status: Status::Enabled,
        }
    }

    /// Of another sort.
    #[must_use]
    pub fn of_kind(mut self, word: &str) -> Self {
        self.kind = kind(word);
        self
    }

    /// With a scope that says no to the facet of the kit's requests.
    #[must_use]
    pub fn closed(mut self) -> Self {
        self.scope = Scope::everything().with(Box::new(Closed));
        self
    }

    /// With terms that forbid everything but showing.
    #[must_use]
    pub fn forbidding(mut self) -> Self {
        self.terms = Terms::default();
        self
    }

    /// Reached as far as `reach`.
    #[must_use]
    pub fn reached(mut self, reach: Reach) -> Self {
        self.reach = reach;
        self
    }

    /// In the state `status`.
    #[must_use]
    pub fn with_status(mut self, status: Status) -> Self {
        self.status = status;
        self
    }
}

fn kind(word: &str) -> SourceKindName {
    SourceKindName::parse(word).unwrap_or_else(|_| unreachable!("a checked word"))
}

/// The value of the kit's facet.
struct Probe;
impl FacetValue for Probe {}

/// The dimension of the kit: it says no to every facet it can read.
struct Closed;

fn probe_name() -> DimensionName {
    DimensionName::parse("kit-probe").unwrap_or_else(|_| unreachable!("a checked word"))
}

impl Dimension for Closed {
    fn name(&self) -> DimensionName {
        probe_name()
    }

    fn covers(&self, _asked: &Facet) -> Covered {
        Covered::No(
            ScopeReason::parse("kit-closed").unwrap_or_else(|_| unreachable!("a checked word")),
        )
    }
}

/// The request every row starts from: kind `tile`, shown, no farther than `Network`, with the kit's facet.
pub(super) fn want() -> Want {
    Want::new(kind("tile"), Use::Show, Reach::Network)
        .with(Facet::new(probe_name(), Box::new(Probe)))
}

/// What a scripted source answers instead of failing: its own id.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reply(pub SourceId);

/// Pattern: Strategy – the scripted failure of one source: the next may try, or the answer is final.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scripted {
    /// This source is down; go on.
    Next,
    /// The answer holds for every source.
    Final,
}

impl Failure for Scripted {
    fn verdict(&self) -> NextOrFinal {
        match self {
            Self::Next => NextOrFinal::Next(RefusalReason::Down),
            Self::Final => NextOrFinal::Final(RefusalReason::Invalid),
        }
    }
}
