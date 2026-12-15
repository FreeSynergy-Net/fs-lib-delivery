//! Who we say we are.
//!
//! Pattern: Value object – checked once: not empty, not a library default.

use fs_kernel_types::coded::Coded;

use crate::policy::check_user_agent;
use crate::{DeliveryCode, RemoteRules};

/// Pattern: Value object – the User-Agent of a program.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UserAgent(String);

impl UserAgent {
    /// Checks `wire` against `rules`.
    ///
    /// # Errors
    /// `user-agent`.
    pub fn parse(wire: &str, rules: &RemoteRules) -> Result<Self, Coded<DeliveryCode>> {
        check_user_agent(wire, rules).map_err(Coded::new)?;
        Ok(Self(wire.to_owned()))
    }

    /// The text, for the header.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
