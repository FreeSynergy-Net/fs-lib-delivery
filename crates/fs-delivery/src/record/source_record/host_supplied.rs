//! The record of a source the host supplies.
//!
//! Pattern: Null Object – a record that claims nothing: no licence, no check, no open cells. The catalog rules do not
//! apply to it, it is never shown as verified, and it takes no credit rule from a licence it does not have.

use fs_kernel_types::TextObject;
use fs_kernel_types::coded::Coded;

use super::{Licence, Origin, SourceRecord};
use crate::{
    Cells, DeliveryCode, EndpointTemplate, LoginNeed, Reach, SourceKindName, SourcePages, Status,
    Terms,
};

impl SourceRecord {
    /// A source the host supplies (a configured file or server): usable at once, with the credit text in `terms`
    /// exactly as the host gave it (or none). Licence `NotStated`, no check, no open cell, `Enabled`; reached as
    /// `Provider` unless told otherwise with `with_reach`. A key is added with `with_credential`.
    #[must_use]
    pub fn host_supplied(
        kind: SourceKindName,
        name: TextObject,
        endpoint: EndpointTemplate,
        terms: Terms,
    ) -> Self {
        Self {
            id: endpoint.id().clone(),
            kind,
            name,
            endpoint,
            terms,
            licence: Licence::NotStated,
            origin: Origin::HostSupplied,
            credential: None,
            offered: super::PlacementsOffered::default(),
            reach: Reach::Provider,
            checked: None,
            pages: SourcePages::none(),
            unverified: Cells::none(),
            status: Status::Enabled,
        }
    }

    /// `enable` of a supplied record: the catalog checks do not apply; a key it needs must have its slot.
    pub(super) fn enable_supplied(&mut self) -> Result<(), Coded<DeliveryCode>> {
        if matches!(self.terms.login(), LoginNeed::Required(_)) && self.credential.is_none() {
            return Err(Coded::new(DeliveryCode::RecordIncomplete));
        }
        self.status = Status::Enabled;
        Ok(())
    }
}
