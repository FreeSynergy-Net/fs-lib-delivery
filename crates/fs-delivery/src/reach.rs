//! The client of remote sources, within the usage policy and the limits.
//!
//! Pattern: Facade over `reqwest` – it follows a redirect only if the rules allow it and sends no `Referer`; the
//! client itself is never handed out.

use fs_types::coded::Coded;
use reqwest::{Client, redirect};

use crate::policy::redirect_allowed;
use crate::{DeliveryCode, RemoteRules, UserAgent};

/// Pattern: Facade – the way to the network, built from [`RemoteRules`] and a [`UserAgent`].
#[derive(Clone, Debug)]
pub struct HttpReach {
    // Read by the tests only: the request itself arrives with the range read (package T4).
    #[cfg_attr(not(test), expect(dead_code))]
    client: Client,
}

impl HttpReach {
    /// Builds the client.
    ///
    /// # Errors
    /// `user-agent` (also when `agent` was checked by looser rules), `client`.
    pub fn new(rules: &RemoteRules, agent: &UserAgent) -> Result<Self, Coded<DeliveryCode>> {
        let agent = UserAgent::parse(agent.as_str(), rules)?;
        let followed = rules.clone();
        let policy = redirect::Policy::custom(move |attempt| {
            let allowed = attempt.previous().len() <= followed.redirects()
                && attempt
                    .previous()
                    .last()
                    .is_some_and(|from| redirect_allowed(from, attempt.url(), &followed));
            if allowed {
                attempt.follow()
            } else {
                attempt.error("the usage policy refuses this redirect")
            }
        });
        let client = Client::builder()
            .user_agent(agent.as_str())
            .connect_timeout(rules.connect())
            .read_timeout(rules.read())
            .timeout(rules.request())
            .redirect(policy)
            .referer(false)
            .build()
            .map_err(|_| Coded::new(DeliveryCode::Client))?;
        Ok(Self { client })
    }
}

#[cfg(test)]
mod tests;
