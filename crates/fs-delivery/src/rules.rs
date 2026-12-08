//! The rules of a remote request.
//!
//! Pattern: Specification – values are data (a profile), the ceilings are code.

use std::time::Duration;

use fs_types::coded::Coded;

use crate::{DeliveryCode, RemoteAddress, Verdict};

/// Whether `http` without TLS may be asked at all.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlainHttp {
    /// Allowed (a redirect still never loses TLS).
    Allowed,
    /// Only `https`.
    Refused,
}

/// The values as a profile holds them (the outer edge); [`RemoteRules::within_ceilings`] checks them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RemoteRuleValues {
    /// Time to connect.
    pub connect: Duration,
    /// Time between two reads.
    pub read: Duration,
    /// Time for a whole request.
    pub request: Duration,
    /// Redirects followed at most.
    pub redirects: u8,
    /// `http` without TLS.
    pub plain_http: PlainHttp,
    /// Hosts refused with their subdomains, in addition to the floor.
    pub forbidden_hosts: Vec<String>,
    /// Beginnings of library-default User-Agents, in addition to the floor.
    pub generic_agents: Vec<String>,
}

/// Pattern: Specification – the rules of a remote request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RemoteRules(RemoteRuleValues);

impl RemoteRules {
    /// The rules of a profile: stricter than the ceilings or equal, never looser.
    ///
    /// # Errors
    /// `rules-out-of-range`: a timeout of zero or past its ceiling, too many redirects, a host that is none.
    pub fn within_ceilings(values: RemoteRuleValues) -> Result<Self, Coded<DeliveryCode>> {
        todo!()
    }

    /// Whether `address` may be asked: scheme, no userinfo, forbidden hosts.
    pub fn admit(&self, address: &RemoteAddress) -> Verdict {
        todo!()
    }

    /// Whether a redirect from `from` to `to` is followed.
    pub fn follows(&self, from: &RemoteAddress, to: &RemoteAddress) -> Verdict {
        todo!()
    }
}
