//! The licence of a record, or the fact that none is stated.
//!
//! Pattern: Null Object – "not stated" is an explicit object, never a made-up licence; it asks and claims nothing.

use fs_kernel_license::LicenseName;

/// Licences that are a dedication to the public domain: the record asks no credit (SPDX names, a fact of the standard).
const PUBLIC_DOMAIN: &[&str] = &["CC0-1.0", "Unlicense"];

/// Pattern: Null Object – what a record says about its licence: a reference to a licence, or nothing (a source the
/// host supplied states none).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Licence {
    /// A licence, by reference.
    Stated(Box<LicenseName>),
    /// The record states none. It never claims a credit rule a licence would bring.
    NotStated,
}

impl Licence {
    /// The licence reference, if one is stated.
    #[must_use]
    pub fn name(&self) -> Option<&LicenseName> {
        match self {
            Self::Stated(name) => Some(name.as_ref()),
            Self::NotStated => None,
        }
    }

    /// Whether the licence is a public-domain dedication (asks no credit). `NotStated` is never.
    #[must_use]
    pub fn is_public_domain(&self) -> bool {
        self.name()
            .is_some_and(|name| PUBLIC_DOMAIN.contains(&name.as_str()))
    }
}
