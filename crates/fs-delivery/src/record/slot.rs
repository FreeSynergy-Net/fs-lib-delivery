//! The vault slot a record names instead of a secret, and the placements a provider offers.
//!
//! Pattern: Value object – a NAME of a place in the vault (`map.ign-fr`), never a secret or a secret-shaped text.

use fs_kernel_types::coded::Coded;

use crate::{DeliveryCode, SecretPlacement};

/// Pattern: Value object – the name of a vault slot: dotted lower-case words (`map.ign-fr`), 3 to 64 characters. A
/// text that looks like a key (long, mixed, base64 or hex only, a known key prefix) is refused as a name.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct CredentialSlot(String);

impl CredentialSlot {
    /// The slot named `text`.
    ///
    /// # Errors
    /// `credential-slot`: not a dotted name, or secret-shaped.
    pub fn parse(text: &str) -> Result<Self, Coded<DeliveryCode>> {
        let _ = text;
        todo!("SC-3")
    }

    /// The name, to ask the vault.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Pattern: Value object – every placement of a key the provider accepts, in the provider's order of preference.
/// The record chooses one (its `Terms` login); this list is what the check measures the choice against.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PlacementsOffered(Vec<SecretPlacement>);

impl PlacementsOffered {
    /// The provider accepts `placements`.
    #[must_use]
    pub fn new(placements: Vec<SecretPlacement>) -> Self {
        Self(placements)
    }

    /// Whether the provider also takes the key in a header (`Bearer` or `Header`): then a key in the URL query is
    /// refused, because logs keep URLs.
    #[must_use]
    pub fn offers_header(&self) -> bool {
        todo!("SC-3")
    }

    /// Whether `chosen` is one the provider accepts and is not a query while a header is offered.
    #[must_use]
    pub fn admits(&self, chosen: &SecretPlacement) -> bool {
        let _ = chosen;
        todo!("SC-3")
    }
}
