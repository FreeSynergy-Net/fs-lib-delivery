//! What a source allows.
//!
//! Pattern: Value object – data of the source record, never code.

use std::num::NonZeroU32;
use std::time::Duration;

use fs_types::coded::Coded;

use crate::{DeliveryCode, Verdict};

/// What someone wants to do with what a source gives. A closed set, decided in [`Terms::allows`] only.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Use {
    /// Show it now.
    Show,
    /// Keep a copy to ask less often.
    Cache,
    /// Use it without the source.
    Offline,
    /// Load what nobody has asked to see yet.
    Prefetch,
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
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LoginNeed {
    /// Anyone may ask.
    #[default]
    Anonymous,
    /// A [`crate::Credential`] is needed.
    Required,
}

/// Pattern: Value object – the credit a source asks to be shown, e.g. "© OpenStreetMap contributors".
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Attribution(String);

/// Pattern: Value object – at most so many requests in so much time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rate {
    requests: NonZeroU32,
    per: Duration,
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
}

impl Terms {
    /// Whether `use_` is allowed.
    pub fn allows(&self, use_: Use) -> Verdict {
        todo!()
    }

    /// The credit to show, if the source asks one.
    #[must_use]
    pub fn attribution(&self) -> Option<&Attribution> {
        todo!()
    }
}
