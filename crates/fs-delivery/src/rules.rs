//! The rules of a remote request.
//!
//! Pattern: Specification – values are data (a profile), the ceilings and floors are code.

mod defaults;

use std::sync::LazyLock;
use std::time::Duration;

use fs_kernel_decision::Ruling;
use fs_kernel_types::coded::Coded;

use crate::policy::{self, FORBIDDEN_HOSTS, GENERIC_AGENTS, plain_host};
use crate::{DeliveryCode, Refusal, RemoteAddress, Verdict};

/// The ceilings: no profile goes past them.
const CONNECT_CEILING: Duration = Duration::from_secs(60);
const READ_CEILING: Duration = Duration::from_secs(120);
const REQUEST_CEILING: Duration = Duration::from_secs(300);
const REDIRECT_CEILING: u8 = 5;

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

/// Pattern: Specification – the rules of a remote request. The default is the shipped data.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RemoteRules(RemoteRuleValues);

impl RemoteRules {
    /// The rules of a profile: stricter than the ceilings or equal, never looser.
    ///
    /// # Errors
    /// `rules-out-of-range`: a timeout of zero or past its ceiling, too many redirects, a host that is none.
    pub fn within_ceilings(mut values: RemoteRuleValues) -> Result<Self, Coded<DeliveryCode>> {
        let out = || Coded::new(DeliveryCode::RulesOutOfRange);
        let within = |value: Duration, ceiling| !value.is_zero() && value <= ceiling;
        if !within(values.connect, CONNECT_CEILING)
            || !within(values.read, READ_CEILING)
            || !within(values.request, REQUEST_CEILING)
            || values.redirects > REDIRECT_CEILING
        {
            return Err(out());
        }
        // Written as a URL writes a host, so that the comparison is the same.
        let hosts = values
            .forbidden_hosts
            .iter()
            .map(|h| url::Host::parse(h).map(|h| plain_host(&h.to_string())))
            .collect::<Result<Vec<_>, _>>()
            .map_err(|_| out())?;
        values.forbidden_hosts = with_floor(FORBIDDEN_HOSTS, hosts);
        let agents = values
            .generic_agents
            .iter()
            .map(|a| a.trim().to_ascii_lowercase())
            .filter(|a| !a.is_empty())
            .collect();
        values.generic_agents = with_floor(GENERIC_AGENTS, agents);
        Ok(Self(values))
    }

    /// Whether `address` may be asked: scheme, no userinfo, forbidden hosts.
    pub fn admit(&self, address: &RemoteAddress) -> Verdict {
        match policy::check_parsed(address.url(), self) {
            Ok(()) => Ruling::Yes(()),
            Err(code) => Ruling::No(Refusal::new(code)),
        }
    }

    /// Whether a redirect from `from` to `to` is followed.
    pub fn follows(&self, from: &RemoteAddress, to: &RemoteAddress) -> Verdict {
        if policy::redirect_allowed(from.url(), to.url(), self) {
            Ruling::Yes(())
        } else {
            Ruling::No(Refusal::new(DeliveryCode::Redirect))
        }
    }

    pub(crate) fn plain_http(&self) -> PlainHttp {
        self.0.plain_http
    }

    pub(crate) fn forbidden_hosts(&self) -> impl Iterator<Item = &str> {
        self.0.forbidden_hosts.iter().map(String::as_str)
    }

    pub(crate) fn generic_agents(&self) -> impl Iterator<Item = &str> {
        self.0.generic_agents.iter().map(String::as_str)
    }
}

#[cfg(feature = "http")]
impl RemoteRules {
    pub(crate) fn connect(&self) -> Duration {
        self.0.connect
    }

    pub(crate) fn read(&self) -> Duration {
        self.0.read
    }

    pub(crate) fn request(&self) -> Duration {
        self.0.request
    }

    pub(crate) fn redirects(&self) -> usize {
        usize::from(self.0.redirects)
    }
}

impl Default for RemoteRules {
    /// # Panics
    /// Never in a built crate: the shipped file is part of it and a test reads it.
    fn default() -> Self {
        static SHIPPED: LazyLock<RemoteRules> = LazyLock::new(|| {
            defaults::shipped()
                .and_then(|values| RemoteRules::within_ceilings(values).ok())
                .expect("the shipped catalog/settings.toml holds the remote rules")
        });
        SHIPPED.clone()
    }
}

fn with_floor(floor: &[&str], mut added: Vec<String>) -> Vec<String> {
    added.extend(floor.iter().map(|&f| f.to_owned()));
    added.sort();
    added.dedup();
    added
}
