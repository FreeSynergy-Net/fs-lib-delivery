//! A secret placement as the one word a record file holds.
//!
//! Pattern: Adapter (outer edge) – `bearer`, `header:<name>`, `query:<name>`, turned into the objects once.

use fs_kernel_types::coded::Coded;

use crate::{DeliveryCode, SecretHeader, SecretParam, SecretPlacement};

/// The word of a placement.
pub(super) fn placement_text(placement: &SecretPlacement) -> String {
    match placement {
        SecretPlacement::Bearer => "bearer".to_owned(),
        SecretPlacement::Header(name) => format!("header:{}", name.as_str()),
        SecretPlacement::Query(name) => format!("query:{}", name.as_str()),
    }
}

/// The placement of a word.
///
/// # Errors
/// `record-wire`: not a word of a placement, or a name the placement refuses.
pub(super) fn placement_from(text: &str) -> Result<SecretPlacement, Coded<DeliveryCode>> {
    let wire = || Coded::new(DeliveryCode::RecordWire);
    if text == "bearer" {
        return Ok(SecretPlacement::Bearer);
    }
    match text.split_once(':') {
        Some(("header", name)) => SecretHeader::parse(name)
            .map(SecretPlacement::Header)
            .map_err(|_| wire()),
        Some(("query", name)) => SecretParam::parse(name)
            .map(SecretPlacement::Query)
            .map_err(|_| wire()),
        _ => Err(wire()),
    }
}
