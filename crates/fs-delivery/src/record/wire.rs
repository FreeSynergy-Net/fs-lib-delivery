//! A record as a TOML file: the one place text comes in and goes out.
//!
//! Pattern: Adapter (outer edge) – import turns foreign text into the objects once (parse, don't validate); export
//! writes the open format. Nothing here decides anything about a record: the objects do.

use std::time::Duration;

use fs_kernel_decision::Ruling;
use fs_kernel_license::LicenseName;
use fs_kernel_types::coded::Coded;
use fs_kernel_types::{
    BasicValue, Date, Language, ObjectName, Reference, Text, TextObject, Translated,
};
use toml::{Table, Value};

use super::kind::SourceKindName;
use super::placement::{placement_from, placement_text};
use super::{
    Cell, Cells, Checked, CredentialSlot, EndpointTemplate, PlacementsOffered, SourcePage,
    SourcePages, SourceRecord, Status,
};
use crate::{
    Attribution, DeliveryCode, LoginNeed, Permission, Rate, Reach, RemoteRules, Terms, Use,
};

fn wire_error() -> Coded<DeliveryCode> {
    Coded::new(DeliveryCode::RecordWire)
}

fn text<'a>(table: &'a Table, key: &str) -> Result<&'a str, Coded<DeliveryCode>> {
    table
        .get(key)
        .and_then(Value::as_str)
        .ok_or_else(wire_error)
}

fn optional<'a>(table: &'a Table, key: &str) -> Result<Option<&'a str>, Coded<DeliveryCode>> {
    table
        .get(key)
        .map(|value| value.as_str().ok_or_else(wire_error))
        .transpose()
}

fn list<'a>(table: &'a Table, key: &str) -> Result<Vec<&'a str>, Coded<DeliveryCode>> {
    let Some(value) = table.get(key) else {
        return Ok(Vec::new());
    };
    value
        .as_array()
        .ok_or_else(wire_error)?
        .iter()
        .map(|item| item.as_str().ok_or_else(wire_error))
        .collect()
}

fn sub<'a>(table: &'a Table, key: &str) -> Result<&'a Table, Coded<DeliveryCode>> {
    table
        .get(key)
        .and_then(Value::as_table)
        .ok_or_else(wire_error)
}

fn basic<V: BasicValue>(text: &str) -> Result<V, Coded<DeliveryCode>> {
    V::parse(text).map_err(|_| wire_error())
}

/// Reads a record. See [`SourceRecord::import`].
pub(super) fn import(wire: &str, rules: &RemoteRules) -> Result<SourceRecord, Coded<DeliveryCode>> {
    let table: Table = wire.parse().map_err(|_| wire_error())?;
    let kind = SourceKindName::parse(text(&table, "kind")?)?;
    let endpoint = EndpointTemplate::parse(text(&table, "endpoint")?, rules)?;
    let supplied = match optional(&table, "origin")? {
        None | Some("catalogued") => false,
        Some("host-supplied") => true,
        Some(_) => return Err(wire_error()),
    };
    let name = name_of(sub(&table, "name")?)?;
    let terms = terms_of(sub(&table, "terms")?)?;
    let mut record = if supplied {
        // A supplied record states no licence and no check: a file that says so is not one.
        if table.contains_key("licence") || table.contains_key("checked") {
            return Err(wire_error());
        }
        SourceRecord::host_supplied(kind, name, endpoint, terms)
    } else {
        let licence = LicenseName::parse(text(&table, "licence")?)
            .map_err(|_| Coded::new(DeliveryCode::LicenceName))?;
        SourceRecord::draft(kind, name, endpoint, terms, licence)
    };
    if let Some(slot) = optional(&table, "credential")? {
        let offered = list(&table, "offered")?
            .into_iter()
            .map(placement_from)
            .collect::<Result<Vec<_>, _>>()?;
        record = record.with_credential(
            CredentialSlot::parse(slot)?,
            PlacementsOffered::new(offered),
        );
    }
    if let Some(reach) = optional(&table, "reach")? {
        record = record.with_reach(reach_of(reach)?);
    }
    let open = list(&table, "unverified")?
        .into_iter()
        .try_fold(Cells::none(), |cells, name| {
            Cell::parse(name).map(|cell| cells.with(cell))
        })?;
    record = record.with_unverified(open).with_pages(pages_of(&table)?);
    if let Some(checked) = table.get("checked") {
        let checked = checked.as_table().ok_or_else(wire_error)?;
        let on: Date = basic(text(checked, "on")?)?;
        let research: Reference = basic(text(checked, "research")?)?;
        record = record.verified(Checked::new(on, research), &Cells::none());
    }
    let default_status = if supplied { "enabled" } else { "unverified" };
    let status = match optional(&table, "status")?.unwrap_or(default_status) {
        "unverified" => Status::Unverified,
        "disabled" => Status::Disabled,
        "enabled" if supplied => Status::Enabled,
        "enabled" if record.unverified().is_complete() && record.checked().is_some() => {
            Status::Enabled
        }
        "enabled" => return Err(Coded::new(DeliveryCode::RecordUnverified)),
        _ => return Err(wire_error()),
    };
    Ok(record.restore(status))
}

