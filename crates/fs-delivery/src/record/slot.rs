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
        let word = |segment: &str| {
            !segment.is_empty()
                && segment
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        };
        let named =
            (3..=64).contains(&text.len()) && text.contains('.') && text.split('.').all(word);
        if named && !secret_shaped(text) {
            Ok(Self(text.to_owned()))
        } else {
            Err(Coded::new(DeliveryCode::CredentialSlot))
        }
    }

    /// A name that skipped `parse`, so a test can show the kit refuses it.
    #[cfg(all(test, feature = "conformance"))]
    pub(crate) fn unchecked(text: &str) -> Self {
        Self(text.to_owned())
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

    /// The placements, in the provider's order.
    pub(crate) fn placements(&self) -> impl Iterator<Item = &SecretPlacement> {
        self.0.iter()
    }

    /// Whether the provider also takes the key in a header (`Bearer` or `Header`): then a key in the URL query is
    /// refused, because logs keep URLs.
    #[must_use]
    pub fn offers_header(&self) -> bool {
        self.0
            .iter()
            .any(|p| matches!(p, SecretPlacement::Bearer | SecretPlacement::Header(_)))
    }

    /// Whether `chosen` is one the provider accepts and is not a query while a header is offered.
    #[must_use]
    pub fn admits(&self, chosen: &SecretPlacement) -> bool {
        match chosen {
            SecretPlacement::Query(_) => self.0.contains(chosen) && !self.offers_header(),
            _ => self.0.contains(chosen),
        }
    }
}

/// Known beginnings of keys of services, in the lower case a slot name is written in.
const KEY_PREFIXES: &[&str] = &["sk-", "pk-", "ghp_", "gho_", "xox", "akia", "eyj", "bearer"];

/// Whether `text` looks like a key and not like a name: a known prefix, a long word, or a long hex run.
pub(crate) fn secret_shaped(text: &str) -> bool {
    KEY_PREFIXES.iter().any(|prefix| text.starts_with(prefix))
        || text.split('.').any(|segment| {
            segment.len() >= 20
                || (segment.len() >= 12 && segment.chars().all(|c| c.is_ascii_hexdigit()))
        })
}

/// Whether a query value looks like a key: 20 or more plain characters with letters and digits mixed.
pub(crate) fn secret_shaped_value(value: &str) -> bool {
    value.len() >= 20
        && value
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-'))
        && value.chars().any(|c| c.is_ascii_digit())
        && value.chars().any(|c| c.is_ascii_alphabetic())
}
