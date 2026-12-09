//! The client passes the suite; a careless one fails every rule.
//!
//! Pattern: Test Double (mutant) – a client that never refuses and sends nothing.

use async_trait::async_trait;
use fs_conformance::{Applied, Mutant, MutantId, Options, RuleId, Suite, prove};

use super::*;

struct Careless;

#[async_trait(?Send)]
impl Probe for Careless {
    async fn read(
        &self,
        _address: &RemoteAddress,
        range: ByteRange,
        _key: Option<&SourceKey>,
        _expect: Option<&DataVersion>,
    ) -> Result<RangeAnswer, DeliveryCode> {
        let length = range.length().get() as usize + 1;
        Ok(RangeAnswer::new(vec![0; length], None))
    }
}

struct BecomesCareless;

impl Mutant<ReachFixture> for BecomesCareless {
    fn id(&self) -> MutantId {
        MutantId::new("reach.careless")
    }
    fn must_fail(&self) -> Vec<RuleId> {
        ReachSuite.rules().iter().map(|r| r.id()).collect()
    }
    fn apply(&self, fixture: &mut ReachFixture) -> Applied {
        fixture.probe = Box::new(Careless);
        Applied::Yes
    }
}

#[tokio::test]
async fn the_client_of_this_crate_conforms() {
    let report = check_reach().await;
    assert!(report.is_conformant(), "{:?}", report.failures);
}

#[tokio::test]
async fn every_rule_can_fail() {
    let mutants: Vec<Box<dyn Mutant<ReachFixture>>> = vec![Box::new(BecomesCareless)];
    let fresh = || Box::new(ReachFixture::new());
    let report = prove(&ReachSuite, &fresh, &mutants, &Options::default()).await;
    assert!(report.is_proven(), "{report:?}");
}