fn name_of(name: &Table) -> Result<TextObject, Coded<DeliveryCode>> {
    let object = ObjectName::parse(text(name, "object")?).map_err(|_| wire_error())?;
    let mut values: Translated<Text> = Translated::default();
    if let Some(plain) = optional(name, "untagged")? {
        values.set(None, basic(plain)?);
    }
    if let Some(languages) = name.get("languages") {
        for (tag, value) in languages.as_table().ok_or_else(wire_error)? {
            values.set(
                Some(basic::<Language>(tag)?),
                basic(value.as_str().ok_or_else(wire_error)?)?,
            );
        }
    }
    if values.is_empty() {
        return Err(wire_error());
    }
    Ok(TextObject::new(object, values))
}

fn permission_of(table: &Table, key: &str) -> Result<Permission, Coded<DeliveryCode>> {
    match text(table, key)? {
        "allowed" => Ok(Permission::Allowed),
        "forbidden" => Ok(Permission::Forbidden),
        _ => Err(wire_error()),
    }
}

fn terms_of(table: &Table) -> Result<Terms, Coded<DeliveryCode>> {
    let mut terms = Terms::new(
        permission_of(table, "cache")?,
        permission_of(table, "offline")?,
        permission_of(table, "prefetch")?,
    );
    if let Some(credit) = optional(table, "attribution")? {
        terms = terms.with_attribution(Attribution::new(credit)?);
    }
    if let (Some(requests), Some(seconds)) =
        (table.get("rate-requests"), table.get("rate-per-seconds"))
    {
        let number = |value: &Value| value.as_integer().and_then(|n| u64::try_from(n).ok());
        let requests = number(requests)
            .and_then(|n| u32::try_from(n).ok())
            .ok_or_else(wire_error)?;
        let seconds = number(seconds).ok_or_else(wire_error)?;
        terms = terms.with_rate(Rate::new(requests, Duration::from_secs(seconds))?);
    }
    if let Some(seconds) = table.get("min-keep-seconds") {
        let seconds = seconds
            .as_integer()
            .and_then(|n| u64::try_from(n).ok())
            .ok_or_else(wire_error)?;
        terms = terms.with_min_keep(Duration::from_secs(seconds));
    }
    match optional(table, "login")?.unwrap_or("anonymous") {
        "anonymous" => Ok(terms),
        placement => Ok(terms.with_login(LoginNeed::Required(placement_from(placement)?))),
    }
}

fn reach_of(text: &str) -> Result<Reach, Coded<DeliveryCode>> {
    match text {
        "device" => Ok(Reach::Device),
        "group" => Ok(Reach::Group),
        "own-server" => Ok(Reach::OwnServer),
        "provider" => Ok(Reach::Provider),
        "network" => Ok(Reach::Network),
        _ => Err(wire_error()),
    }
}

fn pages_of(table: &Table) -> Result<SourcePages, Coded<DeliveryCode>> {
    let Some(pages) = table.get("pages") else {
        return Ok(SourcePages::none());
    };
    pages
        .as_array()
        .ok_or_else(wire_error)?
        .iter()
        .try_fold(SourcePages::none(), |all, page| {
            let page = page.as_table().ok_or_else(wire_error)?;
            Ok(all.with(SourcePage::new(
                basic(text(page, "page")?)?,
                basic(text(page, "read-on")?)?,
            )))
        })
}

/// Writes a record. See [`SourceRecord::export`].
pub(super) fn export(record: &SourceRecord) -> String {
    super::export::write(record, placement_text)
}

pub(super) fn reach_text(reach: Reach) -> &'static str {
    match reach {
        Reach::Device => "device",
        Reach::Group => "group",
        Reach::OwnServer => "own-server",
        Reach::Provider => "provider",
        Reach::Network => "network",
    }
}

pub(super) fn allowed(terms: &Terms, use_: Use) -> &'static str {
    if matches!(terms.allows(use_), Ruling::Yes(())) {
        "allowed"
    } else {
        "forbidden"
    }
}
