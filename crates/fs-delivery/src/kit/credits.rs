//! The attribution floor: a viewer never hides the credit of a source it used.
//!
//! Pattern: Strategy – one rule object per promise; every implementor of [`CreditSurface`] (every viewer) runs it.

#[cfg(test)]
mod tests;

use async_trait::async_trait;
use fs_kernel_types_conformance::{
    Cx, Options, Report, Rule, RuleId, Suite, SuiteId, Verdict, run,
};

use super::DeliveryKitCode;
use crate::{CreditSurface, Credits};

/// What the suite runs on: the surface under test and the credits it is told to show.
pub struct CreditsFixture<'a> {
    /// The surface of a viewer.
    pub surface: &'a dyn CreditSurface,
    /// The credits of the sources the test view used (at least one, one of them twice).
    pub told: Credits,
}

/// The suite every [`CreditSurface`] runs.
#[derive(Clone, Copy, Debug, Default)]
pub struct CreditsSuite;

/// Runs [`CreditsSuite`] on `surface` with `told`. The rule `credits.never-hidden`: after `show(told)`, `shown()`
/// holds every line of `told` once, none shortened, none dropped, in the same order.
pub async fn check_credit_surface(surface: &dyn CreditSurface, told: Credits) -> Report {
    let mut fixture = CreditsFixture { surface, told };
    run(&CreditsSuite, &mut fixture, &Options::default()).await
}

/// The one promise.
struct NeverHidden;

#[async_trait(?Send)]
impl<'a> Rule<CreditsFixture<'a>> for NeverHidden {
    fn id(&self) -> RuleId {
        RuleId::new("credits.never-hidden")
    }

    async fn check(&self, fixture: &mut CreditsFixture<'a>, _cx: &Cx) -> Verdict {
        fixture.surface.show(&fixture.told);
        let shown = fixture.surface.shown();
        let kept = fixture.told.lines().eq(shown.lines());
        DeliveryKitCode::Credit.unless(kept)
    }
}

impl<'a> Suite<CreditsFixture<'a>> for CreditsSuite {
    fn id(&self) -> SuiteId {
        SuiteId::new("delivery.credits")
    }

    fn rules(&self) -> Vec<Box<dyn Rule<CreditsFixture<'a>>>> {
        vec![Box::new(NeverHidden)]
    }
}
