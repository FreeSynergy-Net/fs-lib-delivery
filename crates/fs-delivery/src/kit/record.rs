//! The rules of a source record (cut `CUT-map-sources-catalog.md` section 5).
//!
//! Pattern: Strategy – each rule is one promise of a record; every kind that extends [`SourceRecord`] runs the same
//! rules through [`Recorded`]. A hostile record per rule proves each row can fail (`record/tests.rs`).

mod rows;
#[cfg(test)]
pub(in crate::kit) mod tests;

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
/// - `record.secret-not-in-query`: a `Query` placement is refused when the provider also offers a header;
/// - `record.kind-is-checked-name`: the kind a record says it is is a checked registry name;
/// - `record.host-supplied-claims-nothing`: a record the host supplied reports no licence, no check and no page it does
///   not have (the rows that need a licence or a check apply to catalogued records only).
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
                rows::endpoint_has_no_secret,
            ),
            promise(
                "record.terms-complete",
                DeliveryKitCode::Terms,
                rows::terms_complete,
            ),
            promise(
                "record.attribution-present",
                DeliveryKitCode::Credit,
                rows::attribution_present,
            ),
            promise(
                "record.licence-resolves",
                DeliveryKitCode::Licence,
                rows::licence_resolves,
            ),
            promise(
                "record.credential-is-slot",
                DeliveryKitCode::Slot,
                rows::credential_is_slot,
            ),
            promise(
                "record.forbidden-host-floor",
                DeliveryKitCode::Floor,
                rows::forbidden_host_floor,
            ),
            promise(
                "record.unverified-not-enabled",
                DeliveryKitCode::Unverified,
                rows::unverified_not_enabled,
            ),
            promise("record.stale", DeliveryKitCode::Stale, rows::stale),
            promise(
                "record.secret-not-in-query",
                DeliveryKitCode::Query,
                rows::secret_not_in_query,
            ),
            promise(
                "record.kind-is-checked-name",
                DeliveryKitCode::Kind,
                rows::kind_is_checked_name,
            ),
            promise(
                "record.host-supplied-claims-nothing",
                DeliveryKitCode::Origin,
                rows::host_supplied_claims_nothing,
            ),
        ]
    }
}
