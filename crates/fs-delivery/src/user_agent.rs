//! Who we say we are.
//!
//! Pattern: Value object – checked once: not empty, not a library default.

use fs_types::coded::Coded;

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
        todo!()
    }
}
