//! What a chain answers: the answer, or why nobody gave one.
//!
//! Pattern: Result Object – an answer names who gave it; a refusal names every source with one reason.

use crate::{RefusalReason, SourceId};

/// Pattern: Result Object – the value and where it came from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Answered<T> {
    /// What the source gave.
    pub value: T,
    /// The source that gave it (the credit goes to this one).
    pub by: SourceId,
    /// True when the answering source is not the FIRST USABLE one: an earlier usable source was asked and failed. A
    /// source left out before the asking (its scope, terms, reach or status said no) does not count, so a viewer
    /// does not mark every tile that a source of a smaller scope could not give.
    pub fallback: bool,
}

/// Pattern: Result Object – why nothing served: every source of the chain is named with one reason, none dropped.
/// The sources left out before the asking come first, then the ones that failed, in the order they were asked, then
/// the ones a final answer stopped.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Refusals(Vec<(SourceId, RefusalReason)>);

impl Refusals {
    /// Every source with its reason.
    pub fn iter(&self) -> impl Iterator<Item = (&SourceId, &RefusalReason)> {
        self.0.iter().map(|(id, reason)| (id, reason))
    }

    /// The reason `id` was refused for, if it is named.
    #[must_use]
    pub fn reason_of(&self, id: &SourceId) -> Option<&RefusalReason> {
        self.iter().find(|(named, _)| *named == id).map(|(_, r)| r)
    }

    /// How many sources are named.
    #[must_use]
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// Whether no source is named.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub(crate) fn push(&mut self, id: SourceId, reason: RefusalReason) {
        self.0.push((id, reason));
    }

    /// Without the last one: a spoiled answer, for the kit's mutants only.
    #[cfg(all(test, feature = "conformance"))]
    pub(crate) fn without_last(mut self) -> Self {
        self.0.pop();
        self
    }
}
