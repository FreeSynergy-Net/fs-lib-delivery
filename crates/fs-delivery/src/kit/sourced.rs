//! The rules of [`Sourced`].
//!
//! Pattern: Strategy – each rule is one promise.

use async_trait::async_trait;
use fs_kernel_types_conformance::{
    Cx, Options, Report, Rule, RuleId, Suite, SuiteId, Verdict, run,
};

use super::DeliveryKitCode;
use crate::Sourced;

/// What the suite runs on: the source under test and the form it shows itself in.
pub struct SourcedFixture<'a> {
    /// The source.
    pub source: &'a dyn Sourced,
    /// Its id as text. Held here so that a mutant can spoil it: no `SourceId` can be made unclean.
    pub shown: String,
}

impl<'a> SourcedFixture<'a> {
    /// The fixture of `source`.
    #[must_use]
    pub fn new(source: &'a dyn Sourced) -> Self {
        let shown = source.id().to_string();
        Self { source, shown }
    }
}

/// The suite every [`Sourced`] runs.
#[derive(Clone, Copy, Debug, Default)]
pub struct SourcedSuite;

/// Runs [`SourcedSuite`] on `source`.
pub async fn check_sourced(source: &dyn Sourced) -> Report {
    let mut fixture = SourcedFixture::new(source);
    run(&SourcedSuite, &mut fixture, &Options::default()).await
}

/// One promise.
struct Promise {
    id: RuleId,
    code: DeliveryKitCode,
    holds: fn(&SourcedFixture<'_>) -> bool,
}

fn shown_is_clean(fixture: &SourcedFixture<'_>) -> bool {
    !fixture.shown.contains(['@', '?', '#'])
}

fn terms_are_stable(fixture: &SourcedFixture<'_>) -> bool {
    let first = fixture.source.terms().clone();
    first == *fixture.source.terms()
}

#[async_trait(?Send)]
impl<'a> Rule<SourcedFixture<'a>> for Promise {
    fn id(&self) -> RuleId {
        self.id
    }

    async fn check(&self, fixture: &mut SourcedFixture<'a>, _cx: &Cx) -> Verdict {
        self.code.unless((self.holds)(fixture))
    }
}

impl<'a> Suite<SourcedFixture<'a>> for SourcedSuite {
    fn id(&self) -> SuiteId {
        SuiteId::new("delivery.sourced")
    }

    fn rules(&self) -> Vec<Box<dyn Rule<SourcedFixture<'a>>>> {
        vec![
            Box::new(Promise {
                id: RuleId::new("sourced.shown-id-is-clean"),
                code: DeliveryKitCode::Shown,
                holds: shown_is_clean,
            }),
            Box::new(Promise {
                id: RuleId::new("sourced.terms-are-stable"),
                code: DeliveryKitCode::Unstable,
                holds: terms_are_stable,
            }),
        ]
    }
}
