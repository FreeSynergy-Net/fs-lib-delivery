//! A record written as TOML.
//!
//! Pattern: Adapter (outer edge) – the objects turned into the open format, one file per record; no secret is in a
//! record, so none can be written.

use fs_kernel_types::{BasicValue, LanguageChain, Variants};
use toml::{Table, Value};

use super::source_record::Recorded;
use super::wire::{allowed, reach_text};
use super::{SourceRecord, Status};
use crate::{LoginNeed, PlacementsOffered, SecretPlacement, Sourced, Use};

fn words(items: impl Iterator<Item = String>) -> Value {
    Value::Array(items.map(Value::String).collect())
}

fn name_table(record: &SourceRecord) -> Table {
    let mut name = Table::new();
    name.insert(
        "object".into(),
        Value::String(record.name().name().as_str().to_owned()),
    );
    let mut languages = Table::new();
    for tag in record.name().values().languages() {
        match tag {
            Some(language) => {
                if let Some(text) = record
                    .name()
                    .values()
                    .show(&LanguageChain::new(vec![language.clone()]))
                    .value()
                {
                    languages.insert(language.canonical(), Value::String(text.canonical()));
                }
            }
            None => {
                if let Some(text) = record.name().values().untagged() {
                    name.insert("untagged".into(), Value::String(text.canonical()));
                }
            }
        }
    }
    if !languages.is_empty() {
        name.insert("languages".into(), Value::Table(languages));
    }
    name
}

fn terms_table(record: &SourceRecord, placement: fn(&SecretPlacement) -> String) -> Table {
    let terms = record.terms();
    let mut table = Table::new();
    for (key, use_) in [
        ("cache", Use::Cache),
        ("offline", Use::Offline),
        ("prefetch", Use::Prefetch),
    ] {
        table.insert(key.into(), Value::String(allowed(terms, use_).to_owned()));
    }
    if let Some(credit) = terms.attribution() {
        table.insert("attribution".into(), Value::String(credit.to_string()));
    }
    if let Some(rate) = terms.rate() {
        table.insert(
            "rate-requests".into(),
            Value::Integer(i64::from(rate.requests())),
        );
        let per = i64::try_from(rate.per().as_secs()).unwrap_or(i64::MAX);
        table.insert("rate-per-seconds".into(), Value::Integer(per));
    }
    if let Some(keep) = terms.min_keep() {
        let keep = i64::try_from(keep.as_secs()).unwrap_or(i64::MAX);
        table.insert("min-keep-seconds".into(), Value::Integer(keep));
    }
    if let LoginNeed::Required(chosen) = terms.login() {
        table.insert("login".into(), Value::String(placement(chosen)));
    }
    table
}

/// The record as TOML.
pub(super) fn write(record: &SourceRecord, placement: fn(&SecretPlacement) -> String) -> String {
    let mut table = Table::new();
    table.insert(
        "kind".into(),
        Value::String(record.kind().as_str().to_owned()),
    );
    table.insert(
        "endpoint".into(),
        Value::String(record.endpoint().template().to_owned()),
    );
    if let Some(licence) = record.licence().name() {
        table.insert("licence".into(), Value::String(licence.as_str().to_owned()));
    }
    if !record.origin().needs_catalog_checks() {
        table.insert(
            "origin".into(),
            Value::String(record.origin().as_str().to_owned()),
        );
    }
    let status = match record.status() {
        Status::Unverified => "unverified",
        Status::Enabled => "enabled",
        Status::Disabled => "disabled",
    };
    table.insert("status".into(), Value::String(status.to_owned()));
    table.insert(
        "reach".into(),
        Value::String(reach_text(record.reach()).to_owned()),
    );
    if let Some(slot) = record.credential() {
        table.insert("credential".into(), Value::String(slot.as_str().to_owned()));
    }
    let offered: &PlacementsOffered = record.offered();
    table.insert("offered".into(), words(offered.placements().map(placement)));
    table.insert(
        "unverified".into(),
        words(
            record
                .unverified()
                .open()
                .map(|cell| cell.as_str().to_owned()),
        ),
    );
    table.insert("name".into(), Value::Table(name_table(record)));
    table.insert("terms".into(), Value::Table(terms_table(record, placement)));
    if let Some(checked) = record.checked() {
        let mut one = Table::new();
        one.insert("on".into(), Value::String(checked.on().canonical()));
        one.insert(
            "research".into(),
            Value::String(checked.research().canonical()),
        );
        table.insert("checked".into(), Value::Table(one));
    }
    let pages = record.pages().pages().map(|page| {
        let mut one = Table::new();
        one.insert("page".into(), Value::String(page.page().canonical()));
        one.insert("read-on".into(), Value::String(page.read_on().canonical()));
        Value::Table(one)
    });
    table.insert("pages".into(), Value::Array(pages.collect()));
    toml::to_string(&table).unwrap_or_default()
}
