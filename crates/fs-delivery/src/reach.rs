//! The client of remote sources, within the usage policy and the limits.
//!
//! Pattern: Facade over `reqwest` – it follows a redirect only if the rules allow it and sends no `Referer`; the
//! client itself is never handed out.

mod range;
pub(crate) mod tls;

use fs_kernel_types::coded::Coded;
use reqwest::{Client, redirect};

use crate::policy::redirect_allowed;
use crate::{DeliveryCode, RemoteRules, UserAgent};

/// Pattern: Facade – the way to the network, built from [`RemoteRules`] and a [`UserAgent`].
#[derive(Clone, Debug)]
pub struct HttpReach {
    client: Client,
    rules: RemoteRules,
}

impl HttpReach {
    /// Builds the client.
    ///
    /// # Errors
    /// `user-agent` (also when `agent` was checked by looser rules), `client`.
    pub fn new(rules: &RemoteRules, agent: &UserAgent) -> Result<Self, Coded<DeliveryCode>> {
        Self::with_tls(rules, agent, tls::platform()?)
    }

    /// The same with another trust: for the kit's loopback server only, never public.
    pub(crate) fn with_tls(
        rules: &RemoteRules,
        agent: &UserAgent,
        tls: rustls::ClientConfig,
    ) -> Result<Self, Coded<DeliveryCode>> {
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
            .tls_backend_preconfigured(tls)
            .build()
            .map_err(|_| Coded::new(DeliveryCode::Client))?;
        Ok(Self {
            client,
            rules: rules.clone(),
        })
    }
}

#[cfg(test)]
mod tests;
