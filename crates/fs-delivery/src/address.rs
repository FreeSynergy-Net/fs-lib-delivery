//! The address of a remote source.
//!
//! Pattern: Value object – checked once at the edge (parse, don't validate).

use std::fmt;

use fs_kernel_types::coded::Coded;
use url::Url;

use crate::policy::check_url;
use crate::{DeliveryCode, RemoteRules, SourceId};

/// Pattern: Value object – an address the rules admitted. Its `Debug` shows the [`SourceId`] only.
#[derive(Clone)]
pub struct RemoteAddress {
    url: Url,
    id: SourceId,
}

impl RemoteAddress {
    /// Reads `wire` and asks `rules`.
    ///
    /// # Errors
    /// `bad-address`, `userinfo`, `scheme`, `plain-http`, `forbidden-host`; none repeats the address.
    pub fn parse(wire: &str, rules: &RemoteRules) -> Result<Self, Coded<DeliveryCode>> {
        let url = check_url(wire, rules).map_err(Coded::new)?;
        let id = SourceId::remote(&url);
        Ok(Self { url, id })
    }

    /// Who this is.
    #[must_use]
    pub fn id(&self) -> SourceId {
        self.id.clone()
    }

    pub(crate) fn url(&self) -> &Url {
        &self.url
    }
}

impl fmt::Debug for RemoteAddress {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "RemoteAddress({})", self.id)
    }
}
