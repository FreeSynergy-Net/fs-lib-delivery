//! Where a record comes from.
//!
//! Pattern: State – a record is catalogued (researched, checked, aged by the catalog rules) or supplied by the host
//! (a file or a server the host knows by itself). A closed set of two, decided in these methods only.

/// Where a record comes from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Origin {
    /// An entry of the catalog: licence, check and cells are researched and aged by the catalog rules.
    #[default]
    Catalogued,
    /// Supplied by the host (a configured file or server): no licence, no check, nothing to age; it is never shown as
    /// verified.
    HostSupplied,
}

impl Origin {
    /// Whether the catalog rules (open cells, a check, staleness, a licence) apply to a record of this origin.
    #[must_use]
    pub fn needs_catalog_checks(self) -> bool {
        matches!(self, Self::Catalogued)
    }

    /// The word on the wire.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Catalogued => "catalogued",
            Self::HostSupplied => "host-supplied",
        }
    }
}
