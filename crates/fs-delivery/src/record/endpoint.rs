//! The address of a source as a template, checked once.
//!
//! Pattern: Value object (parse, don't validate) + Template – the URL as the provider publishes it, with named
//! slots (`{z}`, `{x}`, `{y}`); the secret is never in it, the address that goes on the wire is made by filling.

use fs_kernel_types::coded::Coded;

use std::fmt;

use super::slot::secret_shaped_value;
use super::slot_value::SlotValue;
use crate::{DeliveryCode, RemoteAddress, RemoteRules, SourceId};

/// Names of query parameters that carry a key; a template never holds one (a floor, stricter yes, weaker never).
const SECRET_PARAMS: &[&str] = &[
    "key",
    "apikey",
    "api_key",
    "api-key",
    "token",
    "access_token",
    "accesstoken",
    "auth",
    "authorization",
    "secret",
    "password",
    "passwd",
    "signature",
    "sig",
];

fn template_error() -> Coded<DeliveryCode> {
    Coded::new(DeliveryCode::EndpointTemplate)
}

/// Pattern: Value object – the name of one slot of an endpoint template: 1 to 16 characters of `a-z` and `0-9`.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Placeholder(String);

impl Placeholder {
    /// The slot named `text`.
    ///
    /// # Errors
    /// `endpoint-template`: empty, too long, or with a character a slot name must not have.
    pub fn parse(text: &str) -> Result<Self, Coded<DeliveryCode>> {
        let plain = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit();
        if text.is_empty() || text.len() > 16 || !text.chars().all(plain) {
            return Err(template_error());
        }
        Ok(Self(text.to_owned()))
    }

    fn marker(&self) -> String {
        format!("{{{}}}", self.0)
    }
}

/// Pattern: Value object – what goes into the slots of one request (indices of a tile, a language, a layer).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Filling(Vec<(Placeholder, SlotValue)>);

impl Filling {
    /// Nothing filled.
    #[must_use]
    pub fn empty() -> Self {
        Self::default()
    }

    /// The same filling with `value` in `slot`.
    #[must_use]
    pub fn with(mut self, slot: Placeholder, value: SlotValue) -> Self {
        self.0.push((slot, value));
        self
    }
}

/// Pattern: Value object + Template – an address with slots. The query holds no secret (a key placement is the
/// record's `SecretPlacement`, applied at send time); the host is checked by the rules like any address.
#[derive(Clone, PartialEq, Eq)]
pub struct EndpointTemplate {
    id: SourceId,
    wire: String,
    slots: Vec<Placeholder>,
}

impl EndpointTemplate {
    /// Reads `wire` (a URL with `{name}` slots) and asks `rules`.
    ///
    /// # Errors
    /// The refusals of [`RemoteAddress::parse`]; `endpoint-template`: an unclosed slot, a slot twice, a slot in the
    /// host; `endpoint-secret`: a query parameter that looks like a key (`key`, `token`, `apikey`, `access_token`, ...)
    /// or a value that is secret-shaped.
    pub fn parse(wire: &str, rules: &RemoteRules) -> Result<Self, Coded<DeliveryCode>> {
        let slots = slots_of(wire)?;
        if authority(wire).contains(['{', '}']) {
            return Err(template_error());
        }
        if has_secret_query(wire) {
            return Err(Coded::new(DeliveryCode::EndpointSecret));
        }
        let address = RemoteAddress::parse(wire, rules)?;
        Ok(Self {
            id: address.id(),
            wire: wire.to_owned(),
            slots,
        })
    }

    /// Who the source is: the shown form of the template, never a key.
    #[must_use]
    pub fn id(&self) -> &SourceId {
        &self.id
    }

    /// The slots, in the order they stand in the address.
    #[must_use]
    pub fn slots(&self) -> &[Placeholder] {
        &self.slots
    }

    /// Whether the template holds no key and no slot in the host: what `parse` guaranteed, asked again by the kit.
    #[must_use]
    pub fn is_clean(&self) -> bool {
        !authority(&self.wire).contains(['{', '}']) && !has_secret_query(&self.wire)
    }

    /// A template that skipped `parse`, so a test can show the kit refuses it.
    #[cfg(all(test, feature = "conformance"))]
    pub(crate) fn unchecked(wire: &str, id: SourceId) -> Self {
        Self {
            id,
            wire: wire.to_owned(),
            slots: Vec::new(),
        }
    }

    /// The template as the provider publishes it (it holds no key), for a record file.
    #[must_use]
    pub fn template(&self) -> &str {
        &self.wire
    }

    /// The address of one request.
    ///
    /// # Errors
    /// `endpoint-template`: a slot without a value, a value for a slot the template does not have or twice; the
    /// refusals of [`RemoteAddress::parse`] on the filled address.
    pub fn address(
        &self,
        filling: &Filling,
        rules: &RemoteRules,
    ) -> Result<RemoteAddress, Coded<DeliveryCode>> {
        let mut filled = self.wire.clone();
        for (index, (slot, _)) in filling.0.iter().enumerate() {
            let unknown = !self.slots.contains(slot);
            let twice = filling.0[..index]
                .iter()
                .any(|(earlier, _)| earlier == slot);
            if unknown || twice {
                return Err(template_error());
            }
        }
        for slot in &self.slots {
            let value = filling
                .0
                .iter()
                .find(|(given, _)| given == slot)
                .map(|(_, value)| value)
                .ok_or_else(template_error)?;
            filled = filled.replace(&slot.marker(), value.as_str());
        }
        RemoteAddress::parse(&filled, rules)
    }

    /// The address with every slot at `0`: what the checks measure the host and the scheme against.
    ///
    /// # Errors
    /// The refusals of [`RemoteAddress::parse`].
    pub fn probe(&self, rules: &RemoteRules) -> Result<RemoteAddress, Coded<DeliveryCode>> {
        let filling = self
            .slots
            .iter()
            .cloned()
            .fold(Filling::empty(), |all, slot| {
                all.with(slot, SlotValue::number(0))
            });
        self.address(&filling, rules)
    }
}

impl fmt::Debug for EndpointTemplate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "EndpointTemplate({})", self.id)
    }
}

/// The slots of `wire` in order; a slot that is not closed, closed twice or named twice is refused.
fn slots_of(wire: &str) -> Result<Vec<Placeholder>, Coded<DeliveryCode>> {
    let mut slots: Vec<Placeholder> = Vec::new();
    let mut rest = wire;
    while let Some(at) = rest.find(['{', '}']) {
        if rest.as_bytes()[at] == b'}' {
            return Err(template_error());
        }
        let after = &rest[at + 1..];
        let close = after.find('}').ok_or_else(template_error)?;
        let slot = Placeholder::parse(&after[..close])?;
        if slots.contains(&slot) {
            return Err(template_error());
        }
        slots.push(slot);
        rest = &after[close + 1..];
    }
    Ok(slots)
}

/// The part between `://` and the first `/`, `?` or `#`.
fn authority(wire: &str) -> &str {
    let after = wire.split_once("://").map_or("", |(_, rest)| rest);
    after.split(['/', '?', '#']).next().unwrap_or("")
}

/// Whether the query names a key parameter or holds a key-shaped value.
fn has_secret_query(wire: &str) -> bool {
    let Some((_, query)) = wire.split_once('?') else {
        return false;
    };
    let query = query.split('#').next().unwrap_or("");
    query.split('&').any(|pair| {
        let (name, value) = pair.split_once('=').unwrap_or((pair, ""));
        SECRET_PARAMS.contains(&name.to_ascii_lowercase().as_str())
            || (!value.contains('{') && secret_shaped_value(value))
    })
}
