//! The order of a chain.
//!
//! Pattern: Value object – data of a chain profile (a kind of the base `profile`), never code.

use std::sync::Arc;

use crate::{Recorded, SourceId};

/// Pattern: Value object – the order a chain asks its sources in: the ids named first, in this order; sources not
/// named come after, by id (stable); an id that names no source is ignored and told in a note.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ChainOrder(Vec<SourceId>);

impl ChainOrder {
    /// The order naming `ids`, first to last.
    #[must_use]
    pub fn new(ids: Vec<SourceId>) -> Self {
        Self(ids)
    }

    /// The sources in this order, and the note: the ids that name no source. A source of an id already seen is left
    /// out (an id is one source).
    pub(crate) fn arrange<S: Recorded + ?Sized>(
        &self,
        sources: Vec<Arc<S>>,
    ) -> (Vec<Arc<S>>, Vec<SourceId>) {
        let mut rest: Vec<Option<Arc<S>>> = Vec::new();
        for source in sources {
            if !rest.iter().flatten().any(|seen| seen.id() == source.id()) {
                rest.push(Some(source));
            }
        }
        let mut arranged = Vec::new();
        let mut unknown = Vec::new();
        for id in &self.0 {
            let slot = rest
                .iter_mut()
                .find(|slot| slot.as_ref().is_some_and(|source| source.id() == id));
            match slot.and_then(Option::take) {
                Some(source) => arranged.push(source),
                None if unknown.contains(id) => {}
                None => unknown.push(id.clone()),
            }
        }
        let mut unnamed: Vec<Arc<S>> = rest.into_iter().flatten().collect();
        unnamed.sort_by_cached_key(|source| (source.id().to_string(), source.id().cache_key()));
        arranged.extend(unnamed);
        (arranged, unknown)
    }
}
