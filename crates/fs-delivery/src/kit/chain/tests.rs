//! Each row of the chain kit fails on a spoiled subject, and the real chain passes all rows.
//!
//! Pattern: Test Double (mutant) – one mutant per row; the report must name exactly that row.

use std::sync::Arc;

use super::check_chain;
use super::tests_fake::{Mutant, Subject, Vault};

async fn failed(mutant: Option<Mutant>) -> Vec<String> {
    let subject = Subject {
        vault: Arc::new(Vault::default()),
        mutant,
    };
    let report = check_chain(&subject).await;
    assert_eq!(report.checked, 12);
    report
        .failures
        .iter()
        .map(|f| f.rule.as_str().to_owned())
        .collect()
}

async fn only(mutant: Mutant, rule: &str) {
    assert_eq!(failed(Some(mutant)).await, [rule], "{mutant:?}");
}

#[tokio::test]
async fn the_real_chain_keeps_every_promise() {
    assert_eq!(failed(None).await.len(), 0);
}

#[tokio::test]
async fn a_chain_that_ignores_the_profile_fails_the_order_row() {
    only(Mutant::IgnoresOrder, "chain.order-respected").await;
}

#[tokio::test]
async fn a_chain_that_asks_a_source_of_another_kind_fails_the_kind_row() {
    only(Mutant::SkipsGate("kind"), "chain.other-kind-not-asked").await;
}

#[tokio::test]
async fn a_chain_that_asks_a_source_that_is_not_enabled_fails_the_status_row() {
    only(Mutant::SkipsGate("status"), "chain.not-enabled-not-asked").await;
}

#[tokio::test]
async fn a_chain_that_asks_a_source_whose_scope_says_no_fails_the_scope_row() {
    only(Mutant::SkipsGate("scope"), "chain.scope-no-not-asked").await;
}

#[tokio::test]
async fn a_chain_that_asks_a_source_whose_terms_forbid_fails_the_terms_row() {
    // Without the terms question, the install and clone row falls too: it needs the same question.
    assert_eq!(
        failed(Some(Mutant::SkipsGate("terms"))).await,
        [
            "chain.terms-forbid-not-asked",
            "chain.install-clone-refused"
        ]
    );
}

#[tokio::test]
async fn a_chain_that_lets_install_and_clone_pass_fails_the_install_row() {
    only(Mutant::LaxInstall, "chain.install-clone-refused").await;
}

#[tokio::test]
async fn a_chain_that_asks_a_source_past_the_reach_cap_fails_the_reach_row() {
    only(Mutant::SkipsGate("reach"), "chain.reach-capped-not-asked").await;
}

#[tokio::test]
async fn a_loop_that_does_not_stop_at_a_final_answer_fails_the_final_row() {
    only(Mutant::FinalGoesOn, "chain.next-goes-on-final-stops").await;
}

#[tokio::test]
async fn an_answer_that_never_says_fallback_fails_the_fallback_row() {
    only(Mutant::NeverFallback, "chain.fallback-exact").await;
}

#[tokio::test]
async fn a_left_out_source_that_makes_a_fallback_fails_the_first_usable_row() {
    only(
        Mutant::LeftOutMakesFallback,
        "chain.fallback-from-first-usable",
    )
    .await;
}

#[tokio::test]
async fn refusals_that_drop_a_source_fail_the_named_row() {
    only(Mutant::DropsOne, "chain.every-source-named").await;
}

#[tokio::test]
async fn a_source_that_asks_the_vault_fails_the_vault_row() {
    only(Mutant::Logs, "chain.vault-untouched").await;
}
