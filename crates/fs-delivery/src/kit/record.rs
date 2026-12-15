//! The rules of a source record (cut `CUT-map-sources-catalog.md` section 5).
//!
//! Pattern: Strategy – each rule is one promise of a record; every kind that extends [`SourceRecord`] runs the same
//! rules through [`Recorded`]. Interfaces only (SC-2): the checks are `todo!()` until SC-3, and mutants come with them.

#![allow(
    clippy::todo,
    clippy::needless_pass_by_value,
    clippy::unused_self,
    reason = "SC-2 delivers interfaces only: every body is todo!() until SC-3 (CUT-map-sources-catalog.md section 6)"
)]

use async_trait::async_trait;
use fs_kernel_license::KnownPolicies;
use fs_kernel_types::Date;
use fs_kernel_types_conformance::{
    Cx, Options, Report, Rule, RuleId, Suite, SuiteId, Verdict, run,
};

use super::DeliveryKitCode;
use crate::{Recorded, RemoteRules, StaleLimit};

/// What the suite needs besides the record: the day, the limits and the rules, all data of the host.
pub struct RecordCase<'a> {
    /// Today, to measure the age of the check.
    pub today: Date,
    /// How old a check may get.
    pub stale: StaleLimit,
    /// The rules of a remote request: the forbidden-host floor holds against them.
    pub rules: &'a RemoteRules,
    /// The licences that are known: a reference that no row answers does not resolve.
    pub licences: &'a dyn KnownPolicies,
}

/// What the suite runs on.
pub struct RecordFixture<'a> {
    /// The record under test.
    pub record: &'a dyn Recorded,
    /// The data around it.
    pub case: RecordCase<'a>,
}

/// The suite every [`Recorded`] runs.
#[derive(Clone, Copy, Debug, Default)]
pub struct RecordSuite;

/// Runs [`RecordSuite`] on `record`. The rules:
/// - `record.endpoint-has-no-secret`: no key in the endpoint template, and it passes `rules`;
/// - `record.terms-complete`: no unknown permission on an enabled record;
/// - `record.attribution-present`: every record that is not public domain asks and shows a credit;
/// - `record.licence-resolves`: the licence reference is answered by `licences`;
/// - `record.credential-is-slot`: a credential is a slot name, never a secret shape;
/// - `record.forbidden-host-floor`: the floor of the rules still refuses the endpoint host where the terms forbid;
/// - `record.unverified-not-enabled`: open cells or no check, and the status is not `Enabled`;
/// - `record.stale`: a check past the disabling limit leaves the record not `Enabled` (the stale check);
/// - `record.secret-not-in-query`: a `Query` placement is refused when the provider also offers a header.
pub async fn check_source_record(record: &dyn Recorded, case: RecordCase<'_>) -> Report {
    let mut fixture = RecordFixture { record, case };
    run(&RecordSuite, &mut fixture, &Options::default()).await
}

/// One promise.
struct Promise {
    id: RuleId,
    code: DeliveryKitCode,
    holds: fn(&RecordFixture<'_>) -> bool,
}

#[async_trait(?Send)]
impl<'a> Rule<RecordFixture<'a>> for Promise {
    fn id(&self) -> RuleId {
        self.id
    }

    async fn check(&self, fixture: &mut RecordFixture<'a>, _cx: &Cx) -> Verdict {
        self.code.unless((self.holds)(fixture))
    }
}

impl<'a> Suite<RecordFixture<'a>> for RecordSuite {
    fn id(&self) -> SuiteId {
        SuiteId::new("delivery.record")
    }

    fn rules(&self) -> Vec<Box<dyn Rule<RecordFixture<'a>>>> {
        let promise = |id: &'static str, code, holds| -> Box<dyn Rule<RecordFixture<'a>>> {
            Box::new(Promise {
                id: RuleId::new(id),
                code,
                holds,
            })
        };
        vec![
            promise(
                "record.endpoint-has-no-secret",
                DeliveryKitCode::Endpoint,
                |_| todo!("SC-3"),
            ),
            promise("record.terms-complete", DeliveryKitCode::Terms, |_| {
                todo!("SC-3")
            }),
            promise(
                "record.attribution-present",
                DeliveryKitCode::Credit,
                |_| todo!("SC-3"),
            ),
            promise("record.licence-resolves", DeliveryKitCode::Licence, |_| {
                todo!("SC-3")
            }),
            promise("record.credential-is-slot", DeliveryKitCode::Slot, |_| {
                todo!("SC-3")
            }),
            promise(
                "record.forbidden-host-floor",
                DeliveryKitCode::Floor,
                |_| todo!("SC-3"),
            ),
            promise(
                "record.unverified-not-enabled",
                DeliveryKitCode::Unverified,
                |_| todo!("SC-3"),
            ),
            promise("record.stale", DeliveryKitCode::Stale, |_| todo!("SC-3")),
            promise("record.secret-not-in-query", DeliveryKitCode::Query, |_| {
                todo!("SC-3")
            }),
        ]
    }
}
