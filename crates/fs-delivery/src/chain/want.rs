//! What is asked of a chain.
//!
//! Pattern: Value object – one request: the kind of source, the facets for the dimensions, what it is for, and how far
//! it may travel (the privacy switch is TOLD here, never read by the chain from somewhere).

use crate::{Facet, Reach, SourceKindName, Use};

/// Pattern: Value object – a request to a chain.
#[derive(Debug)]
pub struct Want {
    kind: SourceKindName,
    facets: Vec<Facet>,
    usage: Use,
    reach_cap: Reach,
}

impl Want {
    /// A request for sources of `kind`, to be used as `usage`, by sources that are reached no farther than
    /// `reach_cap`.
    #[must_use]
    pub fn new(kind: SourceKindName, usage: Use, reach_cap: Reach) -> Self {
        Self {
            kind,
            facets: Vec::new(),
            usage,
            reach_cap,
        }
    }

    /// The same request with one facet more (a value for one dimension).
    #[must_use]
    pub fn with(mut self, facet: Facet) -> Self {
        self.facets.push(facet);
        self
    }

    /// The kind of source asked for.
    #[must_use]
    pub fn kind(&self) -> &SourceKindName {
        &self.kind
    }

    /// The values for the dimensions of a scope.
    #[must_use]
    pub fn facets(&self) -> &[Facet] {
        &self.facets
    }

    /// What it is for.
    #[must_use]
    pub fn usage(&self) -> Use {
        self.usage
    }

    /// How far a request may travel at most.
    #[must_use]
    pub fn reach_cap(&self) -> Reach {
        self.reach_cap
    }
}
