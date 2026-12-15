//! The chain of sources: which sources may serve a request, in which order, and why every other one may not.
//!
//! Pattern: Chain of Responsibility – the generic part of every kind of source (tiles, icon sets, packages, git
//! hosts, formats, text packs). It holds candidates, an order and refusals. It never fetches, never logs in, never
//! caches and never asks the vault: the ask stays with each kind, handed in as a closure (cut
//! `CUT-repository-handler.md`, K3). Kit: `fs_delivery::kit::check_chain`.

mod candidates;
mod failure;
mod gate;
mod order;
mod refusals;
mod source_chain;
mod want;

pub use candidates::Candidates;
pub use failure::{Failure, NextOrFinal, RefusalReason};
pub use order::ChainOrder;
pub use refusals::{Answered, Refusals};
pub use source_chain::SourceChain;
pub use want::Want;
