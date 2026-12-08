//! The secret of a source.
//!
//! Pattern: Strategy (port) – the vault gives the secret at request time; no source record or setting holds it.

use std::fmt;

use crate::SourceId;

/// Pattern: Newtype with a guard – wiped when dropped, `Debug` prints `***`, no `Display`, no `Clone`.
pub struct Secret(fs_types::Secret<String>);

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("***")
    }
}

/// Pattern: Strategy (port) – a secret for a source, given at request time.
pub trait Credential: Send + Sync {
    /// The secret for `to`, if there is one for exactly this source.
    fn attach(&self, to: &SourceId) -> Option<Secret>;
}
