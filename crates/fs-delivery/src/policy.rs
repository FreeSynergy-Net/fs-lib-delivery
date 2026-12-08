//! Usage-policy checks for remote sources.
//!
//! Pattern: Specification – small pure functions applied before any request is sent, so a forbidden configuration
//! never reaches the network. The floor lists below hold whatever a profile says.

use url::Url;

use crate::{DeliveryCode, PlainHttp, RemoteRules};

/// Hosts that are always refused, with their subdomains: the OSMF raster tile servers forbid bulk and offline use.
pub(crate) const FORBIDDEN_HOSTS: &[&str] = &["tile.openstreetmap.org", "tile.osm.org"];

/// Library defaults that are never an application's User-Agent.
pub(crate) const GENERIC_AGENTS: &[&str] = &[
    "reqwest",
    "curl/",
    "python-requests",
    "okhttp",
    "go-http-client",
    "java/",
];

/// `example.org.` is the same host as `example.org`.
pub(crate) fn plain_host(host: &str) -> String {
    host.trim_end_matches('.').to_ascii_lowercase()
}

/// Parse and validate a source URL. The failure never repeats the text.
pub(crate) fn check_url(url: &str, rules: &RemoteRules) -> Result<Url, DeliveryCode> {
    let url = Url::parse(url).map_err(|_| DeliveryCode::BadAddress)?;
    check_parsed(&url, rules)?;
    Ok(url)
}

/// The rules for a URL that is already read: userinfo, scheme, forbidden hosts.
pub(crate) fn check_parsed(url: &Url, rules: &RemoteRules) -> Result<(), DeliveryCode> {
    if !url.username().is_empty() || url.password().is_some() {
        return Err(DeliveryCode::Userinfo);
    }
    match url.scheme() {
        "https" => {}
        "http" if rules.plain_http() == PlainHttp::Allowed => {}
        "http" => return Err(DeliveryCode::PlainHttp),
        _ => return Err(DeliveryCode::Scheme),
    }
    let host = plain_host(url.host_str().ok_or(DeliveryCode::BadAddress)?);
    if rules
        .forbidden_hosts()
        .any(|h| host == h || host.ends_with(&format!(".{h}")))
    {
        return Err(DeliveryCode::ForbiddenHost);
    }
    Ok(())
}

/// The URL as it may be shown: what it names, without credentials, query or fragment.
pub(crate) fn public_id(url: &Url) -> String {
    let mut shown = url.clone();
    let _ = shown.set_username("");
    let _ = shown.set_password(None);
    shown.set_query(None);
    shown.set_fragment(None);
    shown.to_string()
}

/// A redirect may stay on its host and port and not lose TLS, or go from http on 80 to https on 443;
/// the target passes the same checks as the start.
pub(crate) fn redirect_allowed(from: &Url, to: &Url, rules: &RemoteRules) -> bool {
    let host = |u: &Url| u.host_str().map(plain_host);
    let (ports, schemes) = (
        (from.port_or_known_default(), to.port_or_known_default()),
        (from.scheme(), to.scheme()),
    );
    let same_service = ports.0 == ports.1 && schemes.0 == schemes.1;
    let upgrade = schemes == ("http", "https") && ports == (Some(80), Some(443));
    host(from) == host(to) && (same_service || upgrade) && check_parsed(to, rules).is_ok()
}

/// Reject empty or library-default User-Agents, and what no header can hold.
pub(crate) fn check_user_agent(ua: &str, rules: &RemoteRules) -> Result<(), DeliveryCode> {
    let l = ua.trim().to_ascii_lowercase();
    if l.len() < 5
        || !ua.bytes().all(|b| b == b' ' || b.is_ascii_graphic())
        || rules.generic_agents().any(|g| l.starts_with(g))
    {
        return Err(DeliveryCode::UserAgent);
    }
    Ok(())
}

#[cfg(test)]
mod tests;
