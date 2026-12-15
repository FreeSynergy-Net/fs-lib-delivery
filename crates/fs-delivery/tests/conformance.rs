//! A source of every kind of id runs the kit; mutants prove the rules can fail.
//!
//! Pattern: Test Double (mutant) – spoiled fixtures show that each rule can fail.

use std::sync::atomic::{AtomicBool, Ordering};

use fs_delivery::kit::{SourcedFixture, SourcedSuite, check_sourced};
use fs_delivery::{Permission, Reach, RemoteAddress, RemoteRules, SourceId, Sourced, Terms};
use fs_kernel_types_conformance::{Applied, Mutant, MutantId, Options, RuleId, prove};

struct Fixed(SourceId, Terms);

impl Sourced for Fixed {
    fn id(&self) -> &SourceId {
        &self.0
    }
    fn terms(&self) -> &Terms {
        &self.1
    }
    fn reach(&self) -> Reach {
        Reach::Device
    }
}

/// Answers other terms on every second call.
struct Fickle {
    id: SourceId,
    terms: [Terms; 2],
    other: AtomicBool,
}

impl Sourced for Fickle {
    fn id(&self) -> &SourceId {
        &self.id
    }
    fn terms(&self) -> &Terms {
        &self.terms[usize::from(self.other.fetch_xor(true, Ordering::SeqCst))]
    }
    fn reach(&self) -> Reach {
        Reach::Network
    }
}

#[tokio::test]
async fn local_and_remote_ids_conform() {
    let rules = RemoteRules::default();
    let remote = RemoteAddress::parse("https://example.org/a@b?k=secret#c", &rules).unwrap();
    for id in [remote.id(), SourceId::local("/home/me@x/#1?.pm").unwrap()] {
        let report = check_sourced(&Fixed(id, Terms::default())).await;
        assert!(report.is_conformant(), "{:?}", report.failures);
    }
}

struct Becomes {
    rule: &'static str,
    spoil: fn(&mut SourcedFixture<'_>),
}

impl<'a> Mutant<SourcedFixture<'a>> for Becomes {
    fn id(&self) -> MutantId {
        MutantId::new(self.rule)
    }
    fn must_fail(&self) -> Vec<RuleId> {
        vec![RuleId::new(self.rule)]
    }
    fn apply(&self, fixture: &mut SourcedFixture<'a>) -> Applied {
        (self.spoil)(fixture);
        Applied::Yes
    }
}

fn fickle() -> &'static dyn Sourced {
    Box::leak(Box::new(Fickle {
        id: SourceId::local("fickle").unwrap(),
        terms: [
            Terms::default(),
            Terms::new(
                Permission::Allowed,
                Permission::Allowed,
                Permission::Allowed,
            ),
        ],
        other: AtomicBool::new(false),
    }))
}

#[tokio::test]
async fn every_rule_can_fail() {
    let good: &'static dyn Sourced = Box::leak(Box::new(Fixed(
        SourceId::local("good").unwrap(),
        Terms::default(),
    )));
    let mutants: Vec<Box<dyn Mutant<SourcedFixture<'static>>>> = vec![
        Box::new(Becomes {
            rule: "sourced.shown-id-is-clean",
            spoil: |f| f.shown = "https://me@example.org/a?k=1".into(),
        }),
        Box::new(Becomes {
            rule: "sourced.terms-are-stable",
            spoil: |f| f.source = fickle(),
        }),
    ];
    let fresh = move || Box::new(SourcedFixture::new(good));
    let report = prove(&SourcedSuite, &fresh, &mutants, &Options::default()).await;
    assert!(report.is_proven(), "{report:?}");
}
