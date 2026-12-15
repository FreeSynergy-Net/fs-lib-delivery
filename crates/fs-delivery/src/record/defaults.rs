//! The shipped defaults of the record rules, read from the settings declaration of this crate.
//!
//! Pattern: Repository (read-only) – the numbers are data in `catalog/settings.toml`; this is the one place that
//! reads them, so no number of the limit stands in code.

const DECLARATION: &str = include_str!("../../catalog/settings.toml");

const WARN_KEY: &str = "fs.delivery.record.recheck-after-days";
const DISABLE_KEY: &str = "fs.delivery.record.disable-after-days";

/// The default of the setting `key`, if the declaration has it.
fn default_of(key: &str) -> Option<u32> {
    let table: toml::Table = DECLARATION.parse().ok()?;
    table
        .get("setting")?
        .as_array()?
        .iter()
        .filter_map(toml::Value::as_table)
        .find(|row| row.get("key").and_then(toml::Value::as_str) == Some(key))?
        .get("schema")?
        .get("default")?
        .as_integer()
        .and_then(|days| u32::try_from(days).ok())
}

/// The shipped days to re-check and to disable. Zero when the declaration lacks a value, which `StaleLimit`
/// refuses; the test of the declaration keeps that from happening.
pub(super) fn shipped_days() -> (u32, u32) {
    (
        default_of(WARN_KEY).unwrap_or(0),
        default_of(DISABLE_KEY).unwrap_or(0),
    )
}
