//! Whether a record may be used.
//!
//! Pattern: State – a record is `Unverified` until every cell is read from an official page, then it may be
//! `Enabled`; a person or the stale rule `Disabled` it. The moves are the record's own (see `SourceRecord`).

/// What a record may do now. A closed set of three; the moves between them are decided in `SourceRecord` only.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Status {
    /// Some cell is unverified: the record is shown in the catalog and used by nobody. The default of a new record.
    #[default]
    Unverified,
    /// Every cell is verified and the check is not stale: the chain may use it.
    Enabled,
    /// Turned off by a person or because the check went stale; a re-check can enable it again.
    Disabled,
}
