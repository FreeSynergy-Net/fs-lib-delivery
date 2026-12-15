//! The credits row fails on a surface that hides, cuts, repeats or reorders a line.
//!
//! Pattern: Test Double (mutant) – one hostile surface per way of hiding.

use std::sync::Mutex;

use super::check_credit_surface;
use crate::{Attribution, CreditSurface, Credits, Sourced, Terms};
use crate::{Reach, SourceId};

struct Source(SourceId, Terms);

impl Sourced for Source {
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

fn told() -> Credits {
    let make = |name: &str, credit: &str| {
        Source(
            SourceId::local(name).unwrap(),
            Terms::default().with_attribution(Attribution::new(credit).unwrap()),
        )
    };
    let (a, b) = (make("a", "© Alpha"), make("b", "© Beta"));
    Credits::of(&[&a, &b, &a])
}

/// Shows what it is told, changed by `how`.
struct Surface {
    how: fn(Vec<Attribution>) -> Vec<Attribution>,
    held: Mutex<Credits>,
}

impl CreditSurface for Surface {
    fn show(&self, credits: &Credits) {
        let lines = (self.how)(credits.lines().cloned().collect());
        *self.held.lock().unwrap() = Credits::from_lines(lines);
    }
    fn shown(&self) -> Credits {
        self.held.lock().unwrap().clone()
    }
}

async fn failed(how: fn(Vec<Attribution>) -> Vec<Attribution>) -> bool {
    let surface = Surface {
        how,
        held: Mutex::new(Credits::default()),
    };
    check_credit_surface(&surface, told())
        .await
        .failed(fs_kernel_types_conformance::RuleId::new(
            "credits.never-hidden",
        ))
}

#[test]
fn credits_hold_each_source_once() {
    assert_eq!(told().lines().count(), 2);
}

#[tokio::test]
async fn a_faithful_surface_passes() {
    assert!(!failed(|lines| lines).await);
}

#[tokio::test]
async fn a_surface_that_hides_cuts_repeats_or_reorders_fails() {
    assert!(
        failed(|mut lines| {
            lines.pop();
            lines
        })
        .await,
        "hides"
    );
    assert!(
        failed(|lines| lines
            .into_iter()
            .map(|_| Attribution::new("©").unwrap())
            .collect())
        .await,
        "cuts"
    );
    assert!(
        failed(|mut lines| {
            lines.extend(lines.clone());
            lines
        })
        .await,
        "repeats"
    );
    assert!(
        failed(|mut lines| {
            lines.reverse();
            lines
        })
        .await,
        "reorders"
    );
    assert!(failed(|_| Vec::new()).await, "shows nothing");
}
