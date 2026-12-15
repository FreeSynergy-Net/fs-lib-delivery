//! The generic source record.
//!
//! Pattern: Value object + Prototype – everything a catalog entry says about one outside source, as data; a kind of
//! source (tiles, weather, holidays) extends it by holding one and delegating (§7a.3), so the record check is written
//! once. It extends [`Sourced`]: a record IS a source's self-description.

use fs_kernel_license::LicenseName;
use fs_kernel_types::coded::Coded;
use fs_kernel_types::{Date, TextObject};

use crate::{
    Cells, Checked, CredentialSlot, DeliveryCode, EndpointTemplate, PlacementsOffered, Reach,
    RemoteRules, SourceId, SourcePages, Sourced, StaleLimit, Status, Terms,
};

/// Pattern: Template – a thing that carries a [`SourceRecord`]: the record itself and every kind that extends it.
/// The kit `check_source_record` runs on this. Kit: `fs_delivery::kit::check_source_record`.
pub trait Recorded: Sourced {
    /// The generic part of the record.
    fn record(&self) -> &SourceRecord;
}

/// Pattern: Value object + Prototype – one source as a catalog entry. No field holds a secret: the credential is the
/// NAME of a vault slot; the licence is a reference, never a copied text.
#[derive(Clone, Debug)]
pub struct SourceRecord {
    id: SourceId,
    name: TextObject,
    endpoint: EndpointTemplate,
    terms: Terms,
    licence: LicenseName,
    credential: Option<CredentialSlot>,
    offered: PlacementsOffered,
    reach: Reach,
    checked: Option<Checked>,
    pages: SourcePages,
    unverified: Cells,
    status: Status,
}

impl SourceRecord {
    /// A new record: `Unverified`, no credential, no check, no page, nothing offered. Its id is the endpoint's.
    #[must_use]
    pub fn draft(
        name: TextObject,
        endpoint: EndpointTemplate,
        terms: Terms,
        licence: LicenseName,
    ) -> Self {
        let _ = (name, endpoint, terms, licence);
        todo!("SC-3")
    }

    /// The same record asking its key from the vault slot `slot`; `offered` is what the provider accepts. The
    /// chosen placement is the one of `terms().login()`.
    #[must_use]
    pub fn with_credential(self, slot: CredentialSlot, offered: PlacementsOffered) -> Self {
        let _ = (slot, offered);
        todo!("SC-3")
    }

    /// The same record, reached as `reach` (default `Provider`; a file on the device is `Device`).
    #[must_use]
    pub fn with_reach(self, reach: Reach) -> Self {
        let _ = reach;
        todo!("SC-3")
    }

    /// The same record with these cells still unverified (what the research could not read).
    #[must_use]
    pub fn with_unverified(self, cells: Cells) -> Self {
        let _ = cells;
        todo!("SC-3")
    }

    /// The same record with the pages its facts were read from.
    #[must_use]
    pub fn with_pages(self, pages: SourcePages) -> Self {
        let _ = pages;
        todo!("SC-3")
    }

    /// The same record, checked: `checked` is stored, the cells in `verified` are taken out of the open cells.
    #[must_use]
    pub fn verified(self, checked: Checked, verified: &Cells) -> Self {
        let _ = (checked, verified);
        todo!("SC-3")
    }

    /// Tell the record to become `Enabled`.
    ///
    /// # Errors
    /// `record-unverified`: a cell is still open or there is no check; `record-stale`: the check is `Expired` today;
    /// `record-incomplete`: no complete terms row or no attribution where one is asked.
    pub fn enable(&mut self, today: &Date, limit: &StaleLimit) -> Result<(), Coded<DeliveryCode>> {
        let _ = (today, limit);
        todo!("SC-3")
    }

    /// Tell the record to become `Disabled` (a person's choice, or the stale rule). Always works.
    pub fn disable(&mut self) {
        todo!("SC-3")
    }

    /// Tell the record that `today` has come: an `Enabled` record whose check is `Expired` becomes `Disabled`.
    /// Returns the state it is in now.
    pub fn age(&mut self, today: &Date, limit: &StaleLimit) -> Status {
        let _ = (today, limit);
        todo!("SC-3")
    }

    /// The name, in every language.
    #[must_use]
    pub fn name(&self) -> &TextObject {
        &self.name
    }

    /// The address template.
    #[must_use]
    pub fn endpoint(&self) -> &EndpointTemplate {
        &self.endpoint
    }

    /// The licence, by reference.
    #[must_use]
    pub fn licence(&self) -> &LicenseName {
        &self.licence
    }

    /// The vault slot the key comes from, if the source needs one.
    #[must_use]
    pub fn credential(&self) -> Option<&CredentialSlot> {
        self.credential.as_ref()
    }

    /// The placements the provider accepts.
    #[must_use]
    pub fn offered(&self) -> &PlacementsOffered {
        &self.offered
    }

    /// The check that verified the record, if there is one.
    #[must_use]
    pub fn checked(&self) -> Option<&Checked> {
        self.checked.as_ref()
    }

    /// The pages the facts were read from.
    #[must_use]
    pub fn pages(&self) -> &SourcePages {
        &self.pages
    }

    /// The cells that are still unverified.
    #[must_use]
    pub fn unverified(&self) -> &Cells {
        &self.unverified
    }

    /// Whether the record may be used.
    #[must_use]
    pub fn status(&self) -> Status {
        self.status
    }

    /// Reads a record written as TOML (import; the one place text comes in).
    ///
    /// # Errors
    /// The refusals of the parts (`endpoint-*`, `credential-slot`, `attribution`, `licence-name`); `record-wire`: not
    /// the shape of a record, or a secret-shaped value in a cell; a record that says `enabled` with open cells.
    pub fn import(wire: &str, rules: &RemoteRules) -> Result<Self, Coded<DeliveryCode>> {
        let _ = (wire, rules);
        todo!("SC-3")
    }

    /// The record as TOML (export; open format, one file per record).
    #[must_use]
    pub fn export(&self) -> String {
        todo!("SC-3")
    }
}

impl Sourced for SourceRecord {
    fn id(&self) -> &SourceId {
        &self.id
    }

    fn terms(&self) -> &Terms {
        &self.terms
    }

    fn reach(&self) -> Reach {
        self.reach
    }
}

impl Recorded for SourceRecord {
    fn record(&self) -> &SourceRecord {
        self
    }
}
