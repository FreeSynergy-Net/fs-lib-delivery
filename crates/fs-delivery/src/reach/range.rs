//! One range read, within the usage policy and the limits.
//!
//! Pattern: Facade over `reqwest` – it stops at what was asked for, puts the secret in the one place the source wants
//! and keeps address and secret out of every error. The only place that decides where a secret goes.

use fs_kernel_decision::Ruling;
use fs_kernel_types::coded::Coded;
use reqwest::header::{AUTHORIZATION, ETAG, HeaderName, HeaderValue, LAST_MODIFIED, RANGE};
use reqwest::{Method, Request, Response, StatusCode};
use zeroize::Zeroizing;

use super::HttpReach;
use crate::{
    ByteRange, DataVersion, DeliveryCode, RangeAnswer, RemoteAddress, SecretPlacement, SourceKey,
};

impl HttpReach {
    /// One range read. Asks the rules for `address` again first: they may be stricter than at parse time. A redirect
    /// is followed only on the same host; a query secret is not put on the new address.
    ///
    /// # Errors
    /// `key-for-other-source`; the refusals of [`crate::RemoteRules::admit`]; `secret-needs-tls` (a key and not `https`, even where plain http
    /// is allowed); `source-modified` (416, or a version other than `expect`); `range-unsupported` (not 206);
    /// `too-many-bytes`; `redirect` (one the rules do not follow); `http` (transport). None names the address or the
    /// secret.
    pub async fn range(
        &self,
        address: &RemoteAddress,
        range: ByteRange,
        key: Option<&SourceKey>,
        expect: Option<&DataVersion>,
    ) -> Result<RangeAnswer, Coded<DeliveryCode>> {
        let request = self.request(address, range, key)?;
        // The cause is looked at, never passed on: it may name the address.
        let response = self.client.execute(request).await.map_err(|cause| {
            if cause.is_redirect() {
                Coded::new(DeliveryCode::Redirect)
            } else {
                transport()
            }
        })?;
        read(response, range, expect).await
    }

    /// The request, checked: nothing leaves the device before this said yes.
    fn request(
        &self,
        address: &RemoteAddress,
        range: ByteRange,
        key: Option<&SourceKey>,
    ) -> Result<Request, Coded<DeliveryCode>> {
        // First: a secret goes to the source it was asked for and to no other.
        if let Some(key) = key
            && *key.source() != address.id()
        {
            return Err(Coded::new(DeliveryCode::KeyForOtherSource));
        }
        match self.rules.admit(address) {
            Ruling::Yes(()) => {}
            Ruling::No(refusal) => return Err(Coded::new(refusal.delivery_code())),
            Ruling::Nothing | Ruling::NotYet(_) => return Err(transport()),
        }
        let mut url = address.url().clone();
        if key.is_some() && url.scheme() != "https" {
            return Err(Coded::new(DeliveryCode::SecretNeedsTls));
        }
        let mut header = None;
        if let Some(key) = key {
            let secret = key.secret().expose_secret();
            match key.placement() {
                SecretPlacement::Bearer => {
                    // Sized once, so that no shorter copy is left behind; wiped when dropped.
                    let mut text = Zeroizing::new(String::with_capacity(7 + secret.len()));
                    text.push_str("Bearer ");
                    text.push_str(secret);
                    header = Some((AUTHORIZATION, sensitive(&text)?));
                }
                SecretPlacement::Header(name) => {
                    let name = HeaderName::from_bytes(name.as_str().as_bytes())
                        .map_err(|_| Coded::new(DeliveryCode::SecretHeader))?;
                    header = Some((name, sensitive(secret)?));
                }
                // Added to this request only: the address, its id and its cache key never hold it.
                SecretPlacement::Query(name) => {
                    url.query_pairs_mut().append_pair(name.as_str(), secret);
                }
            }
        }
        let wanted = format!("bytes={}-{}", range.offset(), range.last());
        let wanted = HeaderValue::try_from(wanted).map_err(|_| transport())?;
        let mut request = Request::new(Method::GET, url);
        request.headers_mut().insert(RANGE, wanted);
        if let Some((name, value)) = header {
            request.headers_mut().insert(name, value);
        }
        Ok(request)
    }
}

/// The answer, if it is the asked part of the expected data.
async fn read(
    mut response: Response,
    range: ByteRange,
    expect: Option<&DataVersion>,
) -> Result<RangeAnswer, Coded<DeliveryCode>> {
    let status = response.status();
    // Asked past the end: the data got smaller since it was last read.
    if status == StatusCode::RANGE_NOT_SATISFIABLE {
        return Err(Coded::new(DeliveryCode::SourceModified));
    }
    if status.is_client_error() || status.is_server_error() {
        return Err(transport());
    }
    if status != StatusCode::PARTIAL_CONTENT {
        return Err(Coded::new(DeliveryCode::RangeUnsupported));
    }
    let headers = response.headers();
    let version = headers
        .get(ETAG)
        .or_else(|| headers.get(LAST_MODIFIED))
        .and_then(|v| v.to_str().ok())
        // One the base cannot keep is no version, not a failure of the read.
        .and_then(|v| DataVersion::parse(v).ok());
    if expect.is_some() && expect != version.as_ref() {
        return Err(Coded::new(DeliveryCode::SourceModified));
    }
    // A length past what this device can count is past what any body can reach.
    let length = usize::try_from(range.length().get()).unwrap_or(usize::MAX);
    let mut body = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|_| transport())? {
        if chunk.len() > length - body.len() {
            return Err(Coded::new(DeliveryCode::TooManyBytes));
        }
        body.extend_from_slice(&chunk);
    }
    RangeAnswer::within(range, body, version)
}

/// The failure of the transport; the cause is dropped, it may name the address.
fn transport() -> Coded<DeliveryCode> {
    Coded::new(DeliveryCode::Http)
}

/// A header value no `Debug` prints.
fn sensitive(value: &str) -> Result<HeaderValue, Coded<DeliveryCode>> {
    let mut value = HeaderValue::from_str(value).map_err(|_| transport())?;
    value.set_sensitive(true);
    Ok(value)
}

#[cfg(test)]
mod tests;
