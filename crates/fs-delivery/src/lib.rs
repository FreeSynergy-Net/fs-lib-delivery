//! Outside sources and what they allow: the shared base of tiles, geo sources and delivery.
//!
//! Pattern: Template – [`Sourced`] is what every source of every sort tells about itself; [`RemoteRules`] is the
//! Specification of a remote request.

#![deny(missing_docs)]

mod address;
mod chain;
mod code;
mod credential;
#[cfg(feature = "conformance")]
pub mod kit;
#[cfg(all(feature = "http", any(test, feature = "conformance")))]
mod loopback;
mod policy;
mod range;
#[cfg(feature = "http")]
mod reach;
mod record;
mod refusal;
mod rules;
mod secret_place;
mod source_id;
mod sourced;
mod terms;
mod user_agent;

pub use address::RemoteAddress;
pub use chain::{
    Answered, Candidates, ChainOrder, Failure, NextOrFinal, RefusalReason, Refusals, SourceChain,
    Want,
};
pub use code::DeliveryCode;
pub use credential::{Credential, Secret};
pub use range::{ByteRange, DataVersion, RangeAnswer};
#[cfg(feature = "http")]
pub use reach::HttpReach;
pub use record::{
    Cell, Cells, Checked, Covered, CredentialSlot, CreditSurface, Credits, Days, Dimension,
    DimensionName, EndpointTemplate, Facet, FacetValue, Filling, Licence, Origin, Placeholder,
    PlacementsOffered, Recorded, Scope, ScopeReason, SlotValue, SourceKindName, SourcePage,
    SourcePages, SourceRecord, StaleLimit, StaleLimitValues, Staleness, Status,
};
pub use refusal::{Refusal, Verdict};
pub use rules::{PlainHttp, RemoteRuleValues, RemoteRules};
pub use secret_place::{SecretHeader, SecretParam, SecretPlacement, SourceKey};
pub use source_id::{CacheKey, SourceId};
pub use sourced::{Reach, Sourced};
pub use terms::{Attribution, LoginNeed, Permission, Rate, Terms, Use};
pub use user_agent::UserAgent;
