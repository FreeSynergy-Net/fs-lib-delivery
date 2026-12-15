//! The promises of a chain, one scenario each.
//!
//! Pattern: Specification – each function builds a few scripted sources, runs the chain over them and answers "did
//! the chain keep this promise".

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

use fs_kernel_types_conformance::{Rule, RuleId};

use super::fixture::{Reply, Scripted, Spec, want};
use super::{Ask, ChainFixture, ChainSubject};
use crate::{
    Answered, ChainOrder, Reach, RefusalReason, Refusals, SourceId, Sourced, Status, Use, Want,
};

/// What a run of the chain gave: who was asked, in which order, and the answer.
struct Outcome {
    asked: Vec<String>,
    result: Result<Answered<Reply>, Refusals>,
    ignored: usize,
}

fn id(name: &str) -> SourceId {
    SourceId::local(name).unwrap_or_else(|_| unreachable!("a plain name"))
}

/// Makes `specs`, builds the chain in `order`, asks for `want`; a source named in `script` fails as told, the others
/// answer.
async fn run<C: ChainSubject>(
    subject: &C,
    specs: Vec<Spec>,
    order: &[&str],
    want: &Want,
    script: &[(&str, Scripted)],
) -> Outcome {
    let sources = specs.into_iter().map(|spec| subject.make(spec)).collect();
    let order = ChainOrder::new(order.iter().map(|name| id(name)).collect());
    let chain = subject.chain(sources, order);
    let ignored = chain.ignored().len();
    let asked = Rc::new(RefCell::new(Vec::new()));
    let script: HashMap<String, Scripted> = script
        .iter()
        .map(|(name, how)| ((*name).to_owned(), *how))
        .collect();
    let log = Rc::clone(&asked);
    let ask: Ask<C::Source> = Box::new(move |source: Arc<C::Source>| {
        let shown = source.id().to_string();
        log.borrow_mut().push(shown.clone());
        let answer = script
            .get(&shown)
            .map_or_else(|| Ok(Reply(source.id().clone())), |how| Err(*how));
        Box::pin(async move { answer })
    });
    let result = subject.first(chain.candidates(want), ask).await;
    let asked = asked.borrow().clone();
    Outcome {
        asked,
        result,
        ignored,
    }
}

impl Outcome {
    fn refusals(&self) -> Option<&Refusals> {
        self.result.as_ref().err()
    }

    fn reason(&self, name: &str) -> Option<&RefusalReason> {
        self.refusals()?.reason_of(&id(name))
    }

    fn asked_exactly(&self, names: &[&str]) -> bool {
        self.asked == names
    }
}

/// An enabled source of kind `tile`; a row spoils the one thing it checks.
fn spec(name: &str) -> Spec {
    Spec::new(name)
}

const NEXT: Scripted = Scripted::Next;

async fn order_respected<C: ChainSubject>(subject: &C) -> bool {
    let specs = vec![spec("d"), spec("b"), spec("a"), spec("c")];
    let script = [("a", NEXT), ("b", NEXT), ("c", NEXT), ("d", NEXT)];
    let out = run(subject, specs, &["c", "a", "zz"], &want(), &script).await;
    out.asked_exactly(&["c", "a", "b", "d"]) && out.ignored == 1
}

async fn other_kind_not_asked<C: ChainSubject>(subject: &C) -> bool {
    let specs = vec![spec("a").of_kind("icon-set"), spec("b")];
    let out = run(subject, specs, &[], &want(), &[("b", NEXT)]).await;
    out.asked_exactly(&["b"]) && out.reason("a") == Some(&RefusalReason::OtherKind)
}

async fn not_enabled_not_asked<C: ChainSubject>(subject: &C) -> bool {
    let specs = vec![
        spec("a").with_status(Status::Unverified),
        spec("b").with_status(Status::Disabled),
        spec("c"),
    ];
    let out = run(subject, specs, &[], &want(), &[("c", NEXT)]).await;
    out.asked_exactly(&["c"])
        && out.reason("a") == Some(&RefusalReason::Unverified)
        && out.reason("b") == Some(&RefusalReason::Disabled)
}

async fn scope_no_not_asked<C: ChainSubject>(subject: &C) -> bool {
    let specs = vec![spec("a").closed(), spec("b")];
    let out = run(subject, specs, &[], &want(), &[("b", NEXT)]).await;
    out.asked_exactly(&["b"]) && matches!(out.reason("a"), Some(RefusalReason::NotCovered(_)))
}

async fn terms_forbid_not_asked<C: ChainSubject>(subject: &C) -> bool {
    let cache = Want::new(want().kind().clone(), Use::Cache, Reach::Network);
    let specs = vec![spec("a").forbidding(), spec("b")];
    let out = run(subject, specs, &[], &cache, &[("b", NEXT)]).await;
    out.asked_exactly(&["b"]) && out.reason("a") == Some(&RefusalReason::TermsForbid(Use::Cache))
}

