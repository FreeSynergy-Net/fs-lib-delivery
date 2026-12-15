//! What goes into one slot of an endpoint template.
//!
//! Pattern: Value object (parse, don't validate) – a number or a checked text (a language `de`, a layer name); the
//! text cannot hold a sign that changes the shape of the address, so a filled address keeps its host and its path.

use fs_kernel_types::coded::Coded;

use crate::DeliveryCode;

/// The longest text of a slot.
const TEXT_LENGTH: usize = 64;

/// Pattern: Value object – the value of one slot: a number (a tile index, a subdomain) or a checked text (`{lang}`,
/// `{target}`). Never holds `/ ? # & % @ :`, a blank, or a leading dot (so no dot segment can move the path).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SlotValue(String);

impl SlotValue {
    /// A number.
    #[must_use]
    pub fn number(count: u32) -> Self {
        Self(count.to_string())
    }

    /// A checked text: 1 to 64 characters of `A-Z a-z 0-9 _ . -`.
    ///
    /// # Errors
    /// `slot-value`: empty, too long, starting with a dot (`.` and `..` would move the path), or with a sign that is no
    /// part of a plain word.
    pub fn text(text: &str) -> Result<Self, Coded<DeliveryCode>> {
        let plain = |c: char| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-');
        if text.is_empty()
            || text.len() > TEXT_LENGTH
            || text.starts_with('.')
            || !text.chars().all(plain)
        {
            return Err(Coded::new(DeliveryCode::SlotValue));
        }
        Ok(Self(text.to_owned()))
    }

    pub(crate) fn as_str(&self) -> &str {
        &self.0
    }
}
