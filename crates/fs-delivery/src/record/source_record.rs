//! The generic source record.
//!
//! Pattern: Value object + Prototype – everything a catalog entry says about one outside source, as data; a kind of
//! source (tiles, weather, holidays) extends it by holding one and delegating (§7a.3), so the record check is written
//! once. It extends [`Sourced`]: a record IS a source's self-description.

use fs_kernel_license::LicenseName;
use fs_kernel_types::coded::Coded;
use fs_kernel_types::{Date, TextObject};

use super::kind::SourceKindName;
use super::licence::Licence;
use super::origin::Origin;
use super::scope::Scope;

use crate::{
    Cells, Checked, CredentialSlot, DeliveryCode, EndpointTemplate, LoginNeed, PlacementsOffered,
    Reach, RemoteRules, SourceId, SourcePages, Sourced, StaleLimit, Staleness, Status, Terms,
};

mod host_supplied;
#[cfg(all(test, feature = "conformance"))]
pub(crate) mod hostile;

/// Pattern: Template – a thing that carries a [`SourceRecord`]: the record itself and every kind that extends it.
/// The kit `check_source_record` runs on this. Kit: `fs_delivery::kit::check_source_record`.
pub trait Recorded: Sourced {
    /// The generic part of the record.
    fn record(&self) -> &SourceRecord;

    /// What sort of source this is (`tile`, `icon-set`, ...): every kind says what it is, there is no default.
    fn kind(&self) -> SourceKindName;

    /// What this source can serve; a kind without dimensions returns [`Scope::everything`].
    fn scope(&self) -> &Scope;
}

/// What a record without dimensions covers: everything.
static EVERYTHING: Scope = Scope::everything();

/// Pattern: Value object + Prototype – one source as a catalog entry. No field holds a secret: the credential is the
/// NAME of a vault slot; the licence is a reference, never a copied text.
#[derive(Clone, Debug)]
pub struct SourceRecord {
    id: SourceId,
    kind: SourceKindName,
    name: TextObject,
    endpoint: EndpointTemplate,
    terms: Terms,
    licence: Licence,
    origin: Origin,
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
        kind: SourceKindName,
        name: TextObject,
        endpoint: EndpointTemplate,
        terms: Terms,
        licence: LicenseName,
    ) -> Self {
        Self {
            id: endpoint.id().clone(),
            kind,
            name,
            endpoint,
            terms,
            licence: Licence::Stated(Box::new(licence)),
            origin: Origin::Catalogued,
            credential: None,
            offered: PlacementsOffered::default(),
            reach: Reach::Provider,
            checked: None,
            pages: SourcePages::none(),
            unverified: Cells::none(),
            status: Status::Unverified,
        }
    }

    /// The same record asking its key from the vault slot `slot`; `offered` is what the provider accepts. The
    /// chosen placement is the one of `terms().login()`.
    #[must_use]
    pub fn with_credential(mut self, slot: CredentialSlot, offered: PlacementsOffered) -> Self {
        self.credential = Some(slot);
        self.offered = offered;
        self
    }

    /// The same record, reached as `reach` (default `Provider`; a file on the device is `Device`).
    #[must_use]
    pub fn with_reach(mut self, reach: Reach) -> Self {
        self.reach = reach;
        self
    }

    /// The same record with these cells still unverified (what the research could not read).
    #[must_use]
    pub fn with_unverified(mut self, cells: Cells) -> Self {
        self.unverified = cells;
        self
    }

    /// The same record with the pages its facts were read from.
    #[must_use]
    pub fn with_pages(mut self, pages: SourcePages) -> Self {
        self.pages = pages;
        self
    }

    /// The same record, checked: `checked` is stored, the cells in `verified` are taken out of the open cells.
    #[must_use]
    pub fn verified(mut self, checked: Checked, verified: &Cells) -> Self {
        if !self.origin.needs_catalog_checks() {
            // A record the host supplied is never shown as verified: nobody checked it.
            return self;
        }
        self.checked = Some(checked);
        for cell in verified.open() {
            self.unverified = std::mem::take(&mut self.unverified).verified(cell);
        }
        self
    }

    /// Tell the record to become `Enabled`.
    ///
    /// # Errors
    /// `record-unverified`: a cell is still open or there is no check; `record-stale`: the check is `Expired` today;
    /// `record-incomplete`: no complete terms row or no attribution where one is asked.
    pub fn enable(&mut self, today: &Date, limit: &StaleLimit) -> Result<(), Coded<DeliveryCode>> {
        if !self.origin.needs_catalog_checks() {
            return self.enable_supplied();
        }
        if !self.unverified.is_complete() {
            return Err(Coded::new(DeliveryCode::RecordUnverified));
        }
        let checked = self
            .checked
            .as_ref()
            .ok_or_else(|| Coded::new(DeliveryCode::RecordUnverified))?;
        if checked.staleness(today, limit) == Staleness::Expired {
            return Err(Coded::new(DeliveryCode::RecordStale));
        }
        let credit_missing = self.terms.attribution().is_none() && !self.licence_is_public_domain();
        let key_missing =
            matches!(self.terms.login(), LoginNeed::Required(_)) && self.credential.is_none();
        if credit_missing || key_missing {
            return Err(Coded::new(DeliveryCode::RecordIncomplete));
        }
        self.status = Status::Enabled;
        Ok(())
    }

    /// Tell the record to become `Disabled` (a person's choice, or the stale rule). Always works.
    pub fn disable(&mut self) {
        self.status = Status::Disabled;
    }

    /// Tell the record that `today` has come: an `Enabled` record whose check is `Expired` becomes `Disabled`.
    /// Returns the state it is in now.
    pub fn age(&mut self, today: &Date, limit: &StaleLimit) -> Status {
        if !self.origin.needs_catalog_checks() {
            return self.status;
        }
        let expired = self
            .checked
            .as_ref()
            .is_none_or(|checked| checked.staleness(today, limit) == Staleness::Expired);
        if self.status == Status::Enabled && expired {
            self.status = Status::Disabled;
        }
        self.status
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

    /// The licence, by reference, or `NotStated` for a record the host supplied.
    #[must_use]
    pub fn licence(&self) -> &Licence {
        &self.licence
    }

    /// Where the record comes from.
    #[must_use]
    pub fn origin(&self) -> Origin {
        self.origin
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
        super::wire::import(wire, rules)
    }

    /// The record as TOML (export; open format, one file per record).
    #[must_use]
    pub fn export(&self) -> String {
        super::wire::export(self)
    }

    /// Whether the licence asks no credit (a public-domain dedication); never for a licence that is not stated.
    #[must_use]
    pub fn licence_is_public_domain(&self) -> bool {
        self.licence.is_public_domain()
    }

    pub(super) fn restore(mut self, status: Status) -> Self {
        self.status = status;
        self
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

    fn kind(&self) -> SourceKindName {
        self.kind.clone()
    }

    fn scope(&self) -> &Scope {
        &EVERYTHING
    }
}
