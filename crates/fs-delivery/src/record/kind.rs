//! What sort of source a record describes.
//!
//! Pattern: Value object (registry key) – a checked word (`tile`, `icon-set`, `package`, `git-host`, ...); the set
//! of kinds is open: a crate that brings a kind brings its word, nothing here lists them.

use fs_kernel_types::coded::Coded;

use crate::DeliveryCode;

/// The longest word of a name.
const WORD_LENGTH: usize = 32;

/// Whether `text` is a checked word: lower-case letters, digits and single hyphens inside.
pub(crate) fn is_word(text: &str) -> bool {
    !text.is_empty()
        && text.len() <= WORD_LENGTH
        && text
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        && !text.starts_with('-')
        && !text.ends_with('-')
        && !text.contains("--")
}

/// Pattern: Value object (registry key) – the kind of a source record: 1 to 32 characters of `a-z`, `0-9` and single
/// `-`.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SourceKindName(String);

impl SourceKindName {
    /// The kind named `text`.
    ///
    /// # Errors
    /// `source-kind`: empty, too long, or with a character a name must not have.
    pub fn parse(text: &str) -> Result<Self, Coded<DeliveryCode>> {
        if is_word(text) {
            Ok(Self(text.to_owned()))
        } else {
            Err(Coded::new(DeliveryCode::SourceKind))
        }
    }

    /// The name, for a file or a registry.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// A name that breaks the rule, so a test can show the kit refuses it.
    #[cfg(all(test, feature = "conformance"))]
    pub(crate) fn unchecked(text: &str) -> Self {
        Self(text.to_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_kind_is_a_checked_word() {
        for good in ["tile", "icon-set", "git-host", "a1"] {
            assert_eq!(SourceKindName::parse(good).unwrap().as_str(), good);
        }
        for bad in [
            "",
            "Tile",
            "-tile",
            "tile-",
            "ti--le",
            "ti le",
            "ti/le",
            &"a".repeat(33),
        ] {
            assert_eq!(
                SourceKindName::parse(bad).unwrap_err().code(),
                DeliveryCode::SourceKind,
                "{bad}"
            );
        }
    }
}
