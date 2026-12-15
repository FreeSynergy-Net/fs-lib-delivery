//! The rules of a [`Dimension`].
//!
//! Pattern: Strategy – one promise per rule. A kind that brings a dimension runs this kit on it: a value the dimension
//! cannot read (a failed downcast) is `No`, never `Yes` (fail closed); and a kind's own `match` over [`crate::Covered`]
//! keeps a wildcard arm that says no (or reads the answer with `Covered::is_yes`).

use async_trait::async_trait;
use fs_kernel_types_conformance::{
    Cx, Options, Report, Rule, RuleId, Suite, SuiteId, Verdict, run,
};

use super::DeliveryKitCode;
use crate::{Dimension, Facet};

/// What the suite runs on: the dimension, a facet it covers, and a facet of its name whose value is another type.
pub struct DimensionFixture<'a> {
    /// The dimension under test.
    pub dimension: &'a dyn Dimension,
    /// A facet this dimension must cover.
    pub covered: Facet,
    /// A facet of the same dimension name holding a value of a type the dimension does not expect.
    pub wrong_type: Facet,
}

/// The suite every [`Dimension`] runs.
#[derive(Clone, Copy, Debug, Default)]
pub struct DimensionSuite;

/// Runs [`DimensionSuite`]. The rules:
/// - `dimension.wrong-type-is-no`: a value of the wrong type is not covered;
/// - `dimension.covered-is-yes`: the value it should cover is covered (a dimension that says no to everything is no
///   dimension).
pub async fn check_dimension(
    dimension: &dyn Dimension,
    covered: Facet,
    wrong_type: Facet,
) -> Report {
    let mut fixture = DimensionFixture {
        dimension,
        covered,
        wrong_type,
    };
    run(&DimensionSuite, &mut fixture, &Options::default()).await
}

struct Promise {
    id: RuleId,
    holds: fn(&DimensionFixture<'_>) -> bool,
}

#[async_trait(?Send)]
impl<'a> Rule<DimensionFixture<'a>> for Promise {
    fn id(&self) -> RuleId {
        self.id
    }

    async fn check(&self, fixture: &mut DimensionFixture<'a>, _cx: &Cx) -> Verdict {
        DeliveryKitCode::Dimension.unless((self.holds)(fixture))
    }
}

impl<'a> Suite<DimensionFixture<'a>> for DimensionSuite {
    fn id(&self) -> SuiteId {
        SuiteId::new("delivery.dimension")
    }

    fn rules(&self) -> Vec<Box<dyn Rule<DimensionFixture<'a>>>> {
        vec![
            Box::new(Promise {
                id: RuleId::new("dimension.wrong-type-is-no"),
                holds: |f| !f.dimension.covers(&f.wrong_type).is_yes(),
            }),
            Box::new(Promise {
                id: RuleId::new("dimension.covered-is-yes"),
                holds: |f| f.dimension.covers(&f.covered).is_yes(),
            }),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Covered, DimensionName, FacetValue, ScopeReason};

    struct Level(u8);
    struct Name;
    impl FacetValue for Level {}
    impl FacetValue for Name {}

    /// Covers levels up to a limit; `fail_open` is the hostile: it says yes to what it cannot read.
    struct Upto {
        limit: u8,
        fail_open: bool,
        no_to_all: bool,
    }

    impl Dimension for Upto {
        fn name(&self) -> DimensionName {
            DimensionName::parse("level").unwrap()
        }

        fn covers(&self, asked: &Facet) -> Covered {
            let no = Covered::No(ScopeReason::parse("level-too-high").unwrap());
            match asked.downcast::<Level>() {
                Some(level) if level.0 <= self.limit && !self.no_to_all => Covered::Yes,
                None if self.fail_open => Covered::Yes,
                _ => no,
            }
        }
    }

    fn facet(value: Box<dyn FacetValue>) -> Facet {
        Facet::new(DimensionName::parse("level").unwrap(), value)
    }

    async fn failed(dimension: &Upto) -> Vec<String> {
        let report =
            check_dimension(dimension, facet(Box::new(Level(3))), facet(Box::new(Name))).await;
        assert_eq!(report.checked, 2);
        report
            .failures
            .iter()
            .map(|f| f.rule.as_str().to_owned())
            .collect()
    }

    #[tokio::test]
    async fn a_dimension_that_fails_closed_keeps_both_promises() {
        let good = Upto {
            limit: 9,
            fail_open: false,
            no_to_all: false,
        };
        assert_eq!(failed(&good).await.len(), 0);
    }

    #[tokio::test]
    async fn a_dimension_that_says_yes_to_a_value_it_cannot_read_fails_the_row() {
        let open = Upto {
            limit: 9,
            fail_open: true,
            no_to_all: false,
        };
        assert_eq!(failed(&open).await, ["dimension.wrong-type-is-no"]);
    }

    #[tokio::test]
    async fn a_dimension_that_says_no_to_everything_fails_the_other_row() {
        let shut = Upto {
            limit: 9,
            fail_open: false,
            no_to_all: true,
        };
        assert_eq!(failed(&shut).await, ["dimension.covered-is-yes"]);
    }
}
