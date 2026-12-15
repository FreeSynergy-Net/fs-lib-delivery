//! The generic source record: what a catalog entry says about one outside source, as data.
//!
//! Pattern: Value object + Prototype – a record with a template parent is one more profile (CLAUDE.md §7a.11); the
//! kinds of source (tiles, weather, holidays) EXTEND [`SourceRecord`] by holding one and delegating, and are
//! checked by the one kit rule set (`fs_delivery::kit::check_source_record`).
//!
//! Bodies: SC-3 of `CUT-map-sources-catalog.md`.

mod cells;
mod checked;
mod credit;
mod defaults;
mod endpoint;
mod export;
mod kind;
mod licence;
mod origin;
mod placement;
mod scope;
mod slot;
mod slot_value;
mod source_record;
mod status;
mod wire;

pub use cells::{Cell, Cells};
pub use checked::{
    Checked, Days, SourcePage, SourcePages, StaleLimit, StaleLimitValues, Staleness,
};
pub use credit::{CreditSurface, Credits};
pub use endpoint::{EndpointTemplate, Filling, Placeholder};
pub use kind::SourceKindName;
pub use licence::Licence;
pub use origin::Origin;
pub use scope::{Covered, Dimension, DimensionName, Facet, FacetValue, Scope, ScopeReason};
pub use slot::{CredentialSlot, PlacementsOffered};
pub use slot_value::SlotValue;
#[cfg(all(test, feature = "conformance"))]
pub(crate) use source_record::hostile;
pub use source_record::{Recorded, SourceRecord};
pub use status::Status;
