//! Who a source is.
//!
//! Pattern: Value object – the shown form and the key are made once, from the full address.

use crate::DeliveryCode;
use fs_types::coded::Coded;

/// Pattern: Value object – the hash of the full address of a source: what a cache files under. Never shown.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CacheKey([u8; 32]);

/// Pattern: Value object – who a source is, as anyone may see it: no user, no password, no query, no fragment.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct SourceId {
    shown: String,
    key: CacheKey,
}

impl SourceId {
    /// A source on this device (a file, memory), by its name or path.
    ///
    /// # Errors
    /// `source-name`: empty, or an address (that goes through [`crate::RemoteAddress`]).
    pub fn local(name: &str) -> Result<Self, Coded<DeliveryCode>> {
        todo!()
    }

    /// The key of this source for a cache.
    #[must_use]
    pub fn cache_key(&self) -> CacheKey {
        todo!()
    }
}
