//! Who a source is.
//!
//! Pattern: Value object – the shown form and the key are made once, from the full address.

use std::fmt;

use fs_kernel_types::coded::Coded;
use sha2::{Digest, Sha256};
use url::Url;

use crate::DeliveryCode;
use crate::policy::public_id;

/// Pattern: Value object – the hash of the full address of a source: what a cache files under. Never shown: with a
/// short token in the address it could be guessed from.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CacheKey([u8; 32]);

impl CacheKey {
    fn of(full: &str) -> Self {
        Self(Sha256::digest(full.as_bytes()).into())
    }

    /// The bytes, for the file or column a cache files under.
    #[must_use]
    pub fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }
}

impl fmt::Debug for CacheKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CacheKey(..)")
    }
}

/// Pattern: Value object – who a source is, as anyone may see it: no user, no password, no query, no fragment.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct SourceId {
    shown: String,
    key: CacheKey,
}

impl SourceId {
    /// A source on this device (a file, memory), by its name or path. `@`, `?` and `#` are shown percent-encoded.
    ///
    /// # Errors
    /// `source-name`: empty, or an address (that goes through [`crate::RemoteAddress`]).
    pub fn local(name: &str) -> Result<Self, Coded<DeliveryCode>> {
        if name.is_empty() || name.contains("://") {
            return Err(Coded::new(DeliveryCode::SourceName));
        }
        let shown = name
            .replace('%', "%25")
            .replace('@', "%40")
            .replace('?', "%3F")
            .replace('#', "%23");
        Ok(Self {
            shown,
            key: CacheKey::of(name),
        })
    }

    pub(crate) fn remote(url: &Url) -> Self {
        Self {
            // A path may hold an `@`; the shown form never does.
            shown: public_id(url).replace('@', "%40"),
            key: CacheKey::of(url.as_str()),
        }
    }

    /// The key of this source for a cache.
    #[must_use]
    pub fn cache_key(&self) -> CacheKey {
        self.key
    }
}

impl fmt::Display for SourceId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.shown)
    }
}

impl fmt::Debug for SourceId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "SourceId({})", self.shown)
    }
}
