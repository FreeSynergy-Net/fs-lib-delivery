//! The cells of a record that are not read from an official page yet.
//!
//! Pattern: Value object – a name of one field of a record; the set of cells is open (a kind of source adds its own),
//! so a cell is a checked name, never an enum of this crate.

use fs_kernel_types::coded::Coded;

use crate::DeliveryCode;

/// Pattern: Value object – the name of one cell of a record (`endpoint`, `terms`, `licence`, `zoom`, ...): 1 to 32
/// characters of `a-z`, `0-9` and single `-`.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Cell(String);

impl Cell {
    /// The cell named `text`.
    ///
    /// # Errors
    /// `record-cell`: empty, too long, or with a character a name must not have.
    pub fn parse(text: &str) -> Result<Self, Coded<DeliveryCode>> {
        let _ = text;
        todo!("SC-3")
    }

    /// The name, for a file or a message.
    #[must_use]
    pub fn as_str(&self) -> &str {
        todo!("SC-3")
    }
}

/// Pattern: Value object – the cells of one record that are still unverified ("U" in the research). A record with
/// a cell in here is never enabled.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Cells(Vec<Cell>);

impl Cells {
    /// No cell is open.
    #[must_use]
    pub fn none() -> Self {
        Self::default()
    }

    /// The same set with `cell` open.
    #[must_use]
    pub fn with(self, cell: Cell) -> Self {
        let _ = cell;
        todo!("SC-3")
    }

    /// The same set with `cell` verified (taken out).
    #[must_use]
    pub fn verified(self, cell: &Cell) -> Self {
        let _ = cell;
        todo!("SC-3")
    }

    /// Whether every cell is verified.
    #[must_use]
    pub fn is_complete(&self) -> bool {
        todo!("SC-3")
    }

    /// The open cells, in the order they were added.
    pub fn open(&self) -> impl Iterator<Item = &Cell> {
        self.0.iter()
    }
}
