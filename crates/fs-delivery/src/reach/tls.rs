//! The TLS of the client.
//!
//! Pattern: Factory Method – one place builds the configuration, with its own provider (`aws-lc-rs`) and the verifier
//! of the platform. Never `install_default`: a library does not choose for the program.

use std::sync::Arc;

use fs_kernel_types::coded::Coded;
use rustls::ClientConfig;
use rustls::crypto::{CryptoProvider, aws_lc_rs};
use rustls_platform_verifier::BuilderVerifierExt;

use crate::DeliveryCode;

/// The one provider of this crate: the one rustls supports, with a post-quantum key exchange first (see README,
/// "TLS").
pub(crate) fn provider() -> Arc<CryptoProvider> {
    Arc::new(aws_lc_rs::default_provider())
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

#[cfg(test)]
mod tests {
    use rustls::NamedGroup;

    use super::*;

    #[test]
    fn the_first_key_exchange_offered_is_post_quantum() {
        let first = provider().kx_groups.first().map(|g| g.name());
        assert_eq!(first, Some(NamedGroup::X25519MLKEM768));
    }
}
