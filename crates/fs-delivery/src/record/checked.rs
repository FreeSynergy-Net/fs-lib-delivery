//! When a record was checked, against which pages, and how old a check may get.
//!
//! Pattern: Value object – dates and references as the shared types give them; the limit is data (a setting with a
//! shipped default), the answer comes from the object (Tell, don't ask).

use std::num::NonZeroU32;

use fs_kernel_types::coded::Coded;
use fs_kernel_types::{Date, Reference};

use super::defaults;
use crate::DeliveryCode;

/// Pattern: Value object – a number of days; never zero.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Days(NonZeroU32);

impl Days {
    /// `count` days.
    ///
    /// # Errors
    /// `stale-limit`: zero.
    pub fn new(count: u32) -> Result<Self, Coded<DeliveryCode>> {
        NonZeroU32::new(count)
            .map(Self)
            .ok_or_else(|| Coded::new(DeliveryCode::StaleLimit))
    }

    fn count(self) -> i64 {
        i64::from(self.0.get())
    }
}

/// Pattern: Value object – the research that verified a record: the day and the reference of the research note (a
/// file and its commit). Without it a record is not verified.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Checked {
    on: Date,
    research: Reference,
}

impl Checked {
    /// A check made `on`, written down in `research`.
    #[must_use]
    pub fn new(on: Date, research: Reference) -> Self {
        Self { on, research }
    }

    /// The day of the check.
    #[must_use]
    pub fn on(&self) -> &Date {
        &self.on
    }

    /// The research note.
    #[must_use]
    pub fn research(&self) -> &Reference {
        &self.research
    }

    /// How this check stands on `today` against `limit`. The check answers; nobody counts days outside.
    #[must_use]
    pub fn staleness(&self, today: &Date, limit: &StaleLimit) -> Staleness {
        // A check dated after today claims a research that has not happened: never fresh.
        let age = self.on.days_until(today);
        if age < 0 || age > limit.disable_after.count() {
            Staleness::Expired
        } else if age > limit.warn_after.count() {
            Staleness::Recheck
        } else {
            Staleness::Fresh
        }
    }
}

/// What a check of a record is worth today. A closed set of three, decided in [`Checked::staleness`] only.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Staleness {
    /// Younger than the warning limit.
    Fresh,
    /// Older than the warning limit: re-check; a warning, still enabled.
    Recheck,
    /// Older than the disabling limit: the profile disables the record.
    Expired,
}

/// The values as a settings profile holds them (the outer edge); [`StaleLimit::from_values`] checks them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StaleLimitValues {
    /// Days after which a record is to be re-checked.
    pub warn_after: u32,
    /// Days after which a record that was not re-checked is disabled.
    pub disable_after: u32,
}

/// Pattern: Specification – how old a check may get: data (shipped in `catalog/settings.toml`, a profile may be
/// stricter, never looser than the warning before the disabling).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StaleLimit {
    warn_after: Days,
    disable_after: Days,
}

impl StaleLimit {
    /// The limit of a profile.
    ///
    /// # Errors
    /// `stale-limit`: a value of zero, or disabling before the warning.
    pub fn from_values(values: StaleLimitValues) -> Result<Self, Coded<DeliveryCode>> {
        let warn_after = Days::new(values.warn_after)?;
        let disable_after = Days::new(values.disable_after)?;
        if disable_after < warn_after {
            return Err(Coded::new(DeliveryCode::StaleLimit));
        }
        Ok(Self {
            warn_after,
            disable_after,
        })
    }

    /// The shipped default (twelve months to re-check, fifteen to disable), read from the settings declaration.
    ///
    /// # Panics
    /// Never with the shipped declaration; a test reads it.
    #[must_use]
    pub fn shipped() -> Self {
        let shipped = defaults::shipped_days();
        Self::from_values(StaleLimitValues {
            warn_after: shipped.0,
            disable_after: shipped.1,
        })
        .expect("the shipped settings declaration holds a valid stale limit (a test reads it)")
    }

    /// The days of the warning.
    #[must_use]
    pub fn warn_after(&self) -> Days {
        self.warn_after
    }

    /// The days of the disabling.
    #[must_use]
    pub fn disable_after(&self) -> Days {
        self.disable_after
    }
}

/// Pattern: Value object – one page a fact was read from, and the day it was read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourcePage {
    page: Reference,
    read_on: Date,
}

impl SourcePage {
    /// `page`, read `read_on`.
    #[must_use]
    pub fn new(page: Reference, read_on: Date) -> Self {
        Self { page, read_on }
    }

    /// The page.
    #[must_use]
    pub fn page(&self) -> &Reference {
        &self.page
    }

    /// The day it was read.
    #[must_use]
    pub fn read_on(&self) -> &Date {
        &self.read_on
    }
}

/// Pattern: Value object – every page the facts of one record were read from (honest provenance, CLAUDE.md §8 "never
/// lie"). Not `fs_kernel_types::Provenance`: that one says HOW a fact reached us, this one WHERE it was read.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SourcePages(Vec<SourcePage>);

impl SourcePages {
    /// No page is named yet.
    #[must_use]
    pub fn none() -> Self {
        Self::default()
    }

    /// The same list with `page` added.
    #[must_use]
    pub fn with(mut self, page: SourcePage) -> Self {
        self.0.push(page);
        self
    }

    /// The pages, in the order they were added.
    pub fn pages(&self) -> impl Iterator<Item = &SourcePage> {
        self.0.iter()
    }
}
