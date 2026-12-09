//! The TLS of the client.
//!
//! Pattern: Factory Method – one place builds the configuration, with its own provider (`ring`) and the verifier of
//! the platform. Never `install_default`: a library does not choose for the program.

use std::sync::Arc;

use fs_types::coded::Coded;
use rustls::ClientConfig;
use rustls::crypto::CryptoProvider;
use rustls_platform_verifier::BuilderVerifierExt;

use crate::DeliveryCode;

/// The one provider of this crate. rustls marks it deprecated since 0.23.48 because it has no post-quantum key
/// exchange; the other provider is a C library with its own build tools (see README, "TLS").
#[expect(
    deprecated,
    reason = "review K1: ring until a pure-Rust provider is audited"
)]
pub(crate) fn provider() -> Arc<CryptoProvider> {
    Arc::new(rustls::crypto::ring::default_provider())
}

pub(super) fn platform() -> Result<ClientConfig, Coded<DeliveryCode>> {
    let failed = |_: rustls::Error| Coded::new(DeliveryCode::Client);
    Ok(ClientConfig::builder_with_provider(provider())
        .with_safe_default_protocol_versions()
        .map_err(failed)?
        .with_platform_verifier()
        .map_err(failed)?
        .with_no_client_auth())
}
