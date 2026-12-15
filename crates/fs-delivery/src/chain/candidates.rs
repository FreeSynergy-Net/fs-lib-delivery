//! The sources that may serve a request, and the ONE loop that asks them.
//!
//! Pattern: Chain of Responsibility – the first answer wins; a failure goes on or stops as its kind says.

use std::future::Future;
use std::sync::Arc;

use crate::{Answered, Failure, NextOrFinal, Recorded, RefusalReason, Refusals};

/// Pattern: Chain of Responsibility – the sources of a chain that may serve one request, in order, and the sources
/// left out with their reasons.
pub struct Candidates<S: ?Sized> {
    usable: Vec<Arc<S>>,
    left_out: Refusals,
}

impl<S: Recorded + ?Sized> Candidates<S> {
    pub(crate) fn new(usable: Vec<Arc<S>>, left_out: Refusals) -> Self {
        Self { usable, left_out }
    }

    /// The sources that will be asked, in order.
    #[must_use]
    pub fn usable(&self) -> &[Arc<S>] {
        &self.usable
    }

    /// The sources left out before any asking, each with its reason.
    #[must_use]
    pub fn left_out(&self) -> &Refusals {
        &self.left_out
    }

    /// The ONE ask loop. `ask` is the async read of ONE kind from ONE source; the first `Ok` wins; a failure whose
    /// kind says `Next` goes on; one that says `Final` stops, and the sources after it are named as stopped. The
    /// answer is a fallback when it does not come from the first usable source. Nothing else happens here: no
    /// fetching of its own, no login, no cache.
    ///
    /// # Errors
    /// [`Refusals`]: every source of the chain, each with one reason.
    pub async fn first<T, E, F, Fut>(self, mut ask: F) -> Result<Answered<T>, Refusals>
    where
        E: Failure,
        F: FnMut(Arc<S>) -> Fut,
        Fut: Future<Output = Result<T, E>>,
    {
        let mut refusals = self.left_out;
        let mut sources = self.usable.into_iter().enumerate();
        while let Some((index, source)) = sources.next() {
            match ask(Arc::clone(&source)).await {
                Ok(value) => {
                    return Ok(Answered {
                        value,
                        by: source.id().clone(),
                        fallback: index > 0,
                    });
                }
                Err(failure) => match failure.verdict() {
                    NextOrFinal::Next(reason) => refusals.push(source.id().clone(), reason),
                    NextOrFinal::Final(reason) => {
                        refusals.push(source.id().clone(), reason);
                        for (_, stopped) in sources {
                            refusals.push(stopped.id().clone(), RefusalReason::Stopped);
                        }
                        return Err(refusals);
                    }
                },
            }
        }
        Err(refusals)
    }
}
