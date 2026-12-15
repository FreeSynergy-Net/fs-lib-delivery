//! The rules of the range read (`HttpReach::range`), against a loopback server.
//!
//! Pattern: Strategy – each rule is one promise.

mod promises;

use std::future::Future;
use std::pin::Pin;

use async_trait::async_trait;
use fs_kernel_types_conformance::{
    Cx, Options, Report, Rule, RuleId, Suite, SuiteId, Verdict, run,
};

use super::DeliveryKitCode;
use crate::loopback::Loopback;
use crate::{
    ByteRange, DataVersion, DeliveryCode, HttpReach, RangeAnswer, RemoteAddress, SourceKey,
};

/// Pattern: Strategy – what does the reading, so that a mutant can take the place of the real client.
#[async_trait(?Send)]
trait Probe {
    async fn read(
        &self,
        address: &RemoteAddress,
        range: ByteRange,
        key: Option<&SourceKey>,
        expect: Option<&DataVersion>,
    ) -> Result<RangeAnswer, DeliveryCode>;
}

#[async_trait(?Send)]
impl Probe for HttpReach {
    async fn read(
        &self,
        address: &RemoteAddress,
        range: ByteRange,
        key: Option<&SourceKey>,
        expect: Option<&DataVersion>,
    ) -> Result<RangeAnswer, DeliveryCode> {
        self.range(address, range, key, expect)
            .await
            .map_err(|e| e.code())
    }
}

/// What the suite runs on: the loopback server and the client that asks it.
pub struct ReachFixture {
    server: Loopback,
    probe: Box<dyn Probe>,
}

impl ReachFixture {
    /// The client of this crate against a new server, on the running tokio runtime.
    ///
    /// # Panics
    /// Without a tokio runtime or a loopback device.
    #[must_use]
    pub fn new() -> Self {
        let server = Loopback::start();
        let probe = Box::new(server.reach());
        Self { server, probe }
    }
}

impl Default for ReachFixture {
    fn default() -> Self {
        Self::new()
    }
}

/// The suite of the range read.
#[derive(Clone, Copy, Debug, Default)]
pub struct ReachSuite;

/// Runs [`ReachSuite`] on the client of this crate. Needs a tokio runtime.
pub async fn check_reach() -> Report {
    run(&ReachSuite, &mut ReachFixture::new(), &Options::default()).await
}

type Holds = fn(&ReachFixture) -> Pin<Box<dyn Future<Output = bool> + '_>>;

/// One promise.
struct Promise {
    id: &'static str,
    code: DeliveryKitCode,
    holds: Holds,
}

#[async_trait(?Send)]
impl Rule<ReachFixture> for Promise {
    fn id(&self) -> RuleId {
        RuleId::new(self.id)
    }

    async fn check(&self, fixture: &mut ReachFixture, _cx: &Cx) -> Verdict {
        fixture.server.take();
        self.code.unless((self.holds)(fixture).await)
    }
}

impl Suite<ReachFixture> for ReachSuite {
    fn id(&self) -> SuiteId {
        SuiteId::new("delivery.reach")
    }

    fn rules(&self) -> Vec<Box<dyn Rule<ReachFixture>>> {
        let all: [(&'static str, DeliveryKitCode, Holds); 7] = [
            ("reach.never-more-bytes", DeliveryKitCode::Bytes, |f| {
                Box::pin(promises::never_more_bytes(f))
            }),
            ("reach.changed-data-is-told", DeliveryKitCode::Answer, |f| {
                Box::pin(promises::changed_data_is_told(f))
            }),
            ("reach.whole-is-unsupported", DeliveryKitCode::Answer, |f| {
                Box::pin(promises::whole_is_unsupported(f))
            }),
            ("reach.secret-needs-tls", DeliveryKitCode::Tls, |f| {
                Box::pin(promises::secret_needs_tls(f))
            }),
            (
                "reach.secret-goes-where-placed",
                DeliveryKitCode::Placement,
                |f| Box::pin(promises::secret_goes_where_placed(f)),
            ),
            (
                "reach.redirect-takes-no-secret",
                DeliveryKitCode::Redirect,
                |f| Box::pin(promises::redirect_takes_no_secret(f)),
            ),
            (
                "reach.key-fits-its-source-only",
                DeliveryKitCode::Placement,
                |f| Box::pin(promises::key_fits_its_source_only(f)),
            ),
        ];
        all.into_iter()
            .map(|(id, code, holds)| {
                Box::new(Promise { id, code, holds }) as Box<dyn Rule<ReachFixture>>
            })
            .collect()
    }
}

#[cfg(test)]
mod tests;
