//! The address of a source as a template, checked once.
//!
//! Pattern: Value object (parse, don't validate) + Template – the URL as the provider publishes it, with named
//! slots (`{z}`, `{x}`, `{y}`); the secret is never in it, the address that goes on the wire is made by filling.

use fs_kernel_types::coded::Coded;

use crate::{DeliveryCode, RemoteAddress, RemoteRules, SourceId};

/// Pattern: Value object – the name of one slot of an endpoint template: 1 to 16 characters of `a-z` and `0-9`.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Placeholder(String);

impl Placeholder {
    /// The slot named `text`.
    ///
    /// # Errors
    /// `endpoint-template`: empty, too long, or with a character a slot name must not have.
    pub fn parse(text: &str) -> Result<Self, Coded<DeliveryCode>> {
        let _ = text;
        todo!("SC-3")
    }
}

/// Pattern: Value object – what goes into the slots of one request (indices of a tile, a subdomain number).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Filling(Vec<(Placeholder, u32)>);

impl Filling {
    /// Nothing filled.
    #[must_use]
    pub fn empty() -> Self {
        Self::default()
    }

    /// The same filling with `value` in `slot`.
    #[must_use]
    pub fn with(mut self, slot: Placeholder, value: u32) -> Self {
        self.0.push((slot, value));
        self
    }
}

/// Pattern: Value object + Template – an address with slots. The query holds no secret (a key placement is the
/// record's `SecretPlacement`, applied at send time); the host is checked by the rules like any address.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EndpointTemplate {
    id: SourceId,
    slots: Vec<Placeholder>,
}

impl EndpointTemplate {
    /// Reads `wire` (a URL with `{name}` slots) and asks `rules`.
    ///
    /// # Errors
    /// The refusals of [`RemoteAddress::parse`]; `endpoint-template`: an unclosed slot, a slot twice, a slot in the
    /// host; `endpoint-secret`: a query parameter that looks like a key (`key`, `token`, `apikey`, `access_token`, ...).
    pub fn parse(wire: &str, rules: &RemoteRules) -> Result<Self, Coded<DeliveryCode>> {
        let _ = (wire, rules);
        todo!("SC-3")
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

    /// The address of one request.
    ///
    /// # Errors
    /// `endpoint-template`: a slot without a value, a value for a slot the template does not have; the refusals of
    /// [`RemoteAddress::parse`] on the filled address.
    pub fn address(
        &self,
        filling: &Filling,
        rules: &RemoteRules,
    ) -> Result<RemoteAddress, Coded<DeliveryCode>> {
        let _ = (filling, rules);
        todo!("SC-3")
    }
}
