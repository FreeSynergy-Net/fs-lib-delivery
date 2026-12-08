//! What every source tells about itself.
//!
//! Pattern: Template – the sorts of sources (tiles, features, routes, bytes) extend this trait.

use crate::{SourceId, Terms};

/// How far a request to a source travels, for the privacy switch. A closed set.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Reach {
    /// It never leaves the device.
    Device,
    /// To members of our group.
    Group,
    /// To a server of our own.
    OwnServer,
    /// To a provider.
    Provider,
    /// To anyone in a network.
    Network,
}

/// Pattern: Template – what every source of every sort tells about itself. Kit: `fs_delivery::kit::check_sourced`
/// (feature `conformance`).
pub trait Sourced: Send + Sync {
    /// Who it is.
    fn id(&self) -> &SourceId;
    /// What it allows; the same on every call.
    fn terms(&self) -> &Terms;
    /// How far a request travels.
    fn reach(&self) -> Reach;
}
