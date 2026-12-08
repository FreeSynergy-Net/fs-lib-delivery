//! The shipped defaults, read from `catalog/settings.toml`.
//!
//! Pattern: Adapter – the settings declarations onto [`RemoteRuleValues`].

use std::time::Duration;

use toml::{Table, Value};

use super::{PlainHttp, RemoteRuleValues};

/// The declaration file this crate ships.
const CATALOG: &str = include_str!("../../catalog/settings.toml");

/// The default of every declaration; `None` if one is missing or of another type.
pub(super) fn shipped() -> Option<RemoteRuleValues> {
    let file: Table = CATALOG.parse().ok()?;
    let settings = file.get("setting")?.as_array()?;
    let default = |name: &str| -> Option<&Value> {
        let key = format!("fs.delivery.remote.{name}");
        let entry = settings
            .iter()
            .find(|s| s.get("key").and_then(Value::as_str) == Some(key.as_str()))?;
        entry.get("schema")?.get("default")
    };
    let seconds = |name| {
        let n = default(name)?.as_integer()?;
        u64::try_from(n).ok().map(Duration::from_secs)
    };
    let words = |name| {
        let text = default(name)?.as_str()?;
        Some(text.split_whitespace().map(str::to_owned).collect())
    };
    Some(RemoteRuleValues {
        connect: seconds("connect-seconds")?,
        read: seconds("read-seconds")?,
        request: seconds("request-seconds")?,
        redirects: u8::try_from(default("redirects")?.as_integer()?).ok()?,
        plain_http: if default("plain-http")?.as_bool()? {
            PlainHttp::Allowed
        } else {
            PlainHttp::Refused
        },
        forbidden_hosts: words("forbidden-hosts")?,
        generic_agents: words("generic-agents")?,
    })
}