async fn install_clone_refused<C: ChainSubject>(subject: &C) -> bool {
    // The sources of the kit carry no install or clone cell: both uses are refused, never asked.
    for usage in [Use::Install, Use::Clone] {
        let wanted = Want::new(want().kind().clone(), usage, Reach::Network);
        let out = run(subject, vec![spec("a"), spec("b")], &[], &wanted, &[]).await;
        if !out.asked.is_empty() || out.reason("a") != Some(&RefusalReason::TermsForbid(usage)) {
            return false;
        }
    }
    true
}

async fn reach_capped_not_asked<C: ChainSubject>(subject: &C) -> bool {
    let capped = Want::new(want().kind().clone(), Use::Show, Reach::Provider);
    let specs = vec![spec("a").reached(Reach::Network), spec("b")];
    let out = run(subject, specs, &[], &capped, &[("b", NEXT)]).await;
    out.asked_exactly(&["b"])
        && out.reason("a") == Some(&RefusalReason::ReachCapped(Reach::Network))
}

async fn next_goes_on_final_stops<C: ChainSubject>(subject: &C) -> bool {
    let specs = || vec![spec("a"), spec("b"), spec("c"), spec("d")];
    let stopped = run(
        subject,
        specs(),
        &[],
        &want(),
        &[("a", NEXT), ("b", Scripted::Final)],
    )
    .await;
    let went_on = run(subject, specs(), &[], &want(), &[("a", NEXT)]).await;
    stopped.asked_exactly(&["a", "b"])
        && stopped.reason("c") == Some(&RefusalReason::Stopped)
        && went_on.asked_exactly(&["a", "b"])
        && went_on
            .result
            .as_ref()
            .is_ok_and(|answer| answer.by == id("b"))
}

async fn fallback_exact<C: ChainSubject>(subject: &C) -> bool {
    let first = run(subject, vec![spec("a"), spec("b")], &[], &want(), &[]).await;
    let second = run(
        subject,
        vec![spec("a"), spec("b")],
        &[],
        &want(),
        &[("a", NEXT)],
    )
    .await;
    let first_is_no_fallback = first
        .result
        .as_ref()
        .is_ok_and(|a| !a.fallback && a.by == id("a"));
    let second_is_fallback = second
        .result
        .as_ref()
        .is_ok_and(|a| a.fallback && a.by == id("b"));
    first_is_no_fallback && second_is_fallback
}

async fn fallback_from_first_usable<C: ChainSubject>(subject: &C) -> bool {
    // Left out before the asking: the answer of the first source that IS asked is no fallback, whoever that is.
    let specs = vec![spec("a").closed(), spec("b")];
    let out = run(subject, specs, &[], &want(), &[]).await;
    out.asked.len() == 1 && out.result.as_ref().is_ok_and(|a| !a.fallback)
}

async fn every_source_named<C: ChainSubject>(subject: &C) -> bool {
    // Every source ends as a refusal here, asked or not.
    let specs = vec![spec("a").closed(), spec("b"), spec("c"), spec("d")];
    let script = [
        ("a", NEXT),
        ("b", NEXT),
        ("c", Scripted::Final),
        ("d", NEXT),
    ];
    let out = run(subject, specs, &[], &want(), &script).await;
    out.refusals().is_some_and(|r| r.len() == 4)
        && ["a", "b", "c", "d"]
            .iter()
            .all(|name| out.reason(name).is_some())
}

async fn vault_untouched<C: ChainSubject>(subject: &C) -> bool {
    let specs = vec![spec("a").closed(), spec("b"), spec("c")];
    let _ = run(subject, specs, &[], &want(), &[("b", NEXT)]).await;
    subject.vault_calls() == 0
}

/// The rows, in the order they run.
pub(super) fn all<'a, C: ChainSubject>() -> Vec<Box<dyn Rule<ChainFixture<'a, C>>>> {
    vec![
        row!("chain.order-respected", order_respected),
        row!("chain.other-kind-not-asked", other_kind_not_asked),
        row!("chain.not-enabled-not-asked", not_enabled_not_asked),
        row!("chain.scope-no-not-asked", scope_no_not_asked),
        row!("chain.terms-forbid-not-asked", terms_forbid_not_asked),
        row!("chain.reach-capped-not-asked", reach_capped_not_asked),
        row!("chain.install-clone-refused", install_clone_refused),
        row!("chain.next-goes-on-final-stops", next_goes_on_final_stops),
        row!("chain.fallback-exact", fallback_exact),
        row!(
            "chain.fallback-from-first-usable",
            fallback_from_first_usable
        ),
        row!("chain.every-source-named", every_source_named),
        row!("chain.vault-untouched", vault_untouched),
    ]
}
