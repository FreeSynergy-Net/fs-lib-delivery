//! The generic source record: what a catalog entry says about one outside source, as data.
//!
//! Pattern: Value object + Prototype – a record with a template parent is one more profile (CLAUDE.md §7a.11); the
//! kinds of source (tiles, weather, holidays) EXTEND [`SourceRecord`] by holding one and delegating, and are
//! checked by the one kit rule set (`fs_delivery::kit::check_source_record`).
//!
//! Interfaces only (SC-2 of `CUT-map-sources-catalog.md`): every body is `todo!()` until SC-3.

#![allow(
    clippy::todo,
    clippy::needless_pass_by_value,
    clippy::unused_self,
    reason = "SC-2 delivers interfaces only: every body is todo!() until SC-3 (CUT-map-sources-catalog.md section 6)"
)]

mod cells;
mod checked;
mod credit;
mod endpoint;
mod slot;
mod source_record;
mod status;

pub use cells::{Cell, Cells};
pub use checked::{
    Checked, Days, SourcePage, SourcePages, StaleLimit, StaleLimitValues, Staleness,
};
pub use credit::{CreditSurface, Credits};
pub use endpoint::{EndpointTemplate, Filling, Placeholder};
pub use slot::{CredentialSlot, PlacementsOffered};
pub use source_record::{Recorded, SourceRecord};
pub use status::Status;
