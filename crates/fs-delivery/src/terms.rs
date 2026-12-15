//! What a source allows.
//!
//! Pattern: Value object – data of the source record, never code.

use std::fmt;
use std::num::NonZeroU32;
use std::time::Duration;

use fs_kernel_decision::Ruling;
use fs_kernel_types::coded::Coded;

use crate::{Credential, DeliveryCode, Refusal, SecretPlacement, SourceId, SourceKey, Verdict};

/// What someone wants to do with what a source gives. Decided in [`Terms::allows`] only. `#[non_exhaustive]`: a new
/// use is a minor release; a `match` outside this crate keeps a wildcard arm that says no.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Use {
    /// Show it now.
    Show,
    /// Keep a copy to ask less often.
    Cache,
    /// Use it without the source.
    Offline,
    /// Load what nobody has asked to see yet.
    Prefetch,
    /// Take a package or a set of data from it to install on this device.
    Install,
    /// Clone a repository from it.
    Clone,
}

/// Whether a source allows one thing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Permission {
    /// Not allowed; the default of everything.
    #[default]
    Forbidden,
    /// Allowed.
    Allowed,
}

/// Whether a source asks who we are.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum LoginNeed {
    /// Anyone may ask.
    #[default]
    Anonymous,
    /// A [`crate::Credential`] is needed, and sent as the placement says.
    Required(SecretPlacement),
}

/// Pattern: Value object – the credit a source asks to be shown, e.g. "© OpenStreetMap contributors".
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Attribution(String);

impl Attribution {
    /// The credit `text`.
    ///
    /// # Errors
    /// `attribution`: empty or with control characters.
    pub fn new(text: &str) -> Result<Self, Coded<DeliveryCode>> {
        if text.trim().is_empty() || text.chars().any(char::is_control) {
            return Err(Coded::new(DeliveryCode::Attribution));
        }
        Ok(Self(text.to_owned()))
    }
}

impl fmt::Display for Attribution {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Pattern: Value object – at most so many requests in so much time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rate {
    requests: NonZeroU32,
    per: Duration,
}

impl Rate {
    /// `requests` in `per`.
    ///
    /// # Errors
    /// `rate`: no request or no time.
    pub fn new(requests: u32, per: Duration) -> Result<Self, Coded<DeliveryCode>> {
        match NonZeroU32::new(requests) {
            Some(requests) if !per.is_zero() => Ok(Self { requests, per }),
            _ => Err(Coded::new(DeliveryCode::Rate)),
        }
    }

    /// How many requests.
    #[must_use]
    pub fn requests(&self) -> u32 {
        self.requests.get()
    }

    /// In how much time.
    #[must_use]
    pub fn per(&self) -> Duration {
        self.per
    }

    /// The shortest pause between two requests that keeps the rate.
    #[must_use]
    pub fn pause(&self) -> Duration {
        self.per / self.requests.get()
    }
}

/// Pattern: Value object – what a source allows. The default allows showing only.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Terms {
    cache: Permission,
    offline: Permission,
    prefetch: Permission,
    attribution: Option<Attribution>,
    rate: Option<Rate>,
    login: LoginNeed,
    min_keep: Option<Duration>,
}

impl Terms {
    /// The permissions of a source record.
    #[must_use]
    pub fn new(cache: Permission, offline: Permission, prefetch: Permission) -> Self {
        Self {
            cache,
            offline,
            prefetch,
            ..Self::default()
        }
    }

    /// With the credit the source asks.
    #[must_use]
    pub fn with_attribution(mut self, attribution: Attribution) -> Self {
        self.attribution = Some(attribution);
        self
    }

    /// With the rate the source asks.
    #[must_use]
    pub fn with_rate(mut self, rate: Rate) -> Self {
        self.rate = Some(rate);
        self
    }

    /// With the need to say who we are.
    #[must_use]
    pub fn with_login(mut self, login: LoginNeed) -> Self {
        self.login = login;
        self
    }

    /// With the least time the source asks a cached copy to be kept before asking again (e.g. the seven days of
    /// the OpenStreetMap Foundation). It says nothing about whether caching is allowed: that is [`Use::Cache`].
    #[must_use]
    pub fn with_min_keep(mut self, keep: Duration) -> Self {
        self.min_keep = Some(keep);
        self
    }

    /// Whether `use_` is allowed.
    pub fn allows(&self, use_: Use) -> Verdict {
        let (permission, code) = match use_ {
            Use::Show => return Ruling::Yes(()),
            Use::Cache => (self.cache, DeliveryCode::TermsForbidCache),
            Use::Offline => (self.offline, DeliveryCode::TermsForbidOffline),
            Use::Prefetch => (self.prefetch, DeliveryCode::TermsForbidPrefetch),
            // The terms row has no cell for these two yet: refused until it has one (they put software on the device
            // or clone a repository, so "no cell" is never a yes).
            Use::Install => (Permission::Forbidden, DeliveryCode::TermsForbidInstall),
            Use::Clone => (Permission::Forbidden, DeliveryCode::TermsForbidClone),
        };
        match permission {
            Permission::Allowed => Ruling::Yes(()),
            Permission::Forbidden => Ruling::No(Refusal::new(code)),
        }
    }

    /// The credit to show, if the source asks one.
    #[must_use]
    pub fn attribution(&self) -> Option<&Attribution> {
        self.attribution.as_ref()
    }

    /// The rate to keep, if the source asks one.
    #[must_use]
    pub fn rate(&self) -> Option<Rate> {
        self.rate
    }

    /// The least time a cached copy is to be kept, if the source asks one.
    #[must_use]
    pub fn min_keep(&self) -> Option<Duration> {
        self.min_keep
    }

    /// Whether the source asks who we are.
    #[must_use]
    pub fn login(&self) -> &LoginNeed {
        &self.login
    }

    /// The key this source needs from `credential`; `None` for an anonymous source, which is never asked for one.
    ///
    /// # Errors
    /// `login-missing`: the source needs a login and there is no secret for `id`.
    pub fn key_for(
        &self,
        id: &SourceId,
        credential: &dyn Credential,
    ) -> Result<Option<SourceKey>, Coded<DeliveryCode>> {
        match &self.login {
            LoginNeed::Anonymous => Ok(None),
            LoginNeed::Required(placement) => credential
                .attach(id)
                .map(|secret| Some(SourceKey::new(id.clone(), secret, placement.clone())))
                .ok_or_else(|| Coded::new(DeliveryCode::LoginMissing)),
        }
    }
}
