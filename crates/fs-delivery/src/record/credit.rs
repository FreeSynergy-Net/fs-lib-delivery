//! The credit of every source that was used, and the surface that must show it.
//!
//! Pattern: Value object + Strategy (port) – the credits are gathered by an object; every viewer implements the
//! one port and runs the kit row `credits.never-hidden` (the attribution floor).

use crate::{Attribution, Sourced};

/// Pattern: Value object – the credits of the sources a view used: each once, in the order of first use. A source
/// whose terms ask no credit adds none.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Credits(Vec<Attribution>);

impl Credits {
    /// The credits of `used`, de-duplicated.
    #[must_use]
    pub fn of(used: &[&dyn Sourced]) -> Self {
        let mut lines: Vec<Attribution> = Vec::new();
        for source in used {
            if let Some(credit) = source.terms().attribution()
                && !lines.contains(credit)
            {
                lines.push(credit.clone());
            }
        }
        Self(lines)
    }

    /// Credits made of lines (a test surface shows a changed copy).
    #[cfg(all(test, feature = "conformance"))]
    pub(crate) fn from_lines(lines: Vec<Attribution>) -> Self {
        Self(lines)
    }

    /// The credits to show, in order.
    pub fn lines(&self) -> impl Iterator<Item = &Attribution> {
        self.0.iter()
    }

    /// Whether nothing needs to be shown.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

/// Pattern: Strategy (port) – where a viewer puts the credits (the map corner, a footer, a printout). Floor: a source
/// whose terms ask a credit is never left out; the surface cannot hide, shorten or fold away a line. Kit:
/// `fs_delivery::kit::check_credit_surface` (feature `conformance`), run by every viewer.
pub trait CreditSurface: Send + Sync {
    /// Tell the surface what to show now (replaces what it showed).
    fn show(&self, credits: &Credits);

    /// What a person sees now, line by line.
    fn shown(&self) -> Credits;
}
